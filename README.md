# SKÅDIS Board Generator for SolidCraft

Generate a standalone pegboard or build an expandable wall from printable tiles, rear seam connectors, and optional built-in standoffs.

## Install

1. Get the `skadis-board-0.5.0.zip` plugin package. Published versions are available on the [GitHub releases page](https://github.com/winctrlaltdel/solidcraft-skadis-plugin/releases).
2. In SolidCraft Desktop, go to **Preferences → Plugins → Install plugin…** and select the ZIP.
3. Open a new design and choose a command under **Plugins → SKADIS Board Generator**. Use a separate design for each part you want to export as STL or 3MF.

## Choose a command

| Command | What it makes |
| --- | --- |
| **Create Board** | A standalone board, 60–300 mm per side, with square or rounded corners and two optional 4.5 mm screw holes. |
| **Modular Tile** | A tile sized in millimeters, with optional wall-mount holes, standoffs, and partial edge slots. |
| **Board Connector** | A 54 × 12 mm rear seam link with two 4.5 mm holes on 40 mm centers. Thickness is 4 mm by default and adjustable from 3 to 8 mm. |
| **Fit Coupon** | A 55 × 30 mm test piece with one slot. Use your intended board thickness and slot clearance to test a hook before printing a full tile. |

With zero slot clearance, each slot measures 5 × 15 mm. Rows are 20 mm apart, slots repeat every 40 mm within a row, and alternate rows shift sideways by 20 mm. The board and coupon commands accept a thickness of 3–10 mm and extra slot width and length of −0.3 to +0.8 mm.

## Modular tile settings

| Setting | Default | Range or behavior |
| --- | --- | --- |
| Width and height | 160 × 160 mm | 80–300 mm per side |
| Tile thickness | 5 mm | 3–10 mm |
| Extra slot width and length | 0 mm | −0.3 to +0.8 mm, added to both slot dimensions |
| Partial edge slots | Off | Continues the slot pattern into the extra space on a custom-size tile and opens slots that cross its top or right edge |
| Add legacy perimeter holes | Off | Adds 3.3 mm perimeter holes for older 8 mm-pitch links |
| Wall-mount screw holes | 0 | 0–8 |
| Wall-mount hole diameter | 4.5 mm | 3–6 mm |
| Rear standoff depth | 0 mm | Up to 30 mm. Requires at least one wall-mount hole and adds an 11 mm outside-diameter hollow standoff around each mount hole |

### Plan and assemble the layout

1. Size internal tiles in 40 mm increments, such as 120 × 160 mm or 160 × 200 mm. Place them edge to edge on the 40 mm grid with the slots oriented the same way. This keeps the slot pattern aligned across seams.
2. Use custom dimensions at the outside of the layout. Extra space beyond a full 40 mm section is solid by default. Enable **Partial edge slots** if you want the pattern to continue into that space and open at the board edge.
3. Put a link behind the seam and center its holes on two existing SKÅDIS slots, one on each tile. For side-by-side tiles use slots in the same row. For stacked tiles use slots in the same column, 40 mm apart, skipping the offset row. Fasten with M4 screws, washers wide enough to bridge the slots, and nuts. Each link occupies the two slots it uses. Use two spaced links where the shared edge allows.
4. Use the same standoff depth on tiles that share a wall plane. Allow space behind the board for the connectors, fasteners, and hook tabs. Physical fit and load capacity have yet to be tested.

The plugin creates editable sketches and solids. Run the generator again to change the layout or hole count.

For an older tile with 3.3 mm perimeter holes, enable **Use legacy perimeter holes** in **Board Connector** to make the original 14 × 8 mm M3 link.

## Build from source

Requires Rust, the `wasm32-unknown-unknown` target, `wasm-tools`, and SolidCraft CLI. The `package` directory holds the plugin manifest and test cases.

```powershell
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown
wasm-tools component new target/wasm32-unknown-unknown/release/skadis_board.wasm -o package/skadis-board.wasm
solidcraft-cli plugin check package
solidcraft-cli plugin test package --require-cases
Compress-Archive -LiteralPath package/plugin.json,package/skadis-board.wasm -DestinationPath skadis-board-0.5.0.zip
```

The v0.5.0 package passed validation and all 12 tests on SolidCraft 0.61.0. The `wit/plugin.wit` interface comes from [SolidCraft](https://github.com/tangency-labs/solidcraft/blob/main/crates/craft-plugin/wit/plugin.wit) and is licensed MIT OR Apache-2.0.
