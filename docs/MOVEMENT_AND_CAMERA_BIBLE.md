# Movement and camera bible · Minor Complications

Read with the [floor plan](CLINIC_LAYOUT_AND_FPS_BIBLE.md), [Office handoff](BLENDER_ASSET_HANDOFF.md), [art bible](LOW_POLY_ART_BIBLE.md) and [verification record](FPS_CLINIC_PROGRESS.md). The joke should be visible in the coat, stride and shoes. The player still needs to aim comfortably at a chart across a desk.

## Finish geometry and depth

- Give every visible surface one owner. A wall cut owns its reveal. Place separate casing on the two wall faces. Join strips edge to edge or separate parallel overlays in depth by at least 0.015 m, normally 0.015–0.030 m. Check returns, jamb feet and sill ends too.
- Use one transparent, two-sided quad on the centre plane of each opening in `clinic_world::WINDOWS`. Keep the collision and interaction wall continuous. The Office GLB must omit panes. A thin transparent box adds edge faces at exactly the reveals.
- Partition door skins into neighbouring colour regions. Keep tiles, thresholds and paths flush at Y 0 with disjoint footprints. Recess the continuous bed 0.020 m below the walking surface. Preserve the native UI and nearest-sampled world without post-process filtering.
- Keep the perspective near distance at least 0.050 m. Use 0.060 m for walking and 0.050 m for treatment. Inspect oblique views from both inside and outside.

## Continuous illumination

Mount the lights on the permanent room roots in `lighting::spawn`. The OP spot owns the only shadow map. Diagnose and Reception spots and all point fills are unshadowed. The physical Office uses the east Reception fill and a fixed warm 0.80 m unshadowed reading cone. The separate legacy desk set remains hidden during a hospital visit. Use one constant sky and ambient level. The lamp purchase may redirect its OP bounce once. Walking, station entry and camera pitch must never reassign or switch emitters. Recheck both sides of each doorway with a door held open.

## Walking contract

`clinic_fps::walk` samples the focused local controls in Update. `movement::TUNE` is the authoritative MovementTuning. Measure time in seconds and distance in metres. Clamp simulation to 0.10 s per update and integrate in slices up to 1/60 s. Drive velocity with `1 − exp(−rate × dt)` and integrate its displacement analytically too. Consume a press edge once across all slices. Apply mouse displacement without multiplying by frame time.

| Control or response | Tuning |
|---|---|
| WASD, either Shift, either Ctrl or C held | Walk 4.25 m/s, sprint 6.00, crouch 2.10. Crouch wins over sprint |
| Ground response | Acceleration rate 18/s, braking 26/s. Normalize diagonals |
| KCC | Radius 0.35, standing height 1.80, crouched 1.20, offset 0.012, autostep disabled, snap 0.08 |
| Stance | Standing eye 1.65, crouched eye 1.05. Ease at 17/s |
| Space | Hop height 0.24 at gravity 9.81 m/s². Coyote and press buffer each 0.10 s |
| Look | 0.0024 radians per mouse unit, pitch ±78°, vertical FOV 70° rising to 74° |
| Camera | Maximum bank 1.4°, lens rate 12/s. Critically damped landing spring 20/s, reference dip 0.033 m |
| Gait | 3.45 radians per metre, 34% more while crouched. At walking pace use 14 mm sideways and 11 mm vertical motion at twice the lateral frequency |

Submit one combined X/Y/Z request on every substep, including idle. Hold the flat slab with 0.20 m/s downward intent. A tangent-only request near zero can enter Rapier’s idle half-space overlap recovery. Keep grounded contacts on the common plane and release that guard on takeoff. Reject motion beyond the requested upward arc if Rapier returns an ejection on a microscopic first tick, substep remainder or jump apex. Mats, strips and thresholds are visual finishes. Do not model them as steps.

Maintain foot Y as centre Y minus half height minus the KCC gap. Switch between cached capsule shapes by moving the centre through half the height difference. Sweep the entire low capsule upward for the added height plus margin before standing. Retry while blocked. Ease the eye separately. Release ground snap during flight and consume grace on takeoff. Drive gait from Rapier's actual planar travel so pushing a wall stills the shoes and camera.

## One view, local feedback

On a treatment handoff the walking body remains parked while the shared camera eases to a station for 0.32 s. The solver never reads the interpolated lens. Use the resulting eye and forward direction for the E ray. Keep station picking disabled during handoff. Clear bob, bank, sprint boost, spring and queued hop on leaving roam. StationLocked owns the treatment FOV and picking. UiOverlay, F9 and focus loss release the mouse. Skip the first nonzero motion sample on recapture.

## Doctor and future physics

- `doctor_body.rs` builds one headless DoctorBodyRig beneath the yaw-only player root. Keep the coat 0.14 m behind the eye, the scrub legs articulated and the arms moving opposite the stride. Use matte flat facets, no colliders and NotShadowCaster on each part. Only show in active FirstPersonRoam outside lens transitions.
- **SCALABILITY · Future Physics Carry & Co-Op**. PlayerMovementState contains stance, measured velocity, gait phase and grounding. A later remote avatar can use this state plus its authoritative pose without inheriting mouse, camera effects or UI. CarrySocket is an empty child of the right glove. A swept kinematic pose drives the object and both glove contacts in the same frame. Use the same profile pipeline for the hand cradle. Include working pitch, recoil and floor-aim clearance before the sweep. Release on UI, station, focus or control loss. Never parent a simulated rigid body directly into the hand hierarchy.
- `doctor_body::orient` runs after walking and before cargo simulation. At rest the view can turn 45° with planted feet and 28% shoulder follow. Beyond that limit, rotate up to 260°/s along the short arc and alternate shoes until within 4°. Above 0.15 m/s, align with travel-facing yaw and derive strides from measured ground travel. Keep these changes out of the lens and solve palm contacts last.
- **Interaction layers**. Building membership 1 accepts walker 2. Walker membership 2 accepts building 1. Use reciprocal CollisionGroups in the isolated walking world. A separate fixed-step prop world reuses group 1 building geometry with a reciprocal group 3 filter. Group 3 boxes see each other and the building. See the [carry guide](BLACK_MARKET_AND_CARRY_BIBLE.md). Keep carried shapes out of their carrier's queries. A group 4 lower-body sensor in CargoWorld samples the planted yaw and foot position. Nudge only free group 3 cargo horizontally, bounded to 36 m/s² toward at most 2.6 m/s. Held and parked props reject group 4. Never feed these contacts into the walking sweep. OP instrument worlds and analytic station picking remain independent.
- Validate a low ceiling near one shoulder, 60 and 120 Hz, a held wall, a buffered landing, look-down during sprint and crouch, doorway crossings, focus recovery, F9 and a stationary surgical lens. See [backlog](FUTURE_IDEAS.md) for deferred interactions.

## Office chair

With empty hands, E on the chair enters SeatedAtDesk for the local view. The camera stays captured in focus. Pause the rig on focus loss or F9 and discard stale motion on recapture. A visit change clears the rig. The walker parks in the knee bay at (4.27, 0, 4.62) and never drives the chair. Stand at (4.27, 0, 5.85) even after a crouched approach.

The free caster base uses group 3 with a planar 9 cm travel limit and the existing one-way body sensor. Sitting takes 0.22 s, moves the chair 0.18 m north and makes it kinematic. The upper seat shares the ±65° damped yaw with the lens. Aim with mouse or A/D. Q/E selects the right-hand CRT, blotter and left-hand printer over 0.16 s. At the CRT, 1–3 select financial, probation or manifest pages. Elsewhere they select physical views. Space, S or Esc reverses even a partial sit. Keep this lens independent of treatment picking, carry controls and the standing accounts overlay.
