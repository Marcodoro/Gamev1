# Minor Complications · Stage 3A.5 · Continuous hospital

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
- `FirstPersonController` keeps a separate PhysicsWorld. Its KinematicPositionBased capsule has half segment 0.55 and radius 0.35. Rapier move_shape uses a borrowed capsule, only_fixed queries and complementary walking/building masks. KinematicCharacterControllerOutput carries grounding and actual travel. No surgical ray or tool query can reach the walking world. Eye 1.65, walking 4.25 m/s, Shift 6, FOV 70°, pitch ±78°, gravity 9.81, step 0.12, snap 0.14, travel-only bob up to 12 mm.
- E uses a fixed bank of 2.8 m ray tests. `CameraControlMode` chooses FirstPersonRoam, StationLocked or UiOverlay. CursorOptions locks the focused walking window only. AccumulatedMouseMotion ignores the first nonzero delta after a grab. F9 deliberately bypasses walking. The same key and two fill lights serve all zones.
- E at a seat admits that person to Diagnose without moving the player. The Diagnose table also takes the next chart. A validated referral releases the operator at the same spot. Walk to OP for surgery. An empty OP table allows practice. Only the assigned treatment bed shows the patient. The third receipt leads to the existing overview.
- `terminal.rs` shows live funds, rent, heat, progress and the oldest waiting intake. Terminal and day-end upgrades share the once-only investment transaction and owned bits. A live purchase refreshes effects and solids while preserving the player's pose and doors. Supply orders and stash records remain offline.

| Upgrade | X | Y | Z |
|---|---|---|---|
| bulk_sutures | −8.80…−8.02 | 1.68…2.01 | 8.705…9.065 |
| shredder_retainer | −6.40…−5.84 | 0…0.84 | 8.48…9.10 |
| coagulant_tray | 1.94…2.50 | 0…0.72 | −1.95…−1.22 |
| precision_lamp | −1.94…−0.98 | 1.96…2.537 | −0.74…0.12 |

Stage 3B can extend InteractableKind at walkin_anchor (−7.64, 0, 4.78) and stock_shelf_anchor (−8.41, 1.30, 8.885). See FUTURE_IDEAS for the deferred dynamic clutter proposal.

## Audit pass 1 and polish

- Found terminal state leaking over an F9 jump. Restricted rendering to active walking sessions and isolated input behind overlays. Rejected admission to the wrong station after referral.
- Kept station navigation and tool input blocked for the entire camera blend, hid stale station UI during it and moved final interpolation after input. The first frame using a new station ray now has a propagated pose. Physical monitors clear inactive cases and refresh on return from F9.
- Used the monitor cart's plinth footprint to separate it from the table. Fitted a low linen box under the drawer travel in the blind west gap. Shifted the movable stool to open the prep approach. Restore a conflicting stool to its previous clear pose when returning to the parked walker.
- The initial clearance test grazed the shredder with its safety margin. The measured route turns north earlier at Z 7.53. The walking tests exercise actual closed, opening and open shutters, ground contact, table contact, sliding and the exterior fence.

## Verification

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
