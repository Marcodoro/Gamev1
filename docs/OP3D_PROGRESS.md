# Minor Complications · OP Stages 1–2

## Stage 1

- Done — locked 3D room, grounded props, shadowed lamps, pixel film, picking, glides, minimal HUD and 2D input isolation.
- Source `src/stuff/OPSaal.glb` → byte-identical `assets/models/OPSaal.glb`. Ship the assets directory beside the executable.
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
- Direct debug launches fall back to project assets. Native Windows check verified F7 → Patient → Esc → F7 → 2D → F7 re-entry in windowed mode.
- No known blocking bug. Cold shader compilation can delay the first view. A new Blender export must retain node names or update `assemble`.
- The live 2D OP still owns treatment. No superseded 2D code identified.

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

## Stage 3 hooks

- Read fictional case clues at the Clinic boundary. Route film at locked Diagnostics and held tools at locked Patient via `interact` and `camera::cursor_ray`.
- Use ToolId, risk_weight and handling at the procedure target. Preserve the existing packed reservation until a confirmed use and avoid double billing.
- Keep the working surface above the pads and behind the 0.82 near plane. No procedures, scoring, complaints or case results added in Stage 2.
