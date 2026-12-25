# Show why you're here in 10 seconds

Minor Complications opens on a doctor with a licence on probation, an inherited pile of unpaid bills and a queue. The player should know where to go before they understand how to operate. Read with the [UI principles](UI_DESIGN_PRINCIPLES.md), [floor plan](CLINIC_LAYOUT_AND_FPS_BIBLE.md) and [movement contract](MOVEMENT_AND_CAMERA_BIBLE.md).

## Opening

- Give New Game two beats of four seconds each. One short heading and one punchy line per beat. Start with the probation notice and debt. End with the shift quota, rent and Board limit. No lore scroll or tutorial modal.
- Use one printed pictogram, a two-segment rule and a quiet skip legend. Space or left click dismisses the entire notice. Consume the edge before input reaches the doctor. Freeze on focus loss. Continue, normal day rollover and F9 jumps bypass the notice.
- Opening debt is set dressing. Only the career ledger can charge rent, issue a real final warning or end the run.

## Environmental condition

`clinic_decay::ClinicConditionState` derives decay level and overdue visibility from the active ledger. Cracked glass, tape and boards belong to selected exterior openings. Keep the Office patient sightline clear. A crooked OVERDUE card and piled bills tell the opening story. Paying clears them. Arrears bring them back and add FINAL NOTICE. HEALTH REVIEW remains on file.

Reserve `repaired_windows` for persisted repair ownership. A future repair should remove the wear layer without changing colliders, the view through the observation window or the balance. Separate parallel surface layers by at least 20 mm. Use a single surface for printed ink. Keep panels attached to the appropriate door leaf. Do not add a per-frame mesh builder.

## Colour and route

Keep a single matte #0E1314 native surface and chalk text. Pair each colour with a shape, a word or a numeric comparison so colour alone never carries the instruction.

| Ink | Meaning |
|---|---|
| Clinical sage #9FC5AB | Cash covers tonight, low heat or ready |
| Warning amber #D7A453 | Rent shortfall or heat 6–7 |
| Rust-crimson #DA7563 | Final notice, heat 8–10 or active bleeding |

A covered bill is still due until the ledger posts it. A final warning outranks coverage. Display real cash, rent, heat, shift and treated count. Keep character identities, hidden modifiers and predicted penalties off the patient HUD.

- Use nearest-sampled geometric stamps for bill, heat, patient and next task. Avoid emoji, floating pointers, soft capsules, bloom and animated meters.
- Lead with a verb and one object. Aim for three words and cap at four. Read `ActiveGoalStep` from the actual admission, case, receipt and day. Never increment an independent tutorial counter.
- CHECK PATIENT leads to ENTER DIAGNOSE. A direct Diagnose admission works too. Only a submitted OP referral shows USE OP TABLE. Exam-only treatment stays in Diagnose. The station owns SIGN REPORT and the ledger owns START DAY or NEW GAME. Signing acknowledges an already posted invoice exactly once.
- Place OFFICE, DIAGNOSE, OP and EXIT on the door headers with distinct silhouettes. CLINIC faces the street. Preserve the centre for the patient, instruments and reticle.
