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

Leave the moving door leaves, glazing and physics to Rust. The leaves telescope into 0.50 m pockets on each side inside the west wall. Avoid trim across the threshold. Stand on the south approach at local (1.19, 1.65, 2.74) and look west. All three waiting heads should be visible. Avoid opaque decals and deep mullions.

## South staff portal

Cut the **south (+Z) wall** all the way through. Keep the existing west door and both windows. The opening has its bottom centre at local (2.10, 0, 6.08). Name the reference empty `Office_SecretDoor_Opening` and leave it unscaled. A legacy solid south wall would hide a working doorway. Re-export older models before use.

The Office owns this wall and both header faces. Fit a matte STAFF ONLY plaque facing −Z into the Office and OFFICE facing +Z into storage. Keep 0.50 m clear inside the wall to either side for the sliding panels (local X 0.64…1.14 and 3.06…3.56). Interrupt the baseboard and trim at each jamb. Omit the old south exterior plinth, drain and vent across this wall. No glass, baked door leaves, colliders or floor lip in the opening. Leave the north corkboard in place.

Rust owns the storage room beyond local Z 6.16, its racks, light, moving doors, interaction and collision. Keep the Office export envelope unchanged. Check the aisle straight south at local X 2.10 through both faces and confirm the west observation sightline after export.

## Optional reference empties

| Name | Local X, Y, Z | World X, Y, Z |
|---|---|---|
| Office_Root | 0, 0, 0 | 2.81, 0, 3.16 |
| Office_PC_Anchor | 2.37, 1.056, 0.553 | 5.18, 1.056, 3.713 |
| Office_Desk | 1.41, 0, 0.49 | 4.22, 0, 3.65 |
| Office_Door_Anchor | −0.08, 0, 4.49 | 2.73, 0, 7.65 |
| Office_SecretDoor_Opening | 2.10, 0, 6.08 | 4.91, 0, 9.24 |
| Office_Window_Opening | −0.08, 1.49, 1.71 | 2.73, 1.49, 4.87 |

## North-facing workstation

Keep the U-shaped desk open to the south. The doctor faces north (−Z), with the blue printer on the left and the monitor on the right. The CRT faces southwest. Preserve the two complete blue visitor chairs east of the right wing and the blue, round, **backless** doctor’s stool. Keep this footprint clear of the observation sightline and the south approach.

| Fitted part | World X | World Z | Height or pivot |
|---|---|---|---|
| North worktop | 3.555…5.41 | 3.322…3.90 | top 0.80 |
| Right wing | 4.86…5.41 | 3.90…5.633 | top 0.80 |
| Left drawers | 2.974…3.555 | 3.335…5.730 | top 0.80 |
| South visitor | 5.531…6.191 | 4.804…5.368 | top 0.923 |
| North visitor | 5.687…6.30 | 4.023…4.521 | top 0.923 |
| Standing return | 4.27 | 5.85 | feet 0 |
| Stool, released → tucked | 4.27 | 4.80 → 4.62 | floor pivot, seat 0.46 |
| Blotter focus | 4.22 | 3.65 | 0.82 |
| Printer focus | 3.27 | 4.42 | 0.90 |

The three worktop rectangles are the walking and cargo bounds. Keep the centre bay X 3.555…4.86 clear below the worktop and down to the stand point. Keep the west glass clear along the diagonal from (4.00, 1.65, 5.90) to the OP pane at X 1.58…2.50, Z 3.08. Leave the cross-aisle at Z 7.65 and the approach to storage at X 4.91 free of static props.

### Moving parts and pickup boundaries

The active file uses artist units. After applying each node’s transform, the fitted desk uses world X = 5.20 − 0.205 × raw Z, Y = (raw Y − 0.19) × 0.2035, Z = 3.54 + 0.205 × raw X. This quarter turn preserves handedness. `office_model.rs` adds per-assembly offsets for the printer, outbox, mouse and visitor feet. It splits the casters and post (`Cube.030…034`, `Cylinder.154…159`) from the turning cushion (`Cylinder.160`) at the same floor pivot. Keep `Cube.058…061` and `NurbsPath.005…008` with the visitors.

Keep the following parts individually identifiable in the export. `desk_props.rs::ITEMS` owns the ten body centres, half-extents and masses. `office_model.rs::movable` groups each item’s geometry, recentres it and attaches it to one persistent `DeskProp` root. Preserve the current names or update that mapping alongside the export.

| Cargo | Artist nodes or source | Initial world X, Z |
|---|---|---|
| Four blue binders | Cube.038…043 and .045…050, Plane.001…008 including labels | 3.24 at Z 4.955, 4.885, 4.815, 4.745 |
| Desk lamp | Cube.013…014, Cylinder.011…014, Sphere and Sphere.001 | 4.445, 3.565 |
| Keyboard | Cube.010 and .044, Cylinder.004…007 including keys and indicators | 5.075, 4.11 |
| Coffee pot | Cylinder.022 and .028, NurbsPath, Sphere.002 | 3.17, 4.08 |
| Mug | Cylinder.024, NurbsPath.001 | 3.399, 4.08 |
| Waste bin | Mülleimer | 5.73, 5.76 |
| Patient files | Procedural stack on the right wing | 5.12, 4.70 |

Keep the brewer, mouse, tablet, blotter, shift form, monitor, printer and outbox fixed. Leave space for the paper stack and the lamp’s warm spot at (4.316, 1.195, 3.588) in its initial pose. Never bake duplicate pickup geometry or a light into the static shell.

## Condition layers

Rust supplies the following details. Leave their supports intact and clear of GLB paperwork.

- On the north corkboard, give HEALTH REVIEW a flat backing at local Z 0.070 facing +Z. Centre it at X 1.838, Y 1.548. Reserve X 1.62…2.06, Y 1.39…1.71 and Z 0.070…0.14 for the angled card.
- Reserve space for the charcoal OFFICE plaque and briefcase on the corridor side of the door header, with RECEPTION on the inside. Keep printed faces at least 0.020 m above any parallel backing.

## Export and swap

1. Set metric scale, 1 unit = 1 m. Apply object rotations and scales. Keep the root at identity. Use Blender's glTF +Y up conversion once. Target +Y up and −Z forward. In Blender's Z-up scene, (X, Y, Z) maps to glTF (X, Z, −Y).
2. Follow the [low-poly art bible](LOW_POLY_ART_BIBLE.md) and [style contract](STYLE_CONTRACT.md). Use flat normals, bevel key edges, muted matte enamel, olive, putty, charcoal and warm paper. Keep roughness near 0.94. Avoid live lights, cameras, glass, door leaves, collision proxies, emission, embedded UI and animation.
3. Preserve the flat node names, indexed triangles, normals and material names when iterating on this export. `office_model.rs` fits Cube, Cube.001 and Cube.062 around the openings, turns the desk north and separates the caster and upholstered seat parts. It batches once on WorldInstanceReady. The trim, tiles, ceiling, panes, chalk details and sliding doors stay in Rust.
4. Rebuild after replacing the file. A new fully cut or metre-scale export needs a matching change to the bake transforms and node selection. Check the asset tests, room fit and all three views before shipping. No optional loose office.glb is required.
5. The independently created OfficePcAnchor, interaction volume, shared windows, animated panels and walking solids continue to use Rust coordinates. The artist empties do not drive gameplay. Check both portals, the window view and exterior seams. From the south approach, test E on the stool with empty hands and E on the monitor while standing. The latter opens Clinic Accounts. At the seated monitor, 1–3 change read-only OS pages and Q/E change physical viewpoints. Never compensate for an incorrect pivot by moving the gameplay anchor.
