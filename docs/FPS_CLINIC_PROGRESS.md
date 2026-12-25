# Minor Complications · Stage 3A · Walkable clinic

Read the [layout and controller contract](CLINIC_LAYOUT_AND_FPS_BIBLE.md) and [code map](CODE_MAP.md) before changing this room. The original Exam, X-ray and operating scenes remain separate close-up stations. The clinic's table and rib film are low-poly room models. The actual patient's film, procedures and tools live in the stations.

## Controller and rendering

Cargo.lock resolves Bevy 0.20.1, bevy_rapier3d 0.37.0 and Rapier 0.36.1. The local `FirstPersonController` uses `RigidBody::KinematicPositionBased`, `Collider::capsule_y(0.55, 0.35)`, `KinematicCharacterController` and `KinematicCharacterControllerOutput`. Its separate metre-scale `PhysicsWorld` uses fixed cuboids, unit collider scale, a borrowed capsule and Rapier's `control::KinematicCharacterController::move_shape` with `QueryFilter::only_fixed()`. The controller steps the actual kinematic body and reads its pose. The bridge avoids per-step shape cloning. No shared tool physics or extra camera plugin.

- Capsule height 1.80 m, floor gap 0.012, eye 1.65. Gravity 9.81 m/s², 0.12 m max step, 0.25 m minimum tread, floor snap 0.14 m. Grounding is predictive, so keep descending to the floor gap before sleeping.
- WASD 4.25 m/s, Shift 6.0 m/s, 70° vertical FOV, pitch ±78°, 0.0024 radians per mouse unit, 12 mm maximum vertical bob from measured travel. Start pitch −0.115 radians.
- PreUpdate after Bevy input runs F9, local actions, the room switch, then cursor ownership. `Window.focused` and `CursorOptions` determine the grab. Only focused `FirstPersonRoam` locks and hides. Ignore the first nonzero `AccumulatedMouseMotion` after capture. `UiOverlay` covers focus loss, pause, ledger, shelf, day end, shutdown and F9. `StationLocked` gives the mouse back to Exam, Office and OP.
- `walk` and `camera::navigate` share one world `Camera3d` with exclusive room predicates. The HUD uses the existing 2D camera. F9 consumes the click while the lens and day sheet still follow the room. One shadow key and two existing unshadowed fills serve the room. Buying the lamp redirects the bay fill. No changes to AA, scene resolution, instrument picking or the settlement boundary.

## Metres and interaction anchors

+Y is up. The street is south (+Z). Interior X ±4.25, Z ±3.25, Y 0–3. Feet start at (0, 0, 2.68) facing −Z. After a signed report and return, feet are at (0, 0, −1.10) facing +Z. New days and new clinics start at Reception. All X/Z ranges below describe the walking room in `clinic_world.rs`.

| Zone or fixture | X | Z | Mounting / use |
|---|---|---|---|
| Reception | −4.25…1.10 | 0.16…3.25 | Locked street door centred on X 0 at Z 3.25 |
| Bench | −4.24…−1.15 | 0.20…0.91 | Y 0.432, knee guard through Z 1.32 |
| Waiting seats | −1.65, −2.67, −3.69 | 0.62 | Seeded patient meshes facing +Z. E admits the selected chart |
| Counter | −3.72…−1.52 | 2.54…3.20 | Top Y 1.00. Aisle 1.22 m |
| Supply and Ledger | 1.10…4.25 | 0.16…3.25 | Both face +Z |
| Supply rack | 1.16…2.10 | 0.20…0.67 | Top Y 2.08. E shows the stock access notice |
| Ledger | 2.12…3.60 | 0.20…0.90 | Desk Y 1.00. E shows rent, cash, heat and equipment |
| Partition opening | −0.96…0.96 | 0…0.16 | 1.92 clear by 2.35 high |
| OP bay | −4.25…4.25 | −3.25…0 | Lightbox centred at (0, 1.63, −3.25) |
| Table | −1.20…1.20 | −3.18…−2.20 | Top Y 0.91. E takes the oldest patient or resumes the active chart |
| Cart | −1.96…−1.24 | −3.20…−2.43 | Wheels on the tile |
| Cabinet | 2.50…4.19 | −3.20…−2.59 | 1.30 m from the table |

`ClinicUpgradeSpec.prop` selects a `ClinicPropAnchor`. Prebuilt meshes and the walking solids follow the career's owned upgrades. The split rack leaves a cubby for thread. The overhead lamp stays clear of the capsule.

| Upgrade | X | Y | Z |
|---|---|---|---|
| bulk_sutures | 1.24…2.02 | 1.68…2.01 | 0.255…0.615 |
| coagulant_tray | −2.56…−2.00 | 0…0.72 | −3.18…−2.45 |
| precision_lamp | −0.85…0.85 | 2.12…3.00 | −3.10…−2.24 |
| shredder_retainer | 3.64…4.20 | 0…0.84 | 0.22…0.84 |

## Pass 1 and polish

- Moved the cabinet clear of wall trim, shifted the north louvers, shortened the counter, seated the cart drawer, raised the bench rim and trimmed cushion fronts to Z 0.84 for short shins. Split the rack to remove a redundant solid around the thread.
- Kept station reframing and day-sheet visibility active on consumed F9 edges. Corrected cursor change detection and guarded the first nonzero delta. Added notice revision to the HUD cache and invalidated the pose on title and day reset even with a repeated preview seed.
- The first multi-rate test caught an idle stop 4 cm above the floor gap. The corrected test passed at 30, 60 and 144 Hz. GPU captures showed the entrance sign behind the status strip and the rail through the drape. Raised the starting gaze, moved the rail and bracket, adjusted the drape, added service sockets and lifted bay fill.

## Stage 3B extension points

`walkin_anchor` is (−2.52, 0, 1.90). `stock_shelf_anchor` is (1.63, 1.30, 0.435). Future visitors and inventory can add a bounded `InteractableKind` target. The centre ray checks a fixed bank of volumes up to 2.8 m and stops at the partition. Keep `CameraControlMode` local. Route shared chart decisions through `ClinicState::visit` and invoices through the existing settlement function. No visitor, stock purchase, multiplayer or audio systems were added.

## Verification

A hidden isolated debug copy ran on Intel Iris Xe via DX12, saved automated views of spawn, seating and the bay, then exited with code 0. These were inspected before the final framing adjustments. No manual end-to-end patient day, physical mouse capture or Alt-Tab walkthrough has been performed. The debug capture harness was removed.

## Pass 2 checks

The reviewer re-read the four design guides and checked the corrected fit, material and lighting budget, camera handoffs, cursor boundaries, upgrade mapping and layout tables against source. The review found one more path for a held Exam tool to pan behind F9. The final input guard covers that path.

- `cargo check --offline --locked --quiet --message-format=short --color never` passed without diagnostics. `cargo build --release --offline --locked` succeeded. The new clinic modules and upgrade registry passed `rustfmt --check`.
- Two full `cargo test --offline --locked --quiet` runs each passed 189 of 191 tests, none ignored. The focused `op3d::` run passed 131/131. All controller, layout, camera, upgrade, patient, procedure and day-cycle tests passed. Both runs exited nonzero with the same two known stock-pricing failures in `src/tests.rs`. `desktop_orders_physical_pack_and_consumes_it_once` at line 2004 observed 28 against 10. `night_supply_has_deterministic_risk_expiry_and_disposal` at line 2082 observed (159, 2, 93) against (165, 1, 83). Stock pricing and its tests were left alone.
- A separate hidden release copy opened the Minor Complications window via DX12 on Intel Iris Xe and stayed alive for 27 seconds without a logged error or panic. The smoke harness stopped that copy intentionally and exited 0. This verifies startup only.

## Manual playtest route

Choose PLAY CLINIC, inspect a waiting patient, and walk right to the shelf and ledger. Use E and Esc at each. Walk through the arch and aim at the table, or aim directly at a seat to choose a chart. Press E, complete Exam and OP, acknowledge the report and check the return near the bay. Repeat through the third report, buy equipment if funds allow, then start the next day and check its placement. Try F9 from walking, a zoomed station and the day sheet. Alt-Tab away and back to check cursor capture on the local Windows setup.
