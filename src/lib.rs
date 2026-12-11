wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

use craft::plugin::{commands, types::{FieldFailure, PluginError}};
use exports::craft::plugin::entry::Guest;
use serde_json::{json, Value};

struct Plugin;

const MODULE: f64 = 40.0;
const CONNECTOR_INSET: f64 = 4.0;
const FASTENER_DIAMETER: f64 = 3.3;

fn invalid(field: &str, reason: &str) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.to_owned(),
        reason: reason.to_owned(),
    })
}

fn number(params: &Value, key: &str, default: f64, min: f64, max: f64) -> Result<f64, PluginError> {
    match params.get(key) {
        None => Ok(default),
        Some(value) => value.as_f64()
            .filter(|number| (min..=max).contains(number))
            .ok_or_else(|| invalid(key, &format!("Use a number from {min} to {max} mm."))),
    }
}

fn run(id: &str, args: Value) -> Result<Value, PluginError> {
    let result = commands::run(id, &args.to_string())?;
    serde_json::from_str(&result).map_err(|error| PluginError::Trap(error.to_string()))
}

fn rectangle(width: f64, height: f64, radius: f64) -> Result<(), PluginError> {
    let mut corners = json!({"p0": [0.0, 0.0], "p1": [width, height]});
    let command = if radius == 0.0 {
        "sketch.rectangle.two_point"
    } else {
        corners["radius"] = json!(radius);
        "sketch.rectangle.rounded"
    };
    run(command, corners)?;
    Ok(())
}

fn circle(x: f64, y: f64, diameter: f64) -> Result<(), PluginError> {
    run("sketch.circle.center", json!({
        "center": [x, y], "diameter": diameter, "connect": false
    }))?;
    Ok(())
}

fn slot(x: f64, y: f64, width: f64, half_height: f64) -> Result<(), PluginError> {
    run("sketch.slot.overall", json!({
        "p0": [x, y - half_height], "p1": [x, y + half_height],
        "width": width, "connect": false
    }))?;
    Ok(())
}

fn finish(sketch: &Value, thickness: f64, name: &str) -> Result<Value, PluginError> {
    run("sketch.finish", json!({}))?;
    run("solid.extrude", json!({
        "sketch": sketch, "distance": thickness, "operation": "new", "name": name
    }))
}

fn modules(params: &Value, key: &str) -> Result<u32, PluginError> {
    let count = number(params, key, 4.0, 2.0, 7.0)?;
    if count.fract() != 0.0 {
        return Err(invalid(key, "Enter a whole number of 40 mm modules."));
    }
    Ok(count as u32)
}

fn tile_dimension(params: &Value, key: &str, legacy_key: &str) -> Result<f64, PluginError> {
    if params.get(key).is_none() && params.get(legacy_key).is_some() {
        return Ok(f64::from(modules(params, legacy_key)?) * MODULE);
    }
    number(params, key, 160.0, 80.0, 300.0)
}

fn modular_tile(params: &Value) -> Result<String, PluginError> {
    let width = tile_dimension(params, "width", "width_modules")?;
    let height = tile_dimension(params, "height", "height_modules")?;
    let thickness = number(params, "thickness", 5.0, 3.0, 10.0)?;
    let clearance = number(params, "slot_clearance", 0.0, -0.3, 0.8)?;
    let mount_count = number(params, "mount_holes", 0.0, 0.0, 8.0)?;
    if mount_count.fract() != 0.0 {
        return Err(invalid("mount_holes", "Enter a whole number of wall-mount holes."));
    }
    let standoff = number(params, "standoff_depth", 0.0, 0.0, 30.0)?;
    if standoff > 0.0 && mount_count == 0.0 {
        return Err(invalid("mount_holes", "Add at least one wall-mount hole to use standoffs."));
    }
    let mount_diameter = number(params, "mount_diameter", 4.5, 3.0, 6.0)?;
    let columns = (width / MODULE).floor() as u32;
    let rows = (height / MODULE).floor() as u32;
    let profile = run("sketch.create", json!({"plane": "XY", "name": "Modular tile profile"}))?;
    rectangle(width, height, 0.0)?;

    // Full modules repeat through seams. Any remainder forms a solid band
    // along the top or right edge.
    for row in 0..2 * rows {
        let y = 10.0 + 20.0 * f64::from(row);
        for column in 0..columns {
            let x = 10.0 + MODULE * f64::from(column) + 20.0 * f64::from(row % 2);
            slot(x, y, 5.0 + clearance, (15.0 + clearance) / 2.0)?;
        }
    }

    for column in 0..columns {
        let x = MODULE * (f64::from(column) + 0.5);
        for y in [CONNECTOR_INSET, height - CONNECTOR_INSET] {
            circle(x, y, FASTENER_DIAMETER)?;
        }
    }
    for row in 0..rows {
        let y = MODULE * (f64::from(row) + 0.5);
        for x in [CONNECTOR_INSET, width - CONNECTOR_INSET] {
            circle(x, y, FASTENER_DIAMETER)?;
        }
    }
    let right = MODULE * f64::from(columns) - 20.0;
    let top = MODULE * f64::from(rows) - 20.0;
    let middle_x = 20.0 * (right / 40.0).round();
    let middle_y = 20.0 * (top / 40.0).round();
    let mounts = [
        (20.0, 20.0), (right, top), (right, 20.0), (20.0, top),
        (middle_x, 20.0), (middle_x, top), (20.0, middle_y), (right, middle_y),
    ];
    let mounts = &mounts[..mount_count as usize];
    for &(x, y) in mounts {
        circle(x, y, mount_diameter)?;
    }
    let result = finish(&profile["sketch"], thickness, "SKADIS modular tile")?;
    if standoff > 0.0 {
        let boss = run("sketch.create", json!({"plane": "XY", "name": "Wall standoff profile"}))?;
        for &(x, y) in mounts {
            circle(x, y, 11.0)?;
            circle(x, y, mount_diameter)?;
        }
        run("sketch.finish", json!({}))?;
        run("solid.extrude", json!({
            "sketch": boss["sketch"], "distance": standoff, "direction": "negative",
            "operation": "join", "targets": result["created_bodies"], "name": "Wall standoffs"
        }))?;
    }
    Ok(json!({
        "slots": 2 * columns * rows,
        "connector_holes": 2 * (columns + rows),
        "mount_holes": mounts.len(),
        "standoffs": if standoff > 0.0 { mounts.len() } else { 0 },
        "width_mm": width,
        "height_mm": height,
        "bodies": result["created_bodies"]
    }).to_string())
}

fn board_connector(params: &Value) -> Result<String, PluginError> {
    let thickness = number(params, "thickness", 4.0, 3.0, 8.0)?;
    let profile = run("sketch.create", json!({"plane": "XY", "name": "Board connector profile"}))?;
    // The seam goes through x=7. The short span keeps the bridge out of the hook slots.
    rectangle(14.0, 8.0, 2.0)?;
    for x in [7.0 - CONNECTOR_INSET, 7.0 + CONNECTOR_INSET] {
        circle(x, 4.0, FASTENER_DIAMETER)?;
    }
    let result = finish(&profile["sketch"], thickness, "SKADIS board connector")?;
    Ok(json!({"connector_holes": 2, "bodies": result["created_bodies"]}).to_string())
}

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = serde_json::from_str(&params)
            .map_err(|_| invalid("params", "Expected a JSON object."))?;
        let coupon = match entry.as_str() {
            "create-board" => false,
            "fit-coupon" => true,
            "modular-tile" => return modular_tile(&params),
            "board-connector" => return board_connector(&params),
            _ => return Err(invalid("entry", "Unknown SKADIS generator command.")),
        };
        let (width, height, radius, mount) = if coupon {
            (55.0, 30.0, 3.0, false)
        } else {
            (
                number(&params, "width", 160.0, 60.0, 300.0)?,
                number(&params, "height", 160.0, 60.0, 300.0)?,
                number(&params, "corner_radius", 6.0, 0.0, 15.0)?,
                params["mount_holes"].as_bool().unwrap_or(false),
            )
        };
        let thickness = number(&params, "thickness", 5.0, 3.0, 10.0)?;
        let clearance = number(&params, "slot_clearance", 0.0, -0.3, 0.8)?;
        let slot_width = 5.0 + clearance;
        let half_slot_height = (15.0 + clearance) / 2.0;

        let profile = run("sketch.create", json!({
            "plane": "XY", "name": "SKADIS profile"
        }))?;
        rectangle(width, height, radius)?;

        // Keep the lattice centred and leave space along the perimeter.
        // On rounded boards this also keeps slots clear of the corner arcs.
        let rim: f64 = if coupon { 6.0 } else { 10.0 };
        let mut slots = 0;
        for row in -8_i32..=8 {
            let y = height / 2.0 + f64::from(row) * 20.0;
            if y - half_slot_height < rim || y + half_slot_height > height - rim {
                continue;
            }
            let stagger = f64::from(row.rem_euclid(2)) * 20.0;
            for column in -8..=8 {
                let x = width / 2.0 + f64::from(column) * 40.0 + stagger;
                if x - slot_width / 2.0 < rim || x + slot_width / 2.0 > width - rim {
                    continue;
                }
                slot(x, y, slot_width, half_slot_height)?;
                slots += 1;
            }
        }

        if mount {
            for x in [7.0, width - 7.0] {
                circle(x, height / 2.0, 4.5)?;
            }
        }
        let feature_name = if coupon { "SKADIS fit coupon" } else { "SKADIS board" };
        let result = finish(&profile["sketch"], thickness, feature_name)?;
        Ok(json!({"slots": slots, "bodies": result["created_bodies"]}).to_string())
    }
}

export!(Plugin);
