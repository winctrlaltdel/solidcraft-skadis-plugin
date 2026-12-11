# SKADIS Board Generator for SolidCraft

## Install and use

1. In SolidCraft Desktop, go to **Preferences → Plugins → Install plugin…** and select `skadis-board.zip`.
2. Open a new design. In the **Plugins** menu, open **SKADIS Board Generator** and choose **Create Board** or **Fit Coupon**.
3. Set the dimensions in millimetres and apply. The plugin adds a sketch and an extrude to the active design. Use a new design for each board so the generated bodies do not overlap at the origin.
4. Save the SolidCraft design, or use SolidCraft's export controls to make an STL or 3MF for slicing.

| Setting | Default | Range or behavior |
| --- | --- | --- |
| Board width and height | 160 × 160 mm | Each side can be 60–300 mm |
| Thickness | 5 mm | 3–10 mm |
| Corner radius | 6 mm | 0–15 mm. Use 0 for square corners |
| Extra slot width and length | 0 mm | −0.3 to +0.8 mm, added to both dimensions |
| Screw holes | Off | Two 4.5 mm through-holes, each 7 mm from a side edge |

Slots are vertical, 5 × 15 mm at zero clearance, with 40 mm between slots in a row. Rows are 20 mm apart, and alternate rows shift by 20 mm. The slot count changes with the board size. The 55 × 30 mm fit coupon has one slot and uses the same thickness and clearance settings. Try it with your hook and provide space behind the board for the hook to engage.

The editable model contains sketch geometry and an extrusion. To change the layout dimensions or hole count, run the generator again with the new settings.

## Build from source

Requires Rust, the `wasm32-unknown-unknown` target, `wasm-tools`, and SolidCraft CLI. The `package` folder contains the manifest and validation cases.

```powershell
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/skadis_board.wasm -o package/skadis-board.wasm
solidcraft-cli plugin check package
solidcraft-cli plugin test package --require-cases
Compress-Archive -LiteralPath package/plugin.json,package/skadis-board.wasm -DestinationPath skadis-board.zip
```

The `wit/plugin.wit` interface comes from [SolidCraft](https://github.com/tangency-labs/solidcraft/blob/main/crates/craft-plugin/wit/plugin.wit), licensed MIT OR Apache-2.0.
