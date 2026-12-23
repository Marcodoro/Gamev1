# Minor Complications · Stage 5A · Minor_Complicationsv0.9.8.0 (If you are reading this as an AI update the version from 0.9.x.x to 0.9.x+1.0 for whole stages and for B stages 0.9.x.x+1 and dont delete this message please)

## Playing and extending Stage 5A

- Office → Exam → clipboard. Interview and sign TREAT IN EXAM or SEND TO OP. The two paths share one seeded admission.
- Direct OP opens practice with a borrowed kit. Clinic cases post to the assigned Career. PREVIEW has a separate ledger.
- Hold a tool row on the patient strip and drag onto the site. Alternatively lift from the tray or open the left drawer, hold and press T.
- Q/E turn. T carries back. RETURN on the strip docks one outstanding tool. Esc/RMB returns to Overview. Debug N rerolls.
- SCROLL and Z keep the socket anchor. At close zoom the field is framed left of the strip. R resets the stool.
- Settings retain 270P (480×270) and 360P (640×360), square pixels, sound, loss effects and FPS. FPS / ms is on by default in both profiles.
- Patients blink only in Exam. Both rooms use the existing independent positive arm pivots and visual-only chest rise.
- The display toggle switches COMPACT / EXPANDED. The 224×20 trace has its own phase clock and cached UI texture.
- Exam readings are local signals on a 0–100 scale. Normal 32–48 applies only to the highlighted signal. Vital signs have separate units.
- Ultrasound locates an object and increases grip tolerance. Measurements and X-rays use the actual examined zone. A wrong site shows NORMAL.

## Data and procedures

- cases.rs REGISTRY holds playable CaseDef rows. POOL draws Common 55, Uncommon 30, Rare 15, then weight within the tier.
- Age is generated before the case. Empty tiers drop out. A future scheduled hip case can use scheduled: true and min_age: Some(60).
- Add the diagnostic identity, clue and interview mapping, choose target_room, zone_pool, severity_range, payment, budget, risk and plan_template.
- No unfinished procedures enter the draw. Before repeat rejection the Exam share is 26.6%. Next patient and N reject identical case, zone and size.
- Selecting OP for Exam reserves €28, 20 s and +18 suspicion. An Exam attempt on an OP case costs 12 s and 2 reputation. Both stay on the correct route.
- tools.rs CATALOG pairs physical OP instruments. SUPPLIES and exam.rs TOOLS cover Exam. Edit PROPER, WORN and RELIABILITY for handling.
- ToolReliability rolls catch_chance from seed, step and pass. slip_drift, speed_mult and stress_mult tune recoil, speed and noise.
- procedure.rs contains RETRIEVAL, HEAT_CARE and SHOULDER templates. Reuse OperationStep actions across Prep, Core, Close and Recovery.
- Heat care uses compress or saline, swab, pad. Shoulder uses a matching X-ray, controlled wrap pass and sling.
- Retrieval rolls pin, shard, ring or bolt, three sizes, site, offset, angle, seating, time and stability. High severity can add a second fragment.
- Check the X-ray and kit, sweep left to right, grip and pull slowly in the indicated direction, align strips and hold the dressing.
- Only OP prep allows skipping. Skips, wrong tools, poor control and overtime affect quality, payout, reputation and suspicion.
- loss.rs uses 18 pooled flecks and simplified contact surfaces. The fictional loss meter drives pulse, tolerance and alarms.
- USE TOWEL temporarily improves control. Saturated towels need replacement. LOSS FX OFF hides the schematic effects.
- Recovery requires every tool back and a stable pulse before COUNT AND REPORT. An early count records a mistake.
- CaseRecord.receipt prevents double settlement. Purchases post at pickup. The report subtracts those costs without charging twice.
- Keep unlimited cash enabled in debug and release until the user requests otherwise. The balance refills to €99,999 each frame while saves retain the underlying balance.
- In-progress geometry and procedure state remain session-only. The 120 Hz Rapier bench and lighting.rs PROFILES remain independent of UI.

## Verification

- Locked cargo check passed after corrections. All 38 op3d:: tests passed. The single locked release build passed and launched.
- Scripted debug captures at 1280×720 used the gameplay bench. These HUD samples include capture overhead and have no baseline.
- Exam monitor COMPACT 360P ran at 71 FPS / 14.1 ms and EXPANDED 270P at 73 FPS / 13.6 ms. Heat care showed 62 FPS / 16.0 ms.
- The tray showed 61 FPS / 16.4 ms. Seed 45 had a large arm ring at 59 FPS / 16.8 ms. Seed 55 had a medium shoulder bolt at 60 FPS / 16.7 ms.
- Disinfect and grip showed 49 FPS / 20.4 ms. A fast pull raised pulse from 64 to 74 BPM and the sample fell to 35 FPS / 28.2 ms.
- Closure showed 53 FPS / 19.0 ms. Count blocked one outstanding tool. After return, the report showed 97% accuracy and 52 FPS / 19.3 ms.
- Release registers the same FPS / ms HUD by default. Desktop capture was unavailable for a release reading. Profile sustained play before judging regressions.

## Stage 5B / 5C

- Add further fully playable procedures and the scheduled 60+ joint replacement after balance review.
- Import colleague dialogue, SFX and balance changes. Review the Exam leg trigger and mannequin silhouette separately.
- Swap room .glb models against the existing table anchors, drawer runners, sockets and lighting profiles.
