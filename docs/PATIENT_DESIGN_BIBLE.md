# Patient design bible

Start with the [core loop](CORE_LOOP_VISION.md). The six profiles in `src/op3d/patients.rs` are the source of truth for writing, wardrobe and behavioural tuning. Assign one immutable profile to the chair and carry it into the chart. The procedure owns only the current attempt.

## Read the silhouette

Combine posture, one `HeadAccessory` and two matte fabric tones. Keep the underlying seeded proportions, skin, hair and working eyelids independent of temperament. A broad slump changes shoulder width. A stiff coat sits differently from a soft hood. The accent belongs on a cuff, fold, brim or frame. Use a single signature prop even on a body that used to roll its own glasses.

Use shared faceted meshes and cached materials. Fit hats to the crown, glasses to the head and a collar to the neck. Build posture before fitting the body, sleeves and treatment sockets. Keep the shoulder, forearm and torso openings clear through breathing, garment lift, zoom and OP. Check seated, Exam and OP poses at low resolution. No face decals, hovering props, extra lights or cosmetic post-processing.

## Comedic Exaggeration & Idle Expression Rules

- Give each patient one readable outline from the waiting room. Push a crooked brim, slab frames, a collar, a folded beanie or an uneven wrap. Build it on the existing head or neck pivot with the shared matte materials. Check the seated, Exam and OP poses with the eyes open and shut.
- Give every profile an `IdleSpec`. Use the head's rest rotation, seeded phase and a small periodic nod or tilt. A fixer can stay perfectly still, a driver can twitch and a sleepy visitor can drift. Scale motion down on the table. Leave treatment sockets, contacts and camera anchors fixed.
- Reception uses the profile's waiting gesture and three short waiting lines. Stagger shoulder breathing, glances, shoe taps and weight shifts by seat. Build impatience over elapsed wait. Keep blinking independent. Sample seated motion at 24 Hz and keep one speaker at a time. The 3.5 s chalk line appears only during focused Reception roam, never during a station, overlay or transition.
- In Diagnosis, use the seeded skin material on the breathing torso beneath the fitted fold. The folded upper panel stays in place. Keep the abdominal site, sleeves and landmarks readable at peak breath. OP keeps its gown.
- Start with one absurd, site-independent injury excuse. Let the next line reveal a priority. The emergency line should sound like the same person under pressure. Use the invoice to pay off a detail from intake. The driver who blames a running fare meter objects to the scenic route.
- Fit two lines of up to 40 characters for intake, 46 for a bark and 54 uppercase film characters for the last word. Keep the clue readable in silence.

## Look versus talk

The appearance supplies a first impression. Speech supplies evidence that can overturn it. A pressed collar asks for discretion and speed. A relaxed relative mentions a County Health inspection. Two patients wear thick glasses and disagree about an early finish. Never infer temperament from skin, age, body shape, insurance or garment colour. Give every profile a concrete, audible-in-prose clue before a decision.

## Three beats

1. **Intake** uses one or two short lines. Give an incident or a mundane detail and a clue about priorities. Keep the complaint compatible with the selected site. The chair and Exam quote the same person.
2. **Complication bark** distinguishes a vessel nick from a wandering cut. Nick takes priority. Show the line at the play edge, without delaying treatment or replaying it on every sample.
3. **Report reaction** is one short payoff. Recall a specific intake detail. A complication outranks an early closure, which outranks a routine clean result. A repaired nick still happened. Keep the line within 54 uppercase film characters.

Keep debug IDs and roles inside F9 and tests. The regular HUD shows descriptive cues, the actual stitch count and visible gaps. The clinic's total heat is public. Keep personal scoring, multipliers and role labels out of the regular HUD.

## Behaviour and accounting

| F9 profile | shortcut_suspicion | clean_suspicion_delta | complication_suspicion_bonus | payout_multiplier |
|---|---:|---:|---:|---:|
| dockhand | 0 | 0 | 0 | 1.00 |
| fixer_suit | 0 | 0 | 1 | 1.25 |
| connected_local | 2 | -1 | 1 | 1.00 |
| litigious_vip | 2 | -1 | 1 | 1.35 |
| cheapskate_cab | 0 | 0 | 0 | 0.85 |
| med_student | 1 | 0 | 1 | 0.95 |

Scale the base procedure fee once, rounding to whole currency before extras, supply costs or deductions. A partial Seal uses the patient's shortcut value in place of the ordinary case default. Keep any explicit case surcharge. A physical complication or messy cut adds the character bonus once per visit, including when repaired. An early closure and a complication can both count. Only spotless full closure qualifies for cooling. Suspicion cannot fall below zero. Practice, previews, repeated renders and repeated signatures must never post twice.

## Extension contracts

- **Stage 2B** reads the existing `CharacterBehaviorSpec` and `ProcedureSummary` through `resolve_procedure_outcome`. The invoice charges completed Seal and repair pairs once. The shredder absorbs at most one point of combined shortcut or incident risk. It cannot cool a clean bill further. Rent, inspections and shutdown live in `src/economy.rs`.
- **Stage 3** gives a future `WalkInArchetype` the same `CharacterAppearanceSpec` and `CharacterDialogueSpec`. A disguised `UndercoverOfficer` draws from the same wardrobe and speech format. Keep the hidden role out of presentation and give the player a fair conversational discrepancy. No visitor systems ship in this pass.
- **Stage 4** keys memory by a persistent `KnownVisitorId`, separate from the shared archetype and case seed. On admission, resolve prior marks and a line referring to the earlier outcome. Update that visitor only at signed settlement. Unfinished attempts and F9 never create memories.
