# SKADIS Board Generator for SolidCraft

## Install and use

1. In SolidCraft Desktop, go to **Preferences → Plugins → Install plugin…** and select `skadis-board.zip`.
2. Open a new design. In the **Plugins** menu, open **SKADIS Board Generator** and choose **Create Board**, **Modular Tile**, **Board Connector**, or **Fit Coupon**.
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

## Build an expandable board

1. Generate a **Modular Tile**. Enter the exact width and height in millimetres, from 80 to 300 mm. Use multiples of 40 mm for internal tiles to align slots and seam connector holes. Use custom sizes to finish an outside edge. By default, any remainder is a solid band at the right or top. Enable **Partial edge slots** to continue the 40 mm pattern into that band and open any slots that cross the board outline.
2. Place tiles edge to edge, with the hooks' slots pointing in the same direction. Keep tile positions on the 40 mm grid, with no added seam gap. Use the same thickness and slot clearance across the assembly.
3. Generate and print the **Board Connector**. Rotate the connector as needed so it crosses the seam on the back. Its two holes line up with a facing pair of tile holes. Use an M3 screw, washer and nut through each hole. Each additional connector location is 40 mm along the edge. With sufficient edge overlap, use at least two spaced connectors across the seam to keep the tiles aligned.
4. Set **Wall-mount screw holes** to add 0–8 holes independently of the seam connector holes. The holes default to 4.5 mm and can be set from 3 to 6 mm. Enter a **Rear standoff depth** up to 30 mm to print a hollow 11 mm diameter standoff around each wall-mount hole as part of the tile. All mounted tiles should use the same standoff depth. Allow clearance for the links, fasteners, and hook tabs. Fit and load capacity have yet to be checked with physical prints.

The connector is 14 × 8 mm in plan with two 3.3 mm through-holes on 8 mm centres. It is 4 mm thick by default and takes 3–8 mm. The modular tile has matching 3.3 mm holes 4 mm from each edge. You can export the tile and connector as separate STL or 3MF files and print as many as your layout needs.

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
