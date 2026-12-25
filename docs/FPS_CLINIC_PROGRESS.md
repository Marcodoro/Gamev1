# Minor Complications · Office, street visitor and clinic wear · v0.9.12.8

Based on `bb42d3d`. Earlier entries describe their own builds. The [Office handoff](BLENDER_ASSET_HANDOFF.md) and [carry guide](BLACK_MARKET_AND_CARRY_BIBLE.md) contain the current layout and input contracts.

## Office and controls

- The artist GLB has 147 flat nodes. The previous importer turned the desk east, skipped the cantilever chairs and repurposed a visitor back for the stool. The corrected fit faces north, puts the coffee service and printer on the left and the monitor on the right, and restores both chairs and the round caster. Fixed group 1 furniture stays separate from group 3 cargo. Both door leaves and the through-glass OP view retain their original anchors.
- Press F on a binder, mug, pot, lamp, keyboard, file stack or bin. Ten sleeping cargo bodies share the swept grip and toss system. The warm non-shadow spot follows the lamp. The desk remains solid after pickup. At day change only displaced desk pieces obstructing a doorway are candidates for a safe return home.
- Press E on the stool with empty hands. The seat travels from (4.27, 0, 4.80) to (4.27, 0, 4.62). Q/E cycles the monitor, paperwork and printer. The CRT takes 1–3 for finances, probation and the patient queue. Space, S or Esc stands at (4.27, 0, 5.85). Standing accounts retain upgrades. The seated OS has no ordering or purchasing path.

## Yard and wear

- A single reusable visitor starts from behind the west corner every 100–140 active shift seconds and takes 6.4 seconds to walk to (-4.14, 0, 9.665). The wait lasts up to 50 seconds. Menus and focus loss pause the clock. E on the waiting visitor exchanges one cradled unit for $30 cash and daily net. Neither a whole box nor an empty hand can complete the exchange. A sale or timeout triggers a brief projected remark and departure.
- Career cash follows the existing save path. Physical stock, prop positions and the visitor timer are still session-local. Reloading can restore starter items. The preview wallet and F9 test wallet stay separate.
- A crooked board, torn cartons, ceiling and floor stains, scuffs and exposed brick use repair sites. The existing fluorescent diffuser occasionally dims using two shared materials. No new shadow map, audio or multiplayer dependency.

## Checks and limitations

- An isolated scripted Windows debug run on Intel Iris Xe / DX12 showed both visitor chairs, the unobstructed round seat, coffee and printer grouping, diagonal OP sightline, three OS pages, lit paperwork, printer focus, standing return, STAFF ONLY door and waiting visitor. The capture hooks were removed. The visitor was forced into the waiting pose for that frame. Timing, single-unit transfer, toss physics and wallet isolation were tested separately. This was not a human-paced full-shift walkthrough.
- Review moved the drain clear of the visitor, corrected UI scale on projected remarks and removed ambiguity for already-open boxes. The swivel test now checks the actual view and chair direction at both stops. A second independent review found no further blockers.
- Locked check passed without warnings. All 44 carry tests and 239 OP/clinic tests passed. The full run passed 298 of 300. The two unchanged stock tests still fail at `src/tests.rs` lines 2004 and 2082.
- Targeted formatting checks passed. Both locked debug and release builds succeeded after removing the temporary script. An isolated release copy created a Windows DX12 window on Intel Iris Xe and ran for 27 seconds without a logged error.

---

# Minor Complications · Artist Office and swivel desk · v0.9.12.7

Working baseline `ebd0538`. The standing clinic accounts interaction and the seated standby screen share a monitor. Sitting has no financial or save effects.

## Room and interaction

- The [artist export](BLENDER_ASSET_HANDOFF.md) contains a flat hierarchy with an oversized floor and solid wall pieces. The game embeds scene 0 of `assets/models/BüroEXP.glb` and fits the slabs around the openings at Office_Root (2.81, 0, 3.16). Four batches hold shell, desk contents, casters and swivel seat. The lower seat back reuses the artist's upholstery. Rust still owns trim, glazing, doors, tile finish, ceiling and collider extents.
- Both openings remain 1.92 × 2.30 m. A clear west aisle runs along X 3.69. Walk through Reception, then south through (4.91, 0, 9.24) to storage. The west pane frames Reception. Look northwest from (3.43, 1.65, 5.49) to see the actual operating table through the aligned OP pane at Z 3.08. The east window still looks into the yard.
- Approach the chair empty-handed. E parks the group 2 walker at the seat. The group 3 casters move from (5.48, 0, 5.28) toward (5.66, 0, 5.28) in 0.22 s. Free casters accept bounded nudges from the existing lower-body sensor. The seated proxy is kinematic. Desk returns, walls, ceiling and floor remain group 1.
- Mouse or A/D rotates the upper seat through ±65° with a damped spring and 1.6° lean limit. Use 1, 2, 3 or Q/E for the standby monitor, lit shift log and printer. The 0.16 s focus movement uses the same world camera. Space, S or Esc returns to (4.52, 0, 5.32). F9 or focus loss suspends the desk and releases the cursor.

## Review and verification

The first review found exit overshoot, an overly narrow diagonal approach, a static cursor and stale guide text. Exit now interpolates directly from the live pose to a verified clear standing spot. The chair checks the path past the desk corners. The amber cursor blinks only in monitor focus. Scripted Windows debug captures on Intel Iris Xe / DX12 showed both glazing layers and all three views. A second capture confirmed the moved plaster crack, corrected calendar, legible control legend, lit log and paper tray. The scripts used fixed viewpoints and drove the rig directly. They were removed from source. Physical walking and input are checked separately by automated tests. No Linux launch, manual full-shift walkthrough or frame-time benchmark was performed.

The second independent review signed off on the four fixes. A subsequent regression check found a one-unit floating-point change when reversing a sit at zero elapsed time. The exit now returns the exact captured transform until the clock advances.

- Locked check and targeted rustfmt checks passed. All 226 OP and clinic tests passed, including caster travel, diagonal approaches, both portals, swivel limits, focus cycling, F9, cursor recovery and all three exit keys.
- The full suite passed 285 of 287. The two unchanged stock assertions in `src/tests.rs` are `desktop_orders_physical_pack_and_consumes_it_once` at 2004 and `night_supply_has_deterministic_risk_expiry_and_disposal` at 2082.
- Locked debug and release builds succeeded without the capture hooks. A separate release copy started on Windows with Iris Xe / DX12, created its window and stayed up for 27 seconds without a logged error.

---

# Minor Complications · Stage 3B.1 · Carry and clinic polish · v0.9.12.6

Working baseline `bd336d9`. The [carry guide](BLACK_MARKET_AND_CARRY_BIBLE.md), [movement guide](MOVEMENT_AND_CAMERA_BIBLE.md) and [code map](CODE_MAP.md) describe the current controls. Earlier entries below preserve their original results.

## What changed

- A missed F press fell through to `release_hands`. The underlying ten-slot grid already limited capacity. Tap F now only gathers when cradling. Hold F for 350 ms with progress feedback or tap G to release. F still drops a box immediately. The 13.5 cm assist checks visibility after direct hits. An off-axis item cannot redirect a bay stocking burst.
- Installation used a radius check that stalled on loose items. `carry_install.rs` tests rotated extents in the rack envelope, including 8 cm of front clearance. Boxes get first choice of clear floor space, then loose items. Each move reserves its new position before the next search and wakes the dynamic body. Only the walker can postpone fitting.
- `walk → doctor_body::orient → carry::simulate → carry::present → doctor_body::animate` keeps camera-relative palms aligned. The 90 Hz cargo world has a group 4 sensor from 1 cm to 92 cm above the feet. Its bounded horizontal response affects free cargo alone. The walking controller still sees only static architecture. Standing turns begin past 45°, ease at up to 260°/s, shuffle and settle within 4°. The gait measures ground travel.
- Six seated gestures and 18 remarks use seat and patient identity. The first remark is eligible after 22–28 s. One speaker at a time gets a 3.5 s line with a 0.55 s fade, suppressed outside focused Reception roam. Exam uses the patient's skin at the abdominal site and keeps a fitted upper fold. OP keeps the gown.
- Fourteen independently tagged wear sites cover damaged glass, plaster, ceilings, linoleum, drains and entry paving. The pail uses the original bin footprint. There are no new shadow lights, save fields, market actions or network dependencies.

## Review and verification

The first independent review caught shoe reach near jambs, the full-cradle label, bay targeting near a loose vial and invalidating stationary renders every tick. A fixed-world shoe sweep now constrains the toe before the knee solve. Full hands always read HANDS FULL. Clear bays retain stocking priority. Seated gestures sample at 24 Hz. The second source review verified those fixes. Geometry checks also caught pipe supports and drain fasteners too close to nearby faces. The test measures tilted finishes along the actual face normal and rejects a 9 mm overlay.

- Locked check passed without warnings. All 39 carry and 217 OP/clinic tests passed. The full suite passed 276 of 278. The same two legacy stock assertions at `src/tests.rs:2004` and `:2082` still fail with the values recorded below. Those paths were left alone.
- Clean locked debug and release builds passed after removing the temporary script. An isolated release copy created the game window on Intel Iris Xe / DX12 and ran for 27 seconds without a logged error or panic. Focused rustfmt and `git diff --check` passed.
- An isolated scripted debug run on Intel Iris Xe / DX12 showed staggered seated poses, the watch gesture, the first-person walking pose, damaged glazing, the pail, exterior drain and unobstructed DELIVERY pad. The temporary capture hook was removed. The remark chip, focus/station suppression and six-profile Exam material coverage were checked in tests. No manual full shift or frame-time benchmark was performed.

## Quick route

Stay by the bench for half a minute. Look down and turn past 45°, then walk along a closed door. Try an Exam lift on a torso chart. Take a delivery box to STAFF ONLY, open it and pour some items. Gather with F, deliberately miss and try both drop gestures. Walk through the pile, then preview or buy racks while loose items touch the back wall. Verify floor clearance and whole-box and loose stocking.

---

# Minor Complications · Stage 3B.1 · Carry Pass B

See [handling and controls](BLACK_MARKET_AND_CARRY_BIBLE.md) and the [code map](CODE_MAP.md). Older 4/4 counts and velocity-following notes below describe earlier builds.

## Current behavior

Pass A is the starting point at `68d7438`. Keep the walker's current pose, swept box placement, yaw continuity and two glove contacts. Pass B introduces the ten-item package, single-type hand cradle, whole or loose bay occupancy and spills on a new hard contact. The two starter packages and F9 copies draw from eight boxes per SKU and 160 permanent item IDs. The taped carton has no inventory. No change to ordering, consumption, saved balances, networking or dependencies.

The explorer identified the raw Rapier picker index, the PreUpdate E priority, dual OpCamera markers and the need to invalidate cached frames for moving folds and items. The 3D world gets its aim from the walker. `prepare → walk → simulate → present → doctor_body::animate` keeps the contact frames and meshes together. Stock reservations are immediate. The arc, bounce and typed feedback never award another item.

## Review and playtest

- First independent review found a mismatch between scoop refusals and the environment E prompt, pickup through a bay mouth, a spill test missing oblique throws, redundant targeting, and a possible mid-flight rotation reversal. Restricted whole pickup to physical hits, gated E on an eligible offer, sampled fresh Rapier contact at speed, skipped idle input queries, derived the cue from the readout and eased remaining rotation in the nearest hemisphere. Added direct RMB, open-cap, mixed-stock, aim-loss and interrupted-release cases.
- An isolated scripted debug run on Intel Iris Xe with DX12 showed both rows, empty slots, F9 rack preview, a full bay and the ten-item hand pose. After viewing those frames, lifted the working pose at level gaze, moved it aside at floor aim and added a folded support liner, clearer cap markings and cradle recoil. The temporary capture hook was removed.
- Try F9 rack preview, pick up a box on DELIVERY, pass through the Office to STAFF ONLY and press R. Hold LMB on a bay, then E to scoop back. Grab individual items with F and stock a different bay. Compare open and closed throws. Press Esc or open the PC mid-carry. Check cursor recovery and inspect the released items. A normal shift reset keeps session stock and protects blocked doors. New Game restores the initial two supplies and carton.

## Verification scope

The second independent review signed off after checking the new modules and tracked diff. That review was source-only. The lead ran the following checks on the final gameplay code.

| Check | Result |
|---|---|
| Locked Cargo check | Passed with no warnings |
| Carry tests | 36 passed |
| All OP and clinic tests | 204 passed |
| Full suite | 263 passed, 2 unchanged legacy stock failures |
| Locked debug and release builds | Both passed after removing the capture harness |
| Focused rustfmt, documentation links and git diff --check | Passed |

The unchanged failures at `src/tests.rs` are `desktop_orders_physical_pack_and_consumes_it_once` at line 2004 (28 versus 10) and `night_supply_has_deterministic_risk_expiry_and_disposal` at line 2082 ((159, 2, 93) versus (165, 1, 83)). Neither path was edited.

An isolated release copy opened the game window on Intel Iris Xe using DX12. It stayed up for 27 seconds without a logged error or panic and was stopped by the smoke harness. Automated tests and scripted views do not establish human play comfort, exhaustive collision coverage, full-shift balance or allocation profiles.

---

# Minor Complications · Stage 3B.1 · Staff storage

Read the [handling guide](BLACK_MARKET_AND_CARRY_BIBLE.md), [floor plan](CLINIC_LAYOUT_AND_FPS_BIBLE.md) and [Office handoff](BLENDER_ASSET_HANDOFF.md). Earlier sections are historical.

## Shared wall and delivery route

The explorer identified the windowless Office south wall, former grille and drain, lawn overlap and the old assumption that the last portal led outside. The new opening centres on (4.91, 0, 9.24) or local (2.10, 0, 6.08). Cut X 3.95…5.87, Y 0…2.30 through Z 9.16…9.32. Retain the west entrance and west observation pane. Storage is X 2.81…7.01, Z 9.32…12.52 with a 3 m ceiling. The shell ends at Z 12.68 and the fence at Z 14.50. The utility fill is unshadowed.

Start at the flush DELIVERY pad (X −1.20…0.90, Z 9.62…11.32). Walk through Reception and the Office into STAFF ONLY. The $80 rack at X 3.71…6.11, Z 11.90…12.46 has two rows of three. An Office GLB must include the new opening before it replaces the placeholder.

## Dynamics

The doctor and OP tools keep their existing worlds. CargoWorld shares structural bounds and portal positions without advancing on walker substeps or resets. Group 3 hits group 1 and group 3. The walking capsule is group 2. CarryableProp drives the raised glove target, 8.5 m/s linear and 7 rad/s angular limits, 2.8 m pickup, 2.2 m release and 90 Hz CCD solver. F drops, RMB tosses, E operates the environment or seats a box after a clearance check. SupplyCrateData starts at 4/4. ShelfSlot reserves an entity until retrieval. Dev deliveries are bounded and day rollover preserves the pile. Ownership persists on disk. Individual items remain session-local. Step 2 can use is_inside_secret_room and the physical centres.

## Independent review and polish

- Pass 1 confirmed the Office cut, yard clearance, sightline and player masks. It caught an ambiguous OpCamera query. Both the HUD lens and scene lens have that marker. Require Camera3d on the cargo ray and include both lenses in the regression scene. The original diagnostic capture showed an empty delivery mat. The repeated capture showed both starter crates, the correct 4/4 prompt and the carried box between the gloves.
- Keep package straps and printed geometry inside the contact envelope (0.472 × 0.316 × 0.370 m). Test the actual mesh vertices. Use both triangles when computing face normals so triangular bevel caps have a valid facing. F9 delivery checks rotated extents. A 5 m cargo fence catches high throws above the existing 2 m hedge. An occupied threshold stays open through a shift reset.
- Allow at most 0.20 s to pull a distant centre into grip range after touching its near face. Release on loss of control even if the 3D mode stops. Sweep the slot from the real approach point. At the final rack detent match both kinematic poses to prevent a spurious launch. Segment the front lip to show all six bays. Show OWNED separately from F9 preview and prompt to clear an obstructed footprint. Add the controls to pause.
- Visual check used a temporary, removed debug camera script, isolated from normal saves. Captured the outdoor labels, raised gloves, south plaque, bare storage and preview rack on Intel Iris Xe with DX12. Shifted the delivery rows forward to keep the printed pad clear and refined the rack lips and package trim after capture. No human full-shift walkthrough, allocation profile or imported Office GLB check.

## Verification

Pass 2 re-read the contracts and verified the camera filter, door reset, pickup, cargo containment, package fit, overlay controls and rack safeguards in source. The separation helper now checks actual polygon edges when neighbouring triangles share bounding rectangles.

| Final check | Observed result |
|---|---|
| `cargo check --offline --locked` twice | Both passed without warnings |
| `cargo test --offline --locked op3d::` | 177 passed, including 11 carry tests |
| `cargo test --offline --locked` twice | 236 passed and 2 failed on both runs |
| `cargo build --offline --locked --release` twice | Both passed |
| `cargo build --offline --locked` | Normal debug build restored after removing the temporary camera script |
| Release startup | Isolated copy of target/release/Hospitalv1.exe opened the Bevy window on Intel Iris Xe, DX12. Still running after 27 seconds without a logged error or panic. Test process then stopped and temporary files removed. |
| Source checks | Focused rustfmt check and git diff --check passed |

The two unchanged stock-pricing failures are `desktop_orders_physical_pack_and_consumes_it_once` (src/tests.rs line 2004, 28 versus 10) and `night_supply_has_deterministic_risk_expiry_and_disposal` (line 2082, (159, 2, 93) versus (165, 1, 83)). Neither path was edited. Startup establishes successful launch only. Scripted debug captures and simulated inputs do not establish end-to-end manual play.

---

# Minor Complications · Stage 3A.7 · First shift

See [onboarding and visual goals](ONBOARDING_AND_VISUAL_GOALS.md) and the [movement contract](MOVEMENT_AND_CAMERA_BIBLE.md). Older pass notes below describe their original builds.

## Reproduced stop-drop

The explorer ruled out a second camera writer and separate threshold solids. A pre-fix sweep across 28 directions and six rates recorded a peak of **0.45010003 m** at both foot and eye. A separate trace caught a braking request of (0.000009616, 0, 0) m. The floor half-space reported a −1.812 m penetration with the 1.8 m capsule centred at Y 0.912. Rapier 0.36.1 enters idle penetration correction below 0.00001 m of travel and caps the correction at 25% of capsule height. It returned +0.45 m in one step. Gravity then brought the doctor back down.

The earlier tangent cast and early idle exit left this gap while braking. Motor now supplies the analytically integrated XZ and grounded downward intent of 0.20 m/s or ballistic Y in one request. It keeps grounded contacts on the common slab and guards very small airborne inputs separately. The borrowed Rapier solver applies movement once, and the ECS KCC exposes the same requested frame sum. Autostep is off and snap is 0.08 m. Real hop, stance and lens have separate responsibilities.

The regression runs 24, 30, 60, 90, 120 and 144 Hz, walks and brakes in 28 directions per rate and crosses all four open doors. It requires less than 1 mm foot drift and less than 30 mm vertical lens change per frame, including after release.

## First shift

New Game and shutdown restart open probation then terms. Continue and F9 bypass them. The native HUD reads the ledger and admission, with the station and day sheet retaining their own buttons. Day-one inherited demands and bill piles clear on payment. Arrears add FINAL NOTICE. West and south window repairs, paired health notices and room pictograms remain independent of OP picking. From the glass outward, crack, tape, timber and fastener faces sit 24, 48–72, 106–148 and 171 mm away. The card fronts stand 24 mm off their mounts, with print 22 mm further out. The header plate is 36 mm thick with 22 mm print relief. Mounted backs meet their supports at the joint. Door travel has 101 sampled positions in the regression.

## Independent review and polish

- Pass 1 confirmed the grounded pressure path and flagged tiny displacements before initial grounding, near a hop apex and in frame remainders. There are no lifts or stairs in this world. The motor rejects upward corrections beyond the requested arc plus 0.2 mm and recognises contact on the common plane. Regression coverage includes a 1 ms first tick, short remainders and a stationary 165 Hz hop.
- Legacy desk checkpoints now retain Continue without offering a misleading replacement. The survival save path requires explicit confirmation. F9 and normal rollover skip the notice. The two beats use named quota and heat limits.
- The auditor checked the condition geometry, admission and receipt priorities, F9 and change-only HUD updates. A dedicated Detail query now invalidates the render cache, independent of patient motion. The Office corkboard and folder supports are in the [Blender handoff](BLENDER_ASSET_HANDOFF.md).
- A temporary debug capture on Intel Iris Xe, DX12, produced nine 1280 × 720 frames. Scripted viewpoints included the intro, Reception, Office entrance, boarded south pane, street and a forced late ledger. Raised plaque ink contrast, added a stamped warning mark and retained CASH and RENT labels during arrears after review. The harness is removed. Captures used an isolated save and scripted poses, with no human walking or performance assessment.

## Verification

Pass 2 re-read the six design guides and checked the movement guard, legacy save path, static geometry, labels, goal transitions and Office mounting contract against source. The unused import after capture removal now lives in the test module.

| Check on the final tree | Result |
|---|---|
| `cargo check --offline --locked` twice | Both clean without warnings |
| `cargo test --offline --locked` twice | 219 of 221 passed each time, including all 161 OP and clinic tests |
| `cargo build --offline --locked --release` twice | Both passed. Debug build also refreshed successfully |
| Release startup | Isolated copy created the game window on Intel Iris Xe via DX12, ran for 27 seconds without a logged error or panic and was stopped by the smoke harness |

The existing stock-pricing failures remain unchanged. `desktop_orders_physical_pack_and_consumes_it_once` at src/tests.rs:2004 returned 28 against 10. `night_supply_has_deterministic_risk_expiry_and_disposal` at src/tests.rs:2082 returned (159, 2, 93) against (165, 1, 83). No changes to stock code or tests. The automated checks do not replace a manual full shift, motion-comfort check or allocation profile.

---

# Minor Complications · Stage 3A.6 · Walking doctor

Use the [movement and camera bible](MOVEMENT_AND_CAMERA_BIBLE.md) with the [floor plan](CLINIC_LAYOUT_AND_FPS_BIBLE.md) and [Office handoff](BLENDER_ASSET_HANDOFF.md). Previous coordinates and Stage 3A.5 test history follow below.

## Rendering and camera

- Window jambs filled part of the same volume as each wall end. Sill tops and header bottoms landed exactly on the cut faces at 1.20 and 2.28 m outside and 0.84 and 2.14 m in the observation opening. Ten-millimetre glass boxes also ended on those faces. The five openings now use one two-sided pane apiece. The wall owns the reveal, with separate casing outside each face. `Batch::rail` and `portal` divide adjoining courses. Door leaves use tiled colour regions. Tile beds sit 20 mm below finished Y 0. Walking and treatment near planes rose from 35 mm to 60 and 50 mm respectively.
- `sync_room_lighting` used the walker’s X and a Z cut at 3.08 m to reparent one spotlight and two fills, also replacing ambient and clear colour. `lighting::spawn` now fixes three spots and six point fills to the three persistent roots. Only OP casts shadows. Legacy desk lights stay on the separate hidden root. Ambient brightness stays at 490 and sky RGB at 121/139/143. An 8 × 5 × 6 CPU cluster grid bounds per-pixel work. Only the lamp purchase redirects one bounce.

## Movement and avatar

`movement::TUNE` sets 4.25 / 6 / 2.10 m/s for walk, Shift and Ctrl or C. Exponential acceleration and braking rates are 18 and 26 per second. KCC radius 0.35 m, standing/crouched heights 1.80/1.20 m and foot clearance 0.012 m. The centre moves half the height change and standing requires an upward capsule sweep. Eye heights 1.65/1.05 m ease at 17/s. Space reaches 0.24 m with gravity 9.81, 100 ms of coyote time and a separate 100 ms buffer. Landing uses a 20/s critical spring with 33 mm reference dip. FOV 70–74°, bank up to 1.4°, lens rate 12/s. Gait advances 3.45 rad/m with a 34% crouch cadence increase. Figure-eight amplitudes at walk are 14 mm sideways and 11 mm vertical.

`DoctorBodyRig` is a yaw-only, headless child of the walker. Eleven articulated parts use seven meshes and a shared matte material. The coat is offset 0.14 m back. A right-glove CarrySocket lives at local (−0.049, −0.347, −0.054). No part casts shadows or has a collider. Walking layer 2 accepts building layer 1. The KCC and analytical station rays stay separate. Station, menu, F9, lost focus and lens handoff suppress the local rig. No loose-item simulation or network runtime was added.

## Stage 3A.6 audit and verification

Pass 1 rechecked glazing, illumination, body visibility, picking, stance and camera isolation. It identified a 23 mm overlap on the garden fence with only 1.5 mm of face separation, shallow occupancy inserts and nearly flush lettering at Reception, RENT DUE and the Office board. The fence now meets its cap at Y 0.343 m. The posts and pickets begin at the top of that cap. The inserts project 20 mm, and the lettering clears its backing by at least 16 mm. Crouched elbows now raise the gloves above the knees.

The timing test found a roughly 5 mm mismatch over the initial 60/120 Hz sprint. The solver was steering slightly into a broad box collider every tick. Level motion now casts tangent to a Rapier half-space with one stable normal. The four existing fence colliders still bound the walkable area. Predicted contact alone no longer consumes the buffered hop. Tests retain the 1 mm travel tolerance.

Eight automated debug captures on Intel Iris Xe via DX12 showed Reception, standing and moving look-down poses, a crouch, the observation window, the OP approach and inner doorway, and the street facade. The test used scripted positions and input. The screenshot hook was removed before final verification. The stills predate the final polish. These stills cover selected angles. They cannot establish flicker-free motion or performance at every resolution.

Pass 2 re-read the contracts and verified the corrected geometry, one fixed shadow key, support plane, 12 cm glove clearance test, masks and grip, and camera reset. The final sprint and braking test checks 30, 60, 120 and 144 Hz. All four sprint positions agree with the analytic result within 1 mm and stopping positions agree across rates within 1 mm.

| Stage 3A.6 check | Outcome |
|---|---|
| `cargo check --offline --locked` twice | Both successful, no warnings |
| `cargo test --offline --locked op3d::` | 150 passed, 60 filtered |
| `cargo test --offline --locked` twice | Both runs passed 208 of 210. The two unchanged stock tests below failed both times |
| `cargo build --offline --locked --release` twice | Both successful |
| `cargo build --offline --locked` | Debug executable rebuilt without capture code |
| `rustfmt --check` on the updated clinic modules and `git diff --check` | Passed |
| Normal release startup | An isolated copy created the Minor Complications window via DX12 on Intel Iris Xe and remained running for 27 seconds without a logged error or panic. The test stopped that copy |

The two outstanding failures are `tests::desktop_orders_physical_pack_and_consumes_it_once` (src/tests.rs:2004, 28 vs 10) and `tests::night_supply_has_deterministic_risk_expiry_and_disposal` (src/tests.rs:2082, (159, 2, 93) vs (165, 1, 83)). Both match Stage 3A.5. No stock code or tests were edited. Manual full-day play, motion comfort, an exhaustive moving-angle check, profiling of frame rate and heap allocation, and the artist's eventual Office mesh remain outside this verification.

Playtest by strafing along both sides of the west Office glass and the street windows. Open OP and move back and forth while watching the table. Look down at the shoes during a Shift sprint. Hold C at the observation sill and release it. Try Space in Reception, then enter Diagnose and open F9. Check that gait, bank and the doctor disappear and the cursor is usable.

# Stage 3A.5 · Continuous hospital

This supersedes the earlier replica bay. Read the [floor plan](CLINIC_LAYOUT_AND_FPS_BIBLE.md), [Office modelling contract](BLENDER_ASSET_HANDOFF.md), [code map](CODE_MAP.md) and [future backlog](FUTURE_IDEAS.md). No gameplay dependency changes. Cargo.lock resolves Bevy 0.20.1, bevy_rapier3d 0.37.0 and Rapier 0.36.1.

## Physical layout

All locations use metres with Y up, north −Z. Finished floor Y 0. Entrance spawn (−1.05, 0, 8.26). Only the start of a clinic session or day resets the walking position. The score sheet, the terminal, the referral and a signed report never supply a player destination.

| Zone | X | Z | Anchor or fixture |
|---|---|---|---|
| Reception | −9.20…2.65 | 3.16…9.16 | 3 m ceiling. Seat centres X −2.74 at Z 4.10, 5.12 and 6.14, facing east. Cushion Y 0.432 |
| Private Office | 2.81…7.01 | 3.16…9.16 | Root (2.81, 0, 3.16). 4.20 × 6.00 × 3.00 inside and 4.52 × 6.32 × 3.24 outside |
| Diagnose | −9.00…−2.60 | −2.886…3.00 | Translation (−5.80, 0, −1.136). Table top Y 0.97, ceiling 3.00 |
| OP | −2.4162…2.65 | −2.886…3.00 | Original origin. Top Y 0.98466. Ceiling 2.537. Prep (−1.28, 0.88917, 1.04) |
| Grounds | −14…12 | −7.50…14.50 | Common walking slab. Four solid fence runs. Flush concrete apron south of Reception |

Door centres in X/Z are (−5.80, 3.08) for Diagnose, (0, 3.08) for OP, (2.73, 7.65) for Office, and (−2.60, 9.24) for the street. Four 0.48 m panels telescope in pairs over 0.54 s. All openings finish at 1.92 × 2.30 m. E toggles the portal, including when open. Occupied thresholds reject a close and reverse a closing motion. Leaf transforms and fixed Rapier colliders share the same travel value.

Office_Root uses the northwest inside corner. Office_PC_Anchor is (6.32, 1.16, 5.10). Office_Desk is (6.36, 0, 5.10). Office_Door_Anchor is (2.73, 0, 7.65). Office_Window_Opening is (2.73, 1.49, 4.87). West glass spans Z 3.60…6.14 and Y 0.84…2.14. The optional first scene of assets/models/office.glb replaces only OfficePlaceholderShell. Rust owns every gameplay socket and all glazing, moving doors, interaction and collision.

## Runtime boundaries

- `Rooms::show` keeps the treatment roots and building resident together. `scene::assemble` retains the actual OPSaalEXPUPDATED table, lamps, cart, viewer, prep and stool. The building supplies the architectural shell instead of double floors. Both room benches retain their local positions. The legacy desk scene is outside normal walking navigation.
- `Room3d::offset` supplies the Exam root and final lens translation. `Room3d::local_ray` subtracts it for picking. The OP root remains identity. OP overview eye (0, 2.12, 2.74), Diagnose world eye (−5.80, 2.64, 2.644). The single shared Camera3d eases between walking and fixed lenses over 0.32 s. The separate Camera2d continues to present the HUD.
- `FirstPersonController` keeps a separate PhysicsWorld. Its KinematicPositionBased capsule has half segment 0.55 and radius 0.35. Rapier move_shape uses a borrowed capsule, only_fixed queries and complementary walking/building masks. KinematicCharacterControllerOutput carries grounding and actual travel. No surgical ray or tool query can reach the walking world. Current standing and crouched values appear in the movement contract above.
- E uses a fixed bank of 2.8 m ray tests. `CameraControlMode` chooses FirstPersonRoam, StationLocked or UiOverlay. CursorOptions locks the focused walking window only. AccumulatedMouseMotion ignores the first nonzero delta after a grab. F9 deliberately bypasses walking. The permanent light rig above replaces the original room switch.
- E at a seat admits that person to Diagnose without moving the player. The Diagnose table also takes the next chart. A validated referral releases the operator at the same spot. Walk to OP for surgery. An empty OP table allows practice. Only the assigned treatment bed shows the patient. The third receipt leads to the existing overview.
- `terminal.rs` shows live funds, rent, heat, progress and the oldest waiting intake. Terminal and day-end upgrades share the once-only investment transaction and owned bits. A live purchase refreshes effects and solids while preserving the player's pose and doors. Supply orders and stash records remain offline.

| Upgrade | X | Y | Z |
|---|---|---|---|
| bulk_sutures | −8.80…−8.02 | 1.68…2.01 | 8.705…9.065 |
| shredder_retainer | −6.40…−5.84 | 0…0.84 | 8.48…9.10 |
| coagulant_tray | 1.94…2.50 | 0…0.72 | −1.95…−1.22 |
| precision_lamp | −1.94…−0.98 | 1.96…2.537 | −0.74…0.12 |

Stage 3B can extend InteractableKind at walkin_anchor (−7.64, 0, 4.78) and stock_shelf_anchor (−8.41, 1.30, 8.885). See FUTURE_IDEAS for the deferred dynamic clutter proposal.

## Stage 3A.5 audit pass 1 and polish

- Found terminal state leaking over an F9 jump. Restricted rendering to active walking sessions and isolated input behind overlays. Rejected admission to the wrong station after referral.
- Kept station navigation and tool input blocked for the entire camera blend, hid stale station UI during it and moved final interpolation after input. The first frame using a new station ray now has a propagated pose. Physical monitors clear inactive cases and refresh on return from F9.
- Used the monitor cart's plinth footprint to separate it from the table. Fitted a low linen box under the drawer travel in the blind west gap. Shifted the movable stool to open the prep approach. Restore a conflicting stool to its previous clear pose when returning to the parked walker.
- The initial clearance test grazed the shredder with its safety margin. The measured route turns north earlier at Z 7.53. The walking tests exercise actual closed, opening and open shutters, ground contact, table contact, sliding and the exterior fence.

## Stage 3A.5 verification

An isolated debug build on Intel Iris Xe via DX12 captured eight automated views and exited 0. Inspection covered Reception, all three patients through the Office glass, the PC, exterior walls and entrance, both treatment bays and both locked overview lenses. Diagnostic camera positions were scripted. The capture hook was removed. These captures predate final polish.

The second audit re-read the five design contracts and checked the implementation against the first pass. The revised gap between prep and stool measures 1.233 m. The live clinic, cursor, door, window, prop and coordinate tests use the shared geometry or ECS systems. They do not measure pixel-perfect mesh intersections or frame rates.

| Final check | Observed result |
|---|---|
| `cargo check --offline --locked` twice | Both passed without warnings |
| `cargo test --offline --locked op3d::` | 137 passed, 60 filtered out |
| `cargo test --offline --locked` twice | Each run passed 195 of 197. Same two stock-pricing failures below |
| `cargo build --offline --locked --release` twice | Both passed |
| Normal release startup | Isolated copy created the Minor Complications window on Intel Iris Xe via DX12. Still running after 27 s with no logged error or panic. Test process then stopped |
| Optional model path | Second isolated release launch with a temporary copy of the existing OP model at assets/models/office.glb also ran for 27 s without a logged error. No asset-specific log confirmed the final mesh. The artist's model was unavailable |

The two pre-existing failures are `tests::desktop_orders_physical_pack_and_consumes_it_once` at src/tests.rs:2004 (28 vs 10) and `tests::night_supply_has_deterministic_risk_expiry_and_disposal` at src/tests.rs:2082 ((159, 2, 93) vs (165, 1, 83)). Stock pricing and its tests are untouched.

Manual verification remains for playing a complete patient day, checking mouse capture through Windows Alt-Tab, and verifying the artist’s actual Office GLB against the documented cuts and sockets.

## Playtest

From Reception turn right, open Office, look west through the glass and use the PC facing east. Purchase a contract and close the terminal. Return through the same door. Check the physical upgrade, select a seated patient, walk through Diagnose and use the table. Complete the chart and referral. Walk through OP, operate, acknowledge the report, and exit through the south street doors. Walk back along the apron and check the windows from outdoors.
