# Patient design bible

Start with the [core loop](CORE_LOOP_VISION.md). The six profiles in `src/op3d/patients.rs` are the source of truth for writing, wardrobe and behavioural tuning. Assign one immutable profile to the chair and carry it into the chart. The procedure owns only the current attempt.

## Read the silhouette

Combine posture, one `HeadAccessory` and two matte fabric tones. Keep the underlying seeded proportions, skin, hair and working eyelids independent of temperament. A broad slump changes shoulder width. A stiff coat sits differently from a soft hood. The accent belongs on a cuff, fold, brim or frame. Use a single signature prop even on a body that used to roll its own glasses.

Use shared faceted meshes and cached materials. Fit hats to the crown, glasses to the head and a collar to the neck. Build posture before fitting the body, sleeves and treatment sockets. Keep the shoulder, forearm and torso openings clear through breathing, garment lift, zoom and OP. Check seated, Exam and OP poses at low resolution. No face decals, hovering props, extra lights or cosmetic post-processing.

## Look versus talk

The appearance supplies a first impression. Speech supplies evidence that can overturn it. A pressed collar asks for discretion and speed. A relaxed relative mentions a County Health inspection. Two patients wear thick glasses and disagree about an early finish. Never infer temperament from skin, age, body shape, insurance or garment colour. Give every profile a concrete, audible-in-prose clue before a decision.

## Three beats

1. **Intake** uses one or two short lines. Give an incident or a mundane detail and a clue about priorities. Keep the complaint compatible with the selected site. The chair and Exam quote the same person.
2. **Complication bark** distinguishes a vessel nick from a wandering cut. Nick takes priority. Show the line at the play edge, without delaying treatment or replaying it on every sample.
3. **Report reaction** is one short payoff. Recall a specific intake detail. A complication outranks an early closure, which outranks a routine clean result. A repaired nick still happened. Keep the line within 54 uppercase film characters.

Keep debug IDs and roles inside F9 and tests. The regular HUD shows descriptive cues, the actual stitch count and visible gaps. Only the day overview needs a numeric suspicion breakdown.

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

- **Stage 2B** reads the existing `CharacterBehaviorSpec` and `ProcedureSummary` through `resolve_procedure_outcome`. Material costs belong in the invoice. Rent and audit policy belong in the existing daily close, outside controls and rendering.
- **Stage 3** gives a future `WalkInArchetype` the same `CharacterAppearanceSpec` and `CharacterDialogueSpec`. A disguised `UndercoverOfficer` draws from the same wardrobe and speech format. Keep the hidden role out of presentation and give the player a fair conversational discrepancy. No visitor systems ship in this pass.
- **Stage 4** keys memory by a persistent `KnownVisitorId`, separate from the shared archetype and case seed. On admission, resolve prior marks and a line referring to the earlier outcome. Update that visitor only at signed settlement. Unfinished attempts and F9 never create memories.
