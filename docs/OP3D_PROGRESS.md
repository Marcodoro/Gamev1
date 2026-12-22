# Minor Complications · Stage 4B · Minor_Complicationsv0.9.7.1 (Update it in the future updates and leave this message for the next AI)

## Start and controls

- OFFICE ROOM → EXAM ROOM, or OP ROOM → EXAM ROOM. The Exam OP door opens the clipboard.
- Opening a room from the title starts PREVIEW. CONTINUE CLINIC resumes an eligible assigned checkpoint.
- Direct OP is practice. A signed referral pays once. NEXT PATIENT after discharge returns to Exam.
- Click a station to inspect. RMB, Esc or OVERVIEW backs out. BACK or Overview Esc returns to the menu.
- Exam Tray and OP Prep Table have four proper tools on top. Click the left handle to open or close the cheap drawer.
- Hover for the name, price and risk. Hold left to lift, Q/E to turn and T to transfer while holding. LOW CASH blocks pickup.
- The drawer closes on pickup. Dropping over the drawer returns the tool to a supported position on the right.
- tools.rs uses DRAWER_OFFSET (-0.190, -0.112, 0.036) m from PREP.top, DRAWER_TRAVEL 0.368 m left and DRAWER_SPEED 3.8/s.
- HANDLE and HANDLE_HALF define the handle hit box. physics.rs owns PREP, TRAY and slot(). Cue 1017 is the slide.
- Drag the stool in Overview. R resets it. Debug N rerolls, 1–4 jump to OP stations, F7 switches to classic.
- The Office PC and Storage door reuse the classic panels. PREVIEW and interrupted visits use isolated copies.

## Image and camera

- SETTINGS → RES switches between 480×270 and 640×360. DEFAULT_360P in src/options.rs defaults to 360P.
- SK1 in st-klemm.cfg accepts an optional final height. Old files use the default. Career save format is unchanged.
- mod.rs replaces the nearest target only on a resolution change. Window resize only updates its centered 16:9 rectangle.
- UI layout, menu, tool hover and cursor rays share that rectangle. Non-16:9 windows have margins to keep pixels square.
- FPS defaults ON in both builds. Mode.hide_fps, the SETTINGS row and ui::fps are unconditional. Half-second real-time samples.
- Keep the 3D camera registered. Core3d / ReuseFrame, shader warmup, room lights and edge-triggered highlights stay in place.
- Patient wheel zoom and Z use FULL 0, CLOSE 1, WHEEL_STEP 0.16 and ZOOM_RESPONSE 13 in camera.rs.
- CLOSE_DISTANCE 0.54, CLOSE_FOV 31°, FULL_FOV 54.5°, PATIENT_NEAR 0.035 and PAN_LIMIT 0.042.
- OP anchors to the active socket. Exam picks the nearest ring on zoom. Mod.rs damps tip drag, tools.rs defines contact points.
- The upper table guards retract in OP Patient view. Keep the OP camera below the 2.48 m ceiling.

## Patients and displays

- Both arms spawned with positive scale. The table-height placement overlapped the torso by 12 mm and the low camera hid the far arm.
- patient.rs now separates each arm by 8 mm and raises the supports, sockets and colliders together. Both rooms use higher views.
- PatientSockets stores both arm pivots and face bounds, torso, legs, skin and three sites. Only leaf meshes scale.
- Ten weighted builds, eight distinct quirk names, ten skin tones, nine hair colors, five styles, eight gowns, glasses and studs.
- cases.rs rejects consecutive matches on name, quirk or hidden diagnosis plus site, including debug N. Practice varies the task.
- Hold diagnostic tools on an Exam ring. Temp → cool, sound → scan, pressure → seal, reflex → align. Compare left arm, shoulder and chest.
- Seed, age, severity, build, finding and tier vary jitter, drift, spikes and time to lock. Diagnostic scores use a normal band of 32–48.
- Heart rate 52–124 BPM, pressure 92/58–182/108 mmHg, oxygen 89–99%, temperature 35.9–39.8 °C.
- displays.rs uses nearest unlit buffers at 10 Hz. EXAM_SIZE 224×168 feeds monitor and scope. CART_SIZE 140×100 per face.
- Distant screens show traces and status blocks. FILM_SIZE 160×120 uses blue-slate film and brackets on the logged site.
- CLEAR / ALIGNED require completion. Placebo leaves the finding on film.

## Operating field

- fx.rs fits blue panels to the OP torso and legs. The chest flap closes on arm cases. A folded rim travels with the active socket.
- The field measures 240×120 mm. Seeded offsets up to 8 mm and yaw up to 0.064 rad also drive targeting. MARK_LIFT is 4 mm.
- Align the bracket with its outline, seal from left to right, follow the scan ring or hold the coolant still.
- SETTINGS → GORE FX defaults to MILD. Seal steps show the layered groove, spray, fabric soak and progressive closure strips.
- OFF uses the dry pad and guides. Other procedures retain their clean fittings. Settings apply to this session.
- SurfaceStainCanvas reuses 160×80 base, wound and fluid buffers with one texture. Dirty uploads run at 10 Hz, resets immediately.
- Stage 5 uses local pixels centered at (80,40). Call paint_incision, paint_blood_splatter, paint_drape_stain or paint_puncture_wound.
- wipe_stain_area removes fluid only. clear_patient_stains clears wound and fluid. The 12 pooled SurfaceMark slots remain available.

## Chart and settlement

- chart.rs builds 1,024 possible names (32×32). Three questions cover symptoms, severity and willingness to pay or accept tests.
- Six answers per profile give 72 symptom lines across 12 findings, 30 severity lines and 48 budget/trust lines. Select action and site.
- PROPER costs €24. CHEAP costs €6 with +9 suspicion. Reserved tools cost €0 to lift. Owned tools and packed stock are not charged twice.
- PLACEBO costs €1 and adds 16 suspicion. Acceptance is 15% plus 45 points for trust and floor((5 − severity) × 17 / 2) points.
- Refusal pays zero, adds 24 more suspicion and records a complaint. Wrong treatment loses half the base and adds 14 plus a complaint.
- EXTRA SCAN adds €22, plus €16 each for insurance and VIP, with +12 suspicion.
- REHAB REFERRAL uses Game::rehab and a seeded one-in-five complaint risk. OVER-60 JOINT at age 60+ adds €112 and +46.
- The clipboard shows maximum net and Career::risk after discounts. Exam and Office show cash, bills including the debt installment, and suspicion.
- SEND TO OP records the chart, decisions, diagnosis and exam tools. CaseRecord.receipt prevents repeated payments.
- Game::base_fee and rank_pay feed Career::receive. Supplies use spend and stock.spent. External suspicion uses add_heat.
- Three referrals close bills and inspections via finish_day. NEXT PATIENT advances the shift. A bankrupt sandbox restarts with preview funds.
- Live settlements use Game::save. Tool purchases retain the checkpoint transaction. In-progress 3D charts and positions are session-only.

## Stage 5

- Full KlemmOS, patient mesh and limb redo, Exam leg response fix, Wartezimmer and replacement .glb assets.
- Preserve the embedded OPSaal scene, optional exam.glb shell, socket pivots, 120 Hz Rapier bench and rigid socket attachments.
- Tool snag and slip physics, accidental punctures and lawsuit triggers are deferred.
