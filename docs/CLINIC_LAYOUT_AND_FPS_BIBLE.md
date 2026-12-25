# Minor Complications · Clinic layout and first-person contract · Stage 3A.5

Read the [onboarding and visual goals](ONBOARDING_AND_VISUAL_GOALS.md), [movement and camera bible](MOVEMENT_AND_CAMERA_BIBLE.md), [art bible](LOW_POLY_ART_BIBLE.md), [style contract](STYLE_CONTRACT.md), [UI principles](UI_DESIGN_PRINCIPLES.md), [Blender handoff](BLENDER_ASSET_HANDOFF.md) and [verification record](FPS_CLINIC_PROGRESS.md). This plan supersedes the earlier single-room cutaway and compact replica table.

## One building, one camera

All distances are metres. +Y is up, north is −Z. Floor Y is zero. Keep the shortest trip from the admission bench to Diagnose and on to OP free of clutter. One shared walking slab and continuous walls enclose the actual treatment fixtures.

| Finished space | X | Z | Clear height |
|---|---|---|---|
| Reception and waiting | −9.20…2.65 | 3.16…9.16 | 3.00 |
| Private Office | 2.81…7.01 | 3.16…9.16 | 3.00 |
| Staff storage | 2.81…7.01 | 9.32…12.52 | 3.00 |
| Diagnose | −9.00…−2.60 | −2.886…3.00 | 3.00 |
| OP | −2.4162…2.65 | −2.886…3.00 | 2.537 |
| Yard inside fence | −14…12 | −7.50…14.50 | Open sky |

Start at (−1.05, 0, 8.26) looking north. The waiting row faces east at X −2.74 and Z 4.10, 5.12, 6.14. Reuse seeded Stage 2 postures, accessories and blink motion on the bench. Preserve a clear eye line through the Office's west glass at X 2.73, Z 3.60…6.14 and Y 0.84…2.14. Keep desk furniture, door pockets, decals and lights out of the sightline. Never display raw character statistics.

| Door | Centre X, Z | Clear interval |
|---|---|---|
| Diagnose | −5.80, 3.08 | X −6.76…−4.84 |
| OP | 0, 3.08 | X −0.96…0.96 |
| Office | 2.73, 7.65 | Z 6.69…8.61 |
| Staff storage | 4.91, 9.24 | X 3.95…5.87 |
| Exterior | −2.60, 9.24 | X −3.56…−1.64 |

Openings are 1.92 wide by 2.30 high, with 0.16 thick walls. Retain at least 1.6 m of finished door width, 1.2 m usable aisles and 0.875 m from the walking centreline to either jamb. E toggles paired two-stage sliding leaves. Render and collide from the same panel positions. Never time a door shut. A capsule in the threshold blocks or reverses a close. Keep E available on the empty portal so an open door can be closed from either side.

## Staff storage and delivery

The new south Office opening leads into a 4.20 × 3.20 m utility room. The rear wall ends at Z 12.68, leaving 1.82 m before the fence. The outside delivery pad spans X −1.20…0.90, Z 9.62…11.32. Walk from it through the street door and Reception, turn into the Office, then turn south. The private observation window remains clear.

Use the [carry guide](BLACK_MARKET_AND_CARRY_BIBLE.md) and [Office handoff](BLENDER_ASSET_HANDOFF.md). The optional rack occupies X 3.71…6.11, Z 11.90…12.46, height 1.94. During fitting, relocate loose items inside the rack envelope plus 0.08 m on the aisle side. Wait only for the walker to step clear. F takes or releases a parcel. Tap F to gather individual items. Hold F or tap G to drop the stack. RMB tosses and E operates doors or a clear shelf bay. Preserve the doctor's independent grounding and station input.

## Admission and treatment

- Aim at a seat and press E to assign the chart. Remain beside the seat. The Diagnose table can also call the oldest patient. Its centre is (−5.80, 0.97, −1.136).
- The clipboard validates the referral. Signing releases the view at the same Diagnose station. Walk through the hall to OP. A chart awaiting diagnosis must not start surgery. E at the real OP table without an admission permits practice.
- Keep OP in the original metric frame. The imported surgical table, lamps, cart, prep, wall viewer, instruments and all surgical physics stay at their real positions. The building supplies the architectural shell. Shift the Exam root once by (−5.80, 0, −1.136), translate its lens into world space and subtract that same offset from station rays. Preserve local sockets and tools.
- Keep one active 3D camera. Its fixed overviews must fit inside the shell and see all work surfaces. Ease lens and pose into and out of treatment, freeze picking during handoff, and retain the parked walking body. Reports return to the same bay. Only a new session or day starts at Reception. F9 is the deliberate developer bypass.
- Use isolated Rapier worlds for the capsule and instruments. The 1.80 m kinematic capsule has radius 0.35, eye height 1.65, gravity, 0.08 m snap and slide with autostep disabled. Walk at 4.25 m/s or Shift at 6.0. Hold Ctrl or C for the foot-anchored 1.20 m capsule and 1.05 m eye. Space hops 0.24 m. Use a 70–74° lens, pitch ±78° and travel-only bob. Station rays only consider the fixed active work surfaces and tools.
- Lock and hide the cursor only in focused FirstPersonRoam or SeatedAtDesk. Ignore the first nonzero delta after a grab. StationLocked and UiOverlay restore the mouse. Lost focus, F9, ledger, terminal, pause, day overview and shutdown must suppress walking and look. The 2.8 m centre ray stops at walls, glass and portals. Keep the dot and world prompts exclusive to roaming. The chair has its own single-line control legend.

## Office routes and controls

The [fitted Office](BLENDER_ASSET_HANDOFF.md) faces north. Enter from Reception through the west portal at (2.73, 7.65). Cross the open south aisle toward X 4.27. Look north for the blue round stool or continue east to X 4.91 and turn south for STAFF ONLY at Z 9.24. Both routes stay on the shared floor. Leave both door openings and panel pockets unobstructed.

The north desktop spans X 3.555…5.41 and Z 3.322…3.90. Its drawer return extends south on the left at X 2.974…3.555 to Z 5.73. The right wing runs at X 4.86…5.41 to Z 5.633. Both visitor chairs face the desk from the east. Group 1 boxes follow the U and the visitor seats. Approach the central opening from the south. A chair interaction ray crossing a worktop or visitor chair in plan view must fail, even from a jump.

- **Standing** · E on the monitor opens **Clinic Accounts**. Check status and the waiting chart or buy upgrades through the existing ownership and ledger path. Close or Esc returns to the aisle.
- **Sitting** · With hands empty, aim at the backless stool and press E. Its nominal floor pivot moves from (4.27, 0, 4.80) to (4.27, 0, 4.62) over 0.22 s. The stool uses the cargo solver. Mouse or A/D swivels within ±65°. Space, S or Esc stands at (4.27, 0, 5.85).
- **At the monitor** · The seated Urgent Care OS is read-only. Keys 1, 2 and 3 select Financial Summary, Probation & Heat and Patient Manifest. The display reads the live clinic state. Purchases stay in standing Clinic Accounts.
- **Changing view** · Q/E cycle physical targets over 0.16 s. The monitor is on the right at (5.18, 1.056, 3.713), the blotter ahead at (4.22, 0.82, 3.65) and the printer on the left at (3.27, 0.90, 4.42). Away from the monitor, 1/2/3 select these views directly. Keep number keys exclusive to OS pages while the monitor is focused.
- **Pickup** · F picks up or drops one binder, lamp, keyboard, coffee pot, mug, bin or file stack. RMB tosses it. All four binders are independent. `carry.rs` creates ten cargo roots from `desk_props.rs::ITEMS` using the existing carry rules. Preserve their meshes and the attached lamp spot through movement. Keep the printed shift sheet and monitor fixed.

## Fixtures, materials and extension points

- The west pane still frames Reception. Look northwest from (4.00, 1.65, 5.90) through it and the OP return at X 1.58…2.50, Z 3.08, Y 0.84…2.15 to see the operating table. Both panes block the walker and objects. Keep the sliding pockets clear.
- Mount sealed thread on the supply rack, shredder beside the ledger, cooler by the OP cart, auxiliary lamp clear of the main light. Mount the fifth upgrade on the staff storage back wall. Drive all five from the upgrade registry. Keep walkin_anchor and stock_shelf_anchor reserved. Keep camera state local, separate from settlement and future shared play.
- The exterior has finished walls and roof, transparent windows, a level apron, sage and moss ground, perimeter fence and distant low-poly silhouettes. Reception south glass spans X −8.80…−5 and −0.80…1.95, west glass spans Z 6.46…8.48 and Office east glass spans Z 6.48…8.54. Exterior panes run from Y 1.20 to 2.28. Collide the entire glazed wall.
- Use matte charcoal #0E1314 UI, restrained lettering and chunky wall returns, trims, floor bands, conduits, brackets and grounded clutter. Preserve native HUD over the nearest-sampled world, one shadow key and bounded non-shadow fills. No neon, floating arrows, added AA or bloom.
- On every layout pass verify open and closed doors, lens clearance, model sockets, physical purchases, sightlines, input focus, F9, day rollover and clinical regression tests. Record which checks used a real GPU or manual controls.

## Readable route and condition

Use permanent lettered header plaques at X −5.80 and 0 on Z 3.08 (Diagnose and OP), X 2.73 on Z 7.65 (Office) and X −2.60 on Z 9.24 (street). Keep the 1.92 m clear openings. Preserve the Office observation pane and exterior views through the undamaged windows.

Use `clinic_wear.rs` for repair sites. Each `DecayElement` bakes its local geometry once, keeps a stable ID and repair trade, and shares the existing matte material. Preserve the observation sightline, door pockets, delivery slab and Exam camera. Keep the dented pail inside the existing Reception bin footprint.

Weather the west pane near Z 7.47 and south pane near X 0.575. Use separate crack, tape and timber layers at least 0.020 m apart. The entrance demand follows its moving leaf and clears the jamb. Keep HEALTH REVIEW on the south glass and Office board. Tie Reception bills, OVERDUE and the extra FINAL NOTICE layer to the ledger. These visual batches have no collision or interaction surface. The separate Office patient files remain physical cargo.
