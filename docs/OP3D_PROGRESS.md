# Minor Complications · OP Stages 1–4 currently version Minor_Complicationsv0.9.6.2 update this in the future with each big update changing from 9.6.2 to 9.7.0 foreach stage. This will change with each AI stage (Hopefully you dont forget to change this astra!)

## Stage 1

- Done — locked 3D room, grounded props, shadowed lamps, pixel film, picking, glides, minimal HUD and 2D input isolation.
- Source `src/stuff/OPSaal.glb` → `assets/models/OPSaal.glb`. Compiled into the EXE as `embedded://models/OPSaal.glb`. Rebuild after re-export.
- Scene 0 is an entire flat room. `WorldAssetRoot` loads at boot. `WorldInstanceReady` groups the authored nodes once.
- Kept the table, prep drape/frame, stool, monitor cart and booms. Replaced the shell, sign and tiny LEDs. Omitted duplicate arm and loose wheels.
- `scene.rs` uses OP_TABLE_OFFSET = Vec3::ZERO, OP_TABLE_SCALE = 0.30, OP_TABLE_ROT_Y = -FRAC_PI_2 radians.
- Printed table AABB (min, max, size) = ([-1.1255, 0.0000, -0.3751], [1.1255, 1.1945, 0.3751], [2.2511, 1.1945, 0.7502]).
- Grounding subtracts the table mesh bounds' horizontal center and minimum Y before applying the placement transform.
- Hover and left-click in Overview. Right-click, Esc or OVERVIEW returns from a station.
- Debug 1–4 jump in the order below. Hold O and tap arrows (X/Z), PgUp/PgDn (Y), Q/E (yaw), [/] (scale). Copy stdout constants.
- Steps are 0.01 units, 1 degree and 0.005 scale. Live nudges stay in memory only.

- F7 preserves the current window mode. Forcing fullscreen during the camera swap crashed DX12 ResizeBuffers (0x887A0001).
- The classic 2D OP still owns the career case outcome. The 3D procedure record is separate.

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
- OFFICE opens the Office. Left cross door returns to Op. Desk opens KlemmOS. Right door opens Storage. Exit either 2D view to return.
- Esc closes the active PC app first. Admin visits reuse live pages. Title uses preview funds. Interrupted cases and training use disposable panel copies.
- No office.glb supplied. `office.rs` builds the matte fallback, eye (0,1.74,5.2) → (0,1.04,0), 25.5°. Doors X ±1.60, desk Z 0.28.
- In Op Overview left-drag the original stool to roll. Release to coast. R resets all casters. Spawn (0.25,0,0.73), radius 0.327. Floor obstructions follow walls, prep legs, cart and table base.
- Add future props in `physics::FLOOR_PROPS` and mount each mesh with its PropModel index. Damped yaw only. Roll/bump cues 1014/1015 in sound.rs.
- Held prep tools push neighbouring Rapier bodies using their rotated footprints. Transfer and docking still use the existing grip.
- Cargo.toml optimizes dev dependencies at 3. main.rs skips hidden 2D drawing. mod.rs reuses the 270px target, refreshes on motion, interaction, pipeline readiness and resize.
- Debug HUD reports frame rate and frame time. Boot prints OPSaal.glb stats (220 mesh instances, 39,050 triangles, no textures).
- Added headless caster bounds/rest and Office ↔ Op/Esc tests. Windows builds embed the model. Share just `target/release/Hospitalv1.exe`.

## Stage 2B · Synthetic patients

- `patient.rs` generates PatientAppearance from a u64 seed. BODY_QUIRKS, HAIR_STYLES, ACCESSORIES and palette slices drive measurements and attachments. MIN/MAX clamps are at the top.
- PATIENT_TABLE_OFFSET = (-0.235,0,0) relative to pad top. Unscaled pivots own the meshes. HairSlot, AccessorySlot and persistent_marks are the extension points.
- PatientSockets maps Forearm, Shoulder and Torso to the pivot, local offset, world position and radius. Six supports in physics.rs catch released tools.
- ORDER on Prep. Hold left, press T and keep dragging over the marked socket. T also brings a tool back. Q/E rotates. Release to place it.
- ALIGN with clamp or recoiling pliers. Pull the left bar into the outline. SEAL left to right with strip or sticky glue. Finished marks differ.
- SCAN with film by following the blip left to right. Shady film locks faster and drifts. COOL by holding cryo or slippery ice on the shoulder.
- NEXT PATIENT after all steps returns patient tools to Prep. Debug N rerolls with seed, measurements and sockets in stdout. STEP_BUMP = 0.021. sound.rs cue 1016.
- Live orders reuse Workspace::purchase, stock offers and checkpoint handling. Packed unexpired lots retain their tier. Title and training use PREVIEW. No 2D stock consumption or second charge.
- CaseRecord stores seed, appearance_summary, case_kind, tools_used (ID/tier), shortcuts_taken, steps_done, steps_total and execution_score in memory.
- Check passed. Three patient tests passed. Windows debug PREVIEW verified N, NEXT PATIENT, clamp alignment, glue sealing, shady film lock, ice cooling, second-step X-ray and monitor tick. No fresh career save or release run in 2B.

## Stage 3A · Exam
- Click EXAM ROOM above the Office PC or in OP Overview. OFFICE returns from Exam. The OP ROOM door opens the clipboard.
- Click tray, patient, monitor or clipboard. Esc, right-click or OVERVIEW zooms out. Overview Esc or BACK opens the title. Debug N rerolls and F7 toggles classic.
- Drag the stool in Overview and press R to reset. Click ORDER or a +, then a quote. Same live cash and checkpoint as OP, PREVIEW at title or in training.
- Left-drag to lift, Q/E to turn, T while holding to carry between tray and patient. Hold over a white ring to sample. Release to drop. Re-enter a ring to tap again.
- `exam.rs` mounts scene 0 of optional `assets/models/exam.glb` as a shell via EXAM_OFFSET / EXAM_SCALE / EXAM_ROT_Y. Concrete fallback shares fixtures and anchors.
- Tune TABLE, TRAY_TOP, MONITOR, CLIPBOARD, DOORS, BACK_Z, OBSTACLES, LAMP*, OVERVIEW and PATIENT_EYE there.
- TOOLS pairs IR SCANNER / ANALOG STRIP (hold steady), DIGI-SCOPE / ACOUSTIC TUBE (room noise), AUTO-CUFF / MANUAL DIAL (fit and knock drift), RUBBER HAMMER / PLASTIC MALLET (leg swing).
- DIAGNOSTIC_CLUES maps 12 hidden pairs to TMP, SND, PSI and ARC. Reference 40. Compare ARM / SHL / TOR on the monitor. Amber flags cheap or bad fit.
- Pick ALIGN / SEAM / SCAN / HEAT and L-ARM / SHOULDER / TORSO. SEND TO OP accepts any guess. OP follows the logged protocol and zone. Direct OP retains practice.
- Case::submit keeps seed and appearance_summary. CaseRecord adds true_kind, true_zone, diagnosed_kind, diagnosed_zone, exam_tools_used (unique ID/tier), exam_skipped and diagnosis_correct. Capture at Case::done before cases::prepare replaces it.

## Stages 3B–4 · Lighting, screens and surgical views

- Disabling the 3D camera between redraws dropped visibility and light clusters. A cached dark frame could stick. Keep the view registered and switch only the draw schedule (Core3d / ReuseFrame). Warm up shaders at boot.
- Rooms::show switches roots and light parents together on room changes. One CPU cluster, shadowed overhead spots, cool unshadowed bounce and matte charcoal pads. Ambient unchanged.
- displays.rs shares unlit 5×7 text, grids, traces, meters and dirty pixel buffers. Overview uses bold shapes. Exam scope and monitor share readings. OP cart tracks telemetry and step progress. Film follows the logged zone and finding until completion.
- Patient wheel zooms continuously. Z toggles full / close. RMB, Esc or OVERVIEW resets. Locked socket focus, bounded cursor pan and finer tip drag. ToolCategory::Incision reserves a scalpel grip.
- fx.rs mounts plates, fittings and SurfaceMark rows on unscaled pivots. Cached meshes and materials survive rerolls. Layer::push recycles the oldest dynamic slot, preserving initial marks.
- SETTINGS controls window, audio, GORE FX and debug FPS. Session default OFF (GoreLevel::Minimal). MILD adds a seam spot and gauze tint. Larger 16/18/32 UI tiers.
- BACK or Esc returns to title from Overview. Debug F7 switches to classic.

| File | Tuning |
| --- | --- |
| scene.rs / office.rs / exam.rs | KEY_LM (OP, Office), LAMP_INTENSITY (Exam), BOUNCE_LM, BOUNCE_POS, PAD (OP, Exam) |
| displays.rs | EXAM_SIZE 128×96, CART_SIZE 112×80, FILM_SIZE 160×120, LIVE_HZ 10 |
| camera.rs | WHEEL_STEP, ZOOM_RESPONSE, FULL_FOV, CLOSE_DISTANCE, CLOSE_FOV, PAN_LIMIT, PATIENT_NEAR |
| exam.rs | TRAY_EYE, CLIPBOARD_EYE, MONITOR_DISTANCE, MONITOR_FOV |
| fx.rs / ui.rs | MARKS, MAX_MARKS_PER_PATIENT 12, UI_SCALE 1.12 |
