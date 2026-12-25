# Office handoff · Minor Complications · Stage 3B.1

The active export is `assets/models/BüroEXP.glb`, scene 0. Preserve the exact case and ü. The game embeds the bytes at build time. The 147-node source has oversized uncut slabs and a desk in artist units. The following measurements describe the **fitted** Office and the target for future metre-scale exports.

## Floor and envelope

Origin is the northwest finished interior floor corner. World origin of the room is (2.81, 0, 3.16). X increases east, Y up, Z south. All coordinates below are the final glTF coordinates in metres.

| Envelope | Width × depth × height | Local ranges |
|---|---|---|
| Inside faces | 4.20 × 6.00 × 3.00 | X 0…4.20, Z 0…6, Y 0…3 |
| Outside faces including slabs | 4.52 × 6.32 × 3.24 | X −0.16…4.36, Z −0.16…6.16, Y −0.12…3.12 |

Build 0.16 m walls and 0.12 m floor and roof. Finish both faces of the walls, returns and roof. The Office owns the shared west wall. Model trim outside the finished openings. Leave the following apertures **fully cut through**.

| Opening | Local cut | World cut | Width × height |
|---|---|---|---|
| West hospital door | X −0.16…0, Z 3.53…5.45, Y 0…2.30 | X 2.65…2.81, Z 6.69…8.61 | 1.92 × 2.30 |
| **South staff door** | **X 1.14…3.06, Z 6.00…6.16, Y 0…2.30** | **X 3.95…5.87, Z 9.16…9.32, Y 0…2.30** | **1.92 × 2.30** |
| West observation | X −0.16…0, Z 0.44…2.98, Y 0.84…2.14 | X 2.65…2.81, Z 3.60…6.14 | 2.54 × 1.30 |
| East yard window | X 4.20…4.36, Z 3.32…5.38, Y 1.20…2.28 | X 7.01…7.17, Z 6.48…8.54 | 2.06 × 1.08 |

Leave the moving door leaves, glazing and physics to Rust. The leaves telescope into 0.50 m pockets on each side inside the west wall. Avoid trim across the threshold. Stand just inside the west pane at local (0.8, 1.65, 1.94) and look west. All three waiting heads should be visible. Avoid opaque decals and deep mullions.

## Second door · required change for Stage 3B

Cut the **south (+Z) wall** all the way through. Keep the existing west door and both windows. The new opening has its bottom centre at local (2.10, 0, 6.08). Name the reference empty `Office_SecretDoor_Opening` and leave it unscaled. A legacy solid south wall would hide a working doorway. Re-export older models before use.

The Office owns this wall and both header faces. Fit a matte STAFF ONLY plaque facing −Z into the Office and OFFICE facing +Z into storage. Keep 0.50 m clear inside the wall to either side for the sliding panels (local X 0.64…1.14 and 3.06…3.56). Interrupt the baseboard and trim at each jamb. Omit the old south exterior plinth, drain and vent across this wall. No glass, baked door leaves, colliders or floor lip in the opening. Leave the north corkboard in place.

Rust owns the storage room beyond local Z 6.16, its racks, light, moving doors, interaction and collision. Keep the Office export envelope unchanged. Check the aisle straight south at local X 2.10 through both faces and confirm the west observation sightline after export.

## Optional reference empties

| Name | Local X, Y, Z | World X, Y, Z |
|---|---|---|
| Office_Root | 0, 0, 0 | 2.81, 0, 3.16 |
| Office_PC_Anchor | 3.717, 1.056, 1.197 | 6.527, 1.056, 4.357 |
| Office_Desk | 3.77, 0, 2.16 | 6.58, 0, 5.32 |
| Office_Door_Anchor | −0.08, 0, 4.49 | 2.73, 0, 7.65 |
| Office_SecretDoor_Opening | 2.10, 0, 6.08 | 4.91, 0, 9.24 |
| Office_Window_Opening | −0.08, 1.49, 1.71 | 2.73, 1.49, 4.87 |

The seated doctor faces east. The CRT faces southwest. Keep the three returns at Y 0.80, with knee clearance between world Z 4.68 and 5.985, west of X 6.34. The west aisle ends at X 4.58. The casters move from (5.48, 0, 5.28) to (5.66, 0, 5.28). The upper seat turns about Y at height 0.46. Desk focus targets in world metres are the PC anchor, blotter (6.58, 0.82, 5.32) and printer (6.08, 0.90, 6.27). Keep both portals and the diagonal sightline to the OP pane at X 1.58…2.50, Z 3.08 clear.

## Stage 3A.7 condition layers

Rust supplies two details even after the swap. Leave their supports intact and clear of GLB paperwork.

- On the north corkboard, give HEALTH REVIEW a flat backing at local Z 0.070 facing +Z. Centre it at X 1.838, Y 1.548. Reserve X 1.62…2.06, Y 1.39…1.71 and Z 0.070…0.14 for the angled card.
- On the desk, keep a flat top under the runtime folders at local (2.53, 0.80, 1.25). Reserve X 2.32…2.74, Z 1.04…1.46 and Y 0.80…1.01 for the removable debt pile.
- Model the charcoal OFFICE plaque and briefcase on the corridor side of the door header, with RECEPTION on the inside. Keep printed faces at least 0.020 m above any parallel backing.

## Export and swap

1. Set metric scale, 1 unit = 1 m. Apply object rotations and scales. Keep the root at identity. Use Blender's glTF +Y up conversion once. Target +Y up and −Z forward. In Blender's Z-up scene, (X, Y, Z) maps to glTF (X, Z, −Y).
2. Follow the [low-poly art bible](LOW_POLY_ART_BIBLE.md) and [style contract](STYLE_CONTRACT.md). Use flat normals, bevel key edges, muted matte enamel, olive, putty, charcoal and warm paper. Keep roughness near 0.94. Avoid live lights, cameras, glass, door leaves, collision proxies, emission, embedded UI and animation.
3. Preserve the flat node names, indexed triangles, normals and material names when iterating on this export. `office_model.rs` fits Cube, Cube.001 and Cube.062 around the openings, mirrors X for the desk and separates the caster and upholstered seat parts. It batches once on WorldInstanceReady. The trim, tiles, ceiling, panes, chalk details and sliding doors stay in Rust.
4. Rebuild after replacing the file. A new fully cut or metre-scale export needs a matching change to the bake transforms and node selection. Check the asset tests, room fit and all three views before shipping. No optional loose office.glb is required.
5. The independently created OfficePcAnchor, interaction volume, shared windows, animated panels and walking solids continue to use Rust coordinates. The artist empties do not drive gameplay. Confirm E from the aisle, the window view, both sides of the door and exterior seams. Never compensate for an incorrect pivot by moving the gameplay anchor.
