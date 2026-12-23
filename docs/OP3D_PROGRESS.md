# Minor Complications · Stage 4C · Minor_Complicationsv0.9.7.2 (If you are reading this as an AI update the version from 0.9.x.x to 0.9.x+1.0 for whole stages and for B stages 0.9.x.x+1 and dont delete this message please)

## Controls and clinic

- The title room buttons enter PREVIEW. CONTINUE CLINIC uses the assigned Career checkpoint.
- Office leads to Exam. The Exam OP door opens the clipboard. Direct OP is practice.
- Click a station to inspect. RMB, Esc and OVERVIEW reset inspection. BACK returns to the menu.
- Lift tools from the sterile tray or click the left handle for cheaper substitutes. Hover for price and risk.
- Hold left, Q/E to turn, T to transfer. Drag the stool in Overview and reset with R. Debug N rerolls.
- SETTINGS persists 270P (480×270) or default 360P (640×360). Window resize only changes the centered 16:9 presentation and pick bounds.
- camera.rs keeps FULL 0, CLOSE 1, WHEEL_STEP 0.16, ZOOM_RESPONSE 13 and PATIENT_NEAR 0.035 m. Z snaps to either end.
- ui::fps samples real frames every 0.5 s in debug and release. FPS defaults to ON.

## Stage 4C measurements

Stationary debug PREVIEW at 1280×720, 360P, seed 81, same route on this machine.
Each sample counted real application frames for 3 s after a 1.3 s settling interval. Incremental 3D redraws are separate.
The comparison uses the pre-edit Stage 4B checkout. No matched older 78–120 FPS build was available.

| View | Before FPS / ms | After FPS / ms |
| --- | ---: | ---: |
| Office Overview | 82.61 / 12.11 | 102.85 / 9.72 |
| Exam Overview | 65.79 / 15.20 | 73.93 / 13.53 |
| Exam Patient | 71.16 / 14.05 | 85.99 / 11.63 |
| OP Overview | 27.93 / 35.81 | 56.16 / 17.81 |
| OP Patient | 36.64 / 27.29 | 65.90 / 15.18 |
| OP tight Z | 36.60 / 27.33 | 70.92 / 14.10 |

- Auxiliary spot shadows used independent Core3d schedules even with a cached camera. ReuseFrame now skips those draws too.
- Pending shader compilation forced 225 consecutive redraws in the diagnostic run. After startup, pipeline completions invalidate the cache.
- OP Overview went from 84 draws in 84 frames to 37 in 169. Camera, tools, animation and instrument changes invalidate on demand.
- Shared geometry, material handles and scratch pixels stay allocated. Hidden instruments skip rasterization. Only changed pixels reach Assets<Image>.
- LIVE_HZ 10 samples traces and progress history. The 224×168 Exam screen and scope, 140×100 cart and 160×120 film use nearest sampling.

## Lighting and model swaps

- lighting.rs PROFILES holds one RoomLightingProfile per Room3d. sync_room_lighting moves the shared rig only on room switches.
- Set the OP block's local_pos and look_at in room-root metres. table_focus_offset moves both together. Fill positions stay room-local.
- Tune ambient_color, ambient_brightness, clear_color, cone, intensity, bias and range there. SHADOW_SIZE is 512.
- One shadowed spot and up to two unshadowed fills serve the visible room. Thin details skip casting. Contact footprints move with the props.
- Replace the embedded OPSaal.glb without authoring lamp dependencies. For different geometry, check scene.rs assembly names, OP_TABLE_* and camera anchors separately.
- Cabinets use tools.rs CABINET_OFFSET, CABINET_HALF, DRAWER_OFFSET, DRAWER_SIZE and RAIL_SPAN (0.412 m).
- travel() clamps DRAWER_OPEN_DISTANCE (0.292 m) for MIN_ENGAGEMENT (0.020 m). DRAWER_SPEED is 3.8 per second.

## Patient and instruments

- Both arms have positive, independent pivots. A raised rear support keeps the far arm visible over the gown.
- patient.rs BREATHS_MIN/MAX set 12–16 per minute. CHEST_RISE is 7 mm. BLINK_MIN/MAX set 3–6 s and BLINK_LENGTH is 0.14 s.
- Only visual children animate. Patient sockets, fixed Rapier supports and the zoom anchor remain stable.
- fx.rs fits the collar, sleeve covers, folded sides and toe panel to PatientSockets. Head and hands stay exposed.
- The lower drape follows leg width. Tune DRAPE_OVERHANG, HEM_CLEARANCE, FOOT_ALLOWANCE, COLLAR_INSET, FOLD_LIP, WINDOW_HALF and WINDOW_PADDING.
- SurfaceStainCanvas (160×80) keeps MILD and dry OFF. Existing incision, splatter, drape stain, puncture, wipe and reset hooks remain available.
- Case::film uses the last recorded instrument zone. A signed guess without a reading shows NO SCAN. A healthy site shows NORMAL.
- Only affected films get amber markers. Correct completed treatment clears the finding. Placebos and wrong diagnoses cannot clear it.
- Exam scores show actual checks or PENDING. The reference is explicitly heart rate in BPM. Pressure stays inline with mmHg.
- The procedure graph, percentage and meter share the sampled value. Heat and offset decrease. Closure and lock increase. Task labels follow the protocol.

## Chart and settlement

- chart.rs builds PatientChart from the seed. SYMPTOMS, SEVERITY and ATTITUDE reveal short hints. Select a condition and zone.
- PROPER costs €24. CHEAP costs €6 with +9 suspicion. The signed kit is reserved at its physical sources. Paid tools stay owned.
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

- Keep checkpoint settlement, interview copy, the 120 Hz bench and existing socket APIs intact.
- Remaining work includes the patient mesh and Exam leg trigger, tool snags and slips, accidental injury and lawsuit logic.
- Replace room models, expand KlemmOS and add the waiting room separately.
