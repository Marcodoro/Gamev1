# Clinic storage and carry · Stage 3B Step 1, Pass B

## What the player can do

Two fictional ten-item packages start outside on DELIVERY. SED-X has a sage band and capped round vials. COAG-V has a rust band and squared cartridges. The plain taped carton in STAFF ONLY has no inventory or lid. Carry it, drop it or throw it. It cannot rack or accept items.

| Reticle and hands | Action |
|---|---|
| Package body | F takes the whole package. Aim at the printed side to retrieve an open one with its contents intact. |
| Held supply box | R opens or closes. LMB opens a shut box. Release and press again to dispense. F drops. RMB throws. Close before a hard landing to keep the contents. |
| Visible cap through an open, still rim, loose item or stocked bay | F takes a single item. Repeat to gather up to ten matching items on the two-hand liner. A full or mixed cradle explains the refusal. |
| Open package or cradle aimed at a bay | Hold LMB to stock the bay. A bay accepts one whole crate **or** ten individual items of one type. E racks a whole supply box only in an empty, clear bay. |
| Open package with room | Hold E over loose items or a stocked bay to pull matching items into the first vacancies. An empty box keeps its printed SKU. |
| Cradle over a matching open, stationary package | Hold LMB to put items back. Tap F only gathers. Hold F for 350 ms or press G to drop the stack. RMB tosses it. |
| Open package or cradle over ordinary surfaces | LMB pours one live item. Hold to continue. A stocking burst stops transferring on lost aim. Release and press again to change destinations. |

E also operates doors, stations and the Office PC. Keep UI labels and input ownership together. Only focused FirstPersonRoam controls cargo. Exam, OP, menu, F9, pause, transitions and loss of focus release the grip. Surgery keeps its own RMB forceps.

## Simulation and presentation

- `carry.rs` owns the parcel pool, `PropCarryState`, six `ShelfSlot`s, the current holder and the frame order. `CarryProfile` supplies grip anchors, ergonomics and throw tuning. Pull in 140 ms (plain carton 125 ms), drop in 80 ms, toss in 70 ms, seat in 160 ms. Use a 2.8 m closest-hit ray and a 2.2 m abnormal stretch guard. A missed item ray admits a 13.5 cm radius assist with a second line-of-sight check. A direct hit or a clear bay for stocking takes priority. The rack mouth authorizes placement only. Taking a whole box requires hitting its body.
- Pass A's pose is swept kinematic. `clinic_fps::walk` supplies `roam_pose`. `carry_motion.rs` applies bounded inertia, gait and landing response. `carry_physics.rs` tucks the desired volume against the world with 8 mm skin. The final pose drives the object and both glove anchors together via `CarryVisuals` and `doctor_body::fit_arms`. Keep hemisphere continuity at yaw wrap. Never chase the camera with a velocity spring. Neither OpCamera is a carry input.
- The separate 90 Hz `CargoWorld` uses group 3 for cargo, 1 for the building and no interaction with the group 2 walker. Loose props are Dynamic with CCD and accept a one-way group 4 sensor at the doctor's feet. Only group 3 free bodies respond. Held and parked props, casts and picks ignore this sensor. Racked boxes and stocked items use KinematicPositionBased. Box and cradle contents have no live collider while contained. A new hard contact at 3.2 m/s or faster spills open contents. The release search checks walls and same-tick reservations. A held box bump cannot spill.
- `carry_stock.rs` preallocates 160 permanent item identities for 16 packages. Eight boxes per SKU plus one plain carton. No per-click spawning. Each `Grid` has ten optional IDs. `transfer` checks type, capacity and clearance before changing a single owner. A flight is already owned by its destination. A moving receiver updates its endpoint. The shot is visual and cannot settle a second time.
- `carry_controls.rs` owns targeting, blocked reasons and a 100 ms held-input cadence. `carry_art.rs` bakes shared matte meshes. The four folds open over 180 ms to 125° and settle at 112°. The working pitch is 12°. Transfers use a cubic horizontal ease with 115 mm parabolic lift, 100 ms into hands or 115 ms otherwise. A 6 mm, 1.5° recoil decays over 80 ms. A 90 ms squash returns to unit scale. `CarryJuiceEvent` is a typed Bevy message for future feedback. Keep feedback downstream of ownership.
- The $80 rack uses bit 16 in the existing upgrade registry. PC and day sheet share the purchase. `carry_install.rs` reserves the rack bounds plus 8 cm in front. Loose crates and items move to clear space in the annex, then wake under gravity. Only a walker in the footprint delays installation. Stepping clear retries automatically. Boards at Y 0.40, 1.10 and 1.94 use the same dimensions for art and physics. The six bays centre at X 4.11, 4.91 and 5.71, Z 12.18. Keep both leaves and occupied thresholds safe across shift resets.

## Office and street

Ten independent Office objects use the same F pickup, F drop, RMB toss and wall sweep. The reading light follows the lamp. Static furniture and the caster seat stay separate. See `desk_props.rs` for spawn points and collision sizes.

At the front wall, E trades one cradled SED-X or COAG-V unit for $30 when the visitor is waiting. A closed or open package cannot be traded directly. Set an open package down, aim at a cap and press F. The unit leaves the bounded pool until reset. The clinic posts the credit to cash and daily net without counting a visit or procedure payment.

## Lifecycle and three-step plan

1. **Physical handling is live.** F9 queues either delivery or previews the rack without charging. Removing preview releases stored items to physics. Piles, contents, lids and stocked bays survive patient and day changes in the session. New Game restores the starter pool. Reload restores purchased hardware with fresh starter contents. Physical inventory is not saved.
2. **Ordering and use are deferred.** Before enabling either, reconcile the ten-item physical package with the existing stock ledger and design save migration. Keep a single owner and avoid duplicate charges or consumption. Ordering, purchase charges and treatment consumption remain deferred.
3. **The exterior visitor is live.** One wait lasts 50 seconds. Arrival cycles take 100–140 seconds of active shift time. Inspections remain future work. Query the actual position with `is_inside_secret_room` and keep any encounter decisions separate from item handling. See the [floor plan](CLINIC_LAYOUT_AND_FPS_BIBLE.md) and [Office handoff](BLENDER_ASSET_HANDOFF.md).
