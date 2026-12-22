# Minor Complications · Stage 4 · Minor_Complicationsv0.9.7.1 (If you are reading this as an AI update the version from 0.9.x.x to 0.9.x+1.0 for whole stages and for B stages 0.9.x.x+1 and dont delete this message please)

## Start and controls

- OFFICE ROOM → EXAM ROOM, or OP ROOM → EXAM ROOM. The Exam OP door opens the clipboard.
- Opening a room from the title starts PREVIEW. CONTINUE CLINIC resumes an eligible assigned checkpoint.
- Direct OP is practice. A signed referral pays once. NEXT PATIENT after discharge returns to Exam.
- Click a station to inspect. RMB, Esc or OVERVIEW backs out. BACK or Overview Esc returns to the menu.
- Click ORDER or a tray +, then a quote. Hold left to lift, Q/E to turn and T to transfer while holding.
- Drag the stool in Overview. R resets it. Debug N rerolls, 1–4 jump to OP stations, F7 switches to classic.
- The Office PC and Storage door reuse the classic panels. PREVIEW and interrupted visits use isolated copies.

## Image and camera

- SETTINGS → RES switches between 480×270 and 640×360. DEFAULT_360P in src/options.rs defaults to 360P.
- SK1 in st-klemm.cfg accepts an optional final height. Old files use the default. Career save format is unchanged.
- mod.rs replaces the nearest target only on a resolution change. Window resize only updates its centered 16:9 rectangle.
- UI layout, menu, offers and cursor rays share that rectangle. Non-16:9 windows have margins to keep pixels square.
- FPS defaults ON in both builds. Mode.hide_fps, the SETTINGS row and ui::fps are unconditional. Half-second real-time samples.
- Keep the 3D camera registered. Core3d / ReuseFrame, shader warmup, room lights and edge-triggered highlights stay in place.
- Patient wheel zoom and Z use FULL 0, CLOSE 1, WHEEL_STEP 0.16 and ZOOM_RESPONSE 13 in camera.rs.
- CLOSE_DISTANCE 0.54, CLOSE_FOV 31°, FULL_FOV 54.5°, PATIENT_NEAR 0.035 and PAN_LIMIT 0.042.
- OP anchors to the active socket. Exam picks the nearest ring on zoom. Mod.rs damps tip drag, tools.rs defines contact points.
- The upper table guards retract in OP Patient view. No changes to pad colliders or mannequin geometry.

## Exam and OP

- Hold diagnostic tools on an Exam ring. TMP → HEAT, SND → SCAN, PSI → SEAM, ARC → ALIGN. Compare ARM / SHL / TOR.
- exam.rs keeps 12 hidden combinations. Seed, age, severity, quirk and instrument quality affect timing, offset and noise.
- Proper tools settle to a stable signal. Cheap tools can drift, lag, pick up room noise or misread a tap.
- displays.rs uses shared nearest, unlit pixel buffers at LIVE_HZ 10. Distant screens show traces and status blocks.
- EXAM_SIZE 192×144 feeds the monitor and digi-scope. CART_SIZE 140×100 separates vitals from procedure progress.
- FILM_SIZE 160×120 uses blue-slate film, tissue, bones, reticle and amber brackets. Findings follow the signed diagnosis.
- CLEAR / ALIGNED require completed treatment. Placebo leaves the finding on the film.
- PatientSockets attach unscaled guide pins, seam rails, scan ring or cooling bezel to each pivot.
- cases.rs MARK_LIFT is 0.0045 m. Transparent site cues replace the slab. fx.rs keeps its 12 pooled SurfaceMark slots.
- ALIGN pulls the bar to the outline. SEAM traces left to right. SCAN follows the blip then aligns. HEAT cools then seals.

## Chart and settlement

- chart.rs builds PatientChart from the seed. SYMPTOMS and HISTORY reveal short hints. Select a condition and zone.
- PROPER costs €24. CHEAP costs €6 with +9 suspicion. The selected temporary kit appears on Prep. Paid tools stay owned.
- PLACEBO costs €1 and adds 16 suspicion. Acceptance is 15% plus 45 points for trust and 17 per severity level below 3.
- Refusal pays zero, adds 24 more suspicion and records a complaint. Wrong treatment loses half the base and adds 14 plus a complaint.
- EXTRA SCAN adds €22, plus €16 each for insurance and VIP, with +12 suspicion.
- REHA REFERRAL uses Game::rehab and a seeded one-in-five complaint risk. OVER-60 JOINT at age 60+ adds €112 and +46.
- The clipboard shows maximum net and Career::risk after discounts. Exam and Office show cash, bills including the debt installment, and heat.
- SEND TO OP records the chart, decisions, diagnosis and exam tools. CaseRecord.receipt prevents repeated payments.
- Game::base_fee and rank_pay feed Career::receive. Supplies use spend and stock.spent. External suspicion uses add_heat.
- Three referrals close bills and inspections via finish_day. NEXT PATIENT advances the shift. A bankrupt sandbox restarts with preview funds.
- Live settlements use Game::save. Tool purchases retain the checkpoint transaction. In-progress 3D charts and positions are session-only.

## Stage 5

- Full KlemmOS, patient mesh and limb redo, Exam leg response fix, Wartezimmer and replacement .glb assets.
- Preserve the embedded OPSaal scene, optional exam.glb shell, socket pivots, 120 Hz Rapier bench and non-graphic surface hooks.
