wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

use craft::plugin::{commands, types::{FieldFailure, PluginError}};
use exports::craft::plugin::entry::Guest;
use serde_json::{json, Value};

struct Plugin;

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

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = serde_json::from_str(&params)
            .map_err(|_| invalid("params", "Expected a JSON object."))?;
        let coupon = match entry.as_str() {
            "create-board" => false,
            "fit-coupon" => true,
            _ => return Err(invalid("entry", "Choose Create Board or Fit Coupon.")),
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
        let sketch = &profile["sketch"];
        let corners = json!({"p0": [0.0, 0.0], "p1": [width, height]});
        if radius == 0.0 {
            run("sketch.rectangle.two_point", corners)?;
        } else {
            let mut rounded = corners;
            rounded["radius"] = json!(radius);
            run("sketch.rectangle.rounded", rounded)?;
        }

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
                run("sketch.slot.overall", json!({
                    "p0": [x, y - half_slot_height],
                    "p1": [x, y + half_slot_height],
                    "width": slot_width, "connect": false
                }))?;
                slots += 1;
            }
        }

        if mount {
            for x in [7.0, width - 7.0] {
                run("sketch.circle.center", json!({
                    "center": [x, height / 2.0], "diameter": 4.5, "connect": false
                }))?;
            }
        }
        run("sketch.finish", json!({}))?;
        let feature_name = if coupon { "SKADIS fit coupon" } else { "SKADIS board" };
        let result = run("solid.extrude", json!({
            "sketch": sketch, "distance": thickness, "operation": "new", "name": feature_name
        }))?;
        Ok(json!({"slots": slots, "bodies": result["created_bodies"]}).to_string())
    }
}

export!(Plugin);
