# Minor Complications · OP Stages 1–2B

## Stage 1

- Done — locked 3D room, grounded props, shadowed lamps, pixel film, picking, glides, minimal HUD and 2D input isolation.
- Source `src/stuff/OPSaal.glb` → `assets/models/OPSaal.glb`. Compiled into the EXE as `embedded://models/OPSaal.glb`. Rebuild after re-export.
- Scene 0 is an entire flat room. `WorldAssetRoot` loads on first F7. `WorldInstanceReady` groups the authored nodes once.
- Kept the table, prep drape/frame, stool, monitor cart and booms. Replaced the shell, sign and tiny LEDs. Omitted duplicate arm and loose wheels.
- `scene.rs` uses OP_TABLE_OFFSET = Vec3::ZERO, OP_TABLE_SCALE = 0.30, OP_TABLE_ROT_Y = -FRAC_PI_2 radians.
- Printed table AABB (min, max, size) = ([-1.1255, 0.0000, -0.3751], [1.1255, 1.1945, 0.3751], [2.2511, 1.1945, 0.7502]).
- Grounding subtracts the table mesh bounds' horizontal center and minimum Y before applying the placement transform.
- New files in `src/op3d/` are `mod.rs` (mode and render target), `scene.rs`, `camera.rs` and `ui.rs`.
- Added the asset, this handover and `docs/STYLE_CONTRACT.md`. Updated `src/main.rs` and `docs/CODE_MAP.md`. No simulation edits.
- F7 switches modes. BACK exits. Hover and left-click in Overview. Right-click, Esc or OVERVIEW returns to Overview.
- Debug 1–4 jump in the order below. Hold O and tap arrows (X/Z), PgUp/PgDn (Y), Q/E (yaw), [/] (scale). Copy stdout constants.
- Steps are 0.01 units, 1 degree and 0.005 scale. Live nudges stay in memory only.

## Locked views

- Values are eye → focus, vertical FOV, then pick AABB min → max. The 0.38 s cubic glide tracks focus and framing height.
- Overview (0,1.95,6.85) → (0,0.97,0), 22.8°. No pick volume.
- PrepTable (-1.13,1.90,1.45) → (-1.20,0.89,0.80), 39°. (-1.70,0.20,0.35) → (-0.70,0.90,1.25).
- Patient (0,2.38,0.86) → (0,0.98,0), 54.5°. (-1.126,0.895,-0.375) → (1.126,1.195,0.375). Follows table edits.
- Diagnostics (-1.94,1.72,-0.24) → (-1.94,1.72,-1.62), 38°. (-2.48,1.31,-1.68) → (-1.40,2.13,-1.56).
- DX12 offscreen preview verified 480×270, 432×270 and 645×270, station clicks, returns, F7 and BACK.
- F7 preserves the current window mode. Forcing fullscreen during the camera swap crashed DX12 ResizeBuffers (0x887A0001).
- Native Windows check verified F7 → Patient → Esc → F7 → 2D → F7 re-entry in windowed mode.
- No known blocking bug. Cold shader compilation can delay the first view. A new Blender export must retain node names or update `assemble`.
- The live 2D OP still owns the career case outcome. The 3D procedure record is separate.

## Stage 2 · PrepTable

- Implemented the physical tray, requisition slip, eight tools, shared cash and stock, quiet cues and two-way carry. Changes confined to `src/op3d/` and this file.
- Click ORDER or a tray +, then click a quote to pay. Click outside to dismiss. Left-drag to lift, Q/E to turn, release to drop. Set down gently near a + to dock.
- Hold left and tap T for TO PATIENT or TO PREP. Release during travel to drop on arrival. Esc/right-click returns to Overview.
- `camera.rs` shares the normalized offscreen ray and eased glide. `scene.rs` mounts the kit and derives the Patient plane from table placement.
- `physics.rs` owns the standalone 120 Hz Rapier world, damped lift, yaw, impact gating and contact brake. Prep top (-1.218,0.895,0.812), tray Y 0.907, pads Y 0.987.
- `tools.rs` owns procedural models, ToolId::quote, tier weights and handling. Proper = 1 LOW, Cheap = 2 MED, Shady = 3 HIGH.
- Seam — MED-STRIP Proper €18 / BARGAIN GLUE Cheap €4. Alignment — STEEL CLAMP Proper €32 / SHOP PLIERS Cheap €9. Prices in ToolId::quote.
- Film — ECHO-FILM Proper €38 / SHADY FILM Shady €6. Cooling — CRYO PACK Proper €28 / ICE BAG Cheap €5.
- Film and cooling use Career::offer_pack and order_block in `src/stock.rs`. ICE BAG uses the shady Frost lot. Both night offers incur NIGHT_RISK, embargo checks and same-day expiry.
- `mod.rs` joins Workspace, Clinic and Career. Purchases charge spend and stock.spent. Mirror the transaction to the checkpoint without saving a partial patient. Reuses sound.rs cues via Game.effects.
- Valid packed lots appear free on entry. New lots also occupy a shelf slot and preserve the existing 2D reservation. Stock consumption stays with 2D.
- `ui.rs` owns the flat strip, cash, inline euro glyph and feedback. Title/menu PREVIEW uses separate starter cash and an empty upgraded rack. Enter a career for actual charges.
- Limitations — one of each tool per workspace. Physical positions and non-stock tools last for the current day in memory only. Charges and actual Stock persist in a career.
- Tests cover settling/docking/carry, payment and rejection, shortcut metadata and packed lot reconciliation.
- Windows debug run verified the slip and tray +, all eight items (€165 → €25 in preview), rotation, transfer, release, Esc and F7. Captures in `target/prep-{store,kit,drop}-large.png`.
- Existing 2D supply tests at src/tests.rs 2004 and 2082 failed on the Stage 1 baseline. Keep changes to those expectations separate.

## Stage 2A · Office and casters

- `rooms.rs` owns roots, lights and 2D panel returns. `Room3d::view` / `pick` in camera.rs define locked views and station bounds.
- F7 starts in Op. OFFICE opens the Office. Left cross door returns to Op. Desk opens KlemmOS. Right door opens Storage. Exit either 2D view to return.
- Esc closes the active PC app first. F7 / BACK restores the original 2D page. Admin visits reuse live pages. Title uses preview funds. Interrupted cases and training use disposable panel copies.
- No office.glb supplied. `office.rs` builds the matte fallback, eye (0,1.74,5.2) → (0,1.04,0), 25.5°. Doors X ±1.60, desk Z 0.28.
- In Op Overview left-drag the original stool to roll. Release to coast. R resets all casters. Spawn (0.25,0,0.73), radius 0.327. Floor obstructions follow walls, prep legs, cart and table base.
- Add future props in `physics::FLOOR_PROPS` and mount each mesh with its PropModel index. Damped yaw only. Roll/bump cues 1014/1015 in sound.rs.
- Held prep tools push neighbouring Rapier bodies using their rotated footprints. Transfer and docking still use the existing grip.
- Cargo.toml optimizes dev dependencies at 3. main.rs skips hidden 2D drawing. mod.rs reuses the 270px target, refreshes on motion, interaction, pipeline readiness and resize.
- Both lamp spots cast 512px shadows. Only the dim X-ray bounce remains. One CPU light list avoids missing lights on DX12. Direct draws for the 3D camera.
- Debug HUD reports frame rate and frame time. First F7 prints actual OPSaal.glb stats (220 mesh instances, 39,050 triangles, no textures). No separate op_table.glb.
- Added headless caster bounds/rest and Office ↔ Op/Esc tests. Windows builds embed the model. Share just `target/release/Hospitalv1.exe`.

## Stage 2B · Synthetic patients

- `patient.rs` generates PatientAppearance from a u64 seed. BODY_QUIRKS, HAIR_STYLES, ACCESSORIES and palette slices drive measurements and attachments. MIN/MAX clamps are at the top.
- PATIENT_TABLE_OFFSET = (-0.235,0,0) relative to pad top. Unscaled pivots own the meshes. HairSlot, AccessorySlot and persistent_marks are the extension points.
- PatientSockets maps Forearm, Shoulder and Torso to the pivot, local offset, world position and radius. Six supports in physics.rs catch released tools.
- Click X-RAY for the next schematic. Click MONITOR for the signal, progression and step ticks. Both use the same 64×48 pixel writer as the socket marks in cases.rs.
- Tune MONITOR / MONITOR_DISTANCE in camera.rs, MONITOR_FACE_OFFSET in scene.rs, and MARK_LIFT / PATH in cases.rs. Room lighting and stool constants unchanged.
- ORDER on Prep. Hold left, press T and keep dragging over the marked socket. T also brings a tool back. Q/E rotates. Release to place it.
- ALIGN with clamp or recoiling pliers. Pull the left bar into the outline. SEAL left to right with strip or sticky glue. Finished marks differ.
- SCAN with film by following the blip left to right. Shady film locks faster and drifts. COOL by holding cryo or slippery ice on the shoulder.
- NEXT PATIENT after all steps returns patient tools to Prep. Debug N rerolls with seed, measurements and sockets in stdout. STEP_BUMP = 0.021. sound.rs cue 1016.
- Live orders reuse Workspace::purchase, stock offers and checkpoint handling. Packed unexpired lots retain their tier. Title and training use PREVIEW. No 2D stock consumption or second charge.
- CaseRecord stores seed, appearance_summary, case_kind, tools_used (ID/tier), shortcuts_taken, steps_done, steps_total and execution_score in memory.
- Check passed. Three patient tests passed. Windows debug PREVIEW verified N, NEXT PATIENT, clamp alignment, glue sealing, shady film lock, ice cooling, second-step X-ray and monitor tick. No fresh career save or release run in 2B.
- Stage 3 should capture the record before replacement in cases::prepare, settle stock once and add results. Marks, return scheduling, fines and emails are deferred.
