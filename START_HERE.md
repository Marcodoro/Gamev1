# Minor Complications | Start here

**Handoff for a new developer or AI session · 25 December 2026 · Stage 3B, Step 1 · Office props, clinic OS and street visits · v0.9.12.8**

You run a rundown urgent-care clinic on probation. You can afford a better blade or save the money for rent. You can finish every stitch or leave gaps and hope you read the patient correctly. Either way, **you have to do the work with your hands**. A patient who seemed easygoing might have family in County Health. An invoice might read “2/5 pairs — optimistic.”

The goal is a distinctive, small-team PC game with Steam potential. The best thirty seconds should be understandable from watching the mouse, the object, the patient and the consequence. The longer game is surviving another shift and making this shabby place your own. The tone is dry, slightly desperate workplace comedy. This is a stylized fictional game with synthetic, non-graphic procedures.

**Current build.** One walkable 3D clinic, fixed close-up Exam and OP stations, six patient personalities, three signed visits per day, financial consequences, five purchasable upgrades and a new physical storage room. You can carry a sealed package through the clinic, rack it whole, stock its ten items individually or scatter them with a hard open-box throw. Buying or consuming its contents through the 3D clinic is future work.

**Start a new chat** by pasting [the short prompt](#short-prompt). For a larger milestone use [the full pass template](#full-pass-template). If you only have a minute, read this opening, the next section and [the last pass](#last-completed-pass). Everything else is a reference.

## First minute in the repository

1. Confirm the checkout. The project is **Hospitalv1**, locally `C:\Users\marco\Hospitalv1`. Look for `Cargo.toml`, `src/op3d/mod.rs` and `docs/OP3D_PROGRESS.md`. A chat may open in a different Game directory. Earlier Getaway Key, SDL and C++ discussion belongs to another project.
2. Run `git status --short` and inspect the relevant diff, including untracked files. Work forward from the working tree. At handoff the Stage 3B files included untracked Rust modules and a guide. A fresh clone of the last commit alone could omit the feature. Preserve user work. Never use reset, checkout or cleanup to reconstruct an old milestone.
3. **Every new session** read [AGENTS.md](AGENTS.md), this overview and the applicable parts of [CODE_MAP.md](docs/CODE_MAP.md). Check the first heading and current Play section of [OP3D_PROGRESS.md](docs/OP3D_PROGRESS.md). For world or FPS tasks also check the newest section of [FPS_CLINIC_PROGRESS.md](docs/FPS_CLINIC_PROGRESS.md). Use the routing table below for required topic reading.
4. **Every follow-up prompt** identify what changed, reread changed instructions and relevant sections, and reuse unchanged context. A typo or a single setting needs a focused lookup. For a requested full audit, inventory all Markdown first. Avoid dumping assets, Cargo dependencies, target directories and years of historical notes into context.
5. Check the actual implementation, caller, state owner, reset path and closest test before editing. The user's latest scope governs the task. Repo instructions govern workflow. Source and reproducible behavior establish what currently works. Design documents describe intent. Report meaningful discrepancies instead of silently choosing a convenient version.
6. If the user only asks for research, design or a handoff, stay in that scope. For implementation, give a short grounded plan and carry it through to verification. Ask only when a consequential choice genuinely needs the owner.

## What playing should feel like

- **Notice something.** Read a person before making a decision. A suit suggests formality. The person in it quietly asks for no paperwork. The line changes the meaning of the outfit.
- **Make a physical commitment.** The player chooses a tool on a real tray, draws a plan, changes their mind, feels resistance and can make a recoverable mistake. Cheap tools should feel quick and tempting. Their risk comes from reach, reliability or consequences. Artificial input lag ruins the bargain.
- **Make the consequence legible.** A visible empty eyelet, an interrupting complaint, a dropped fragment or a signed bill should tell the same story. A fair mistake offers a way back. Never hide a hard progression gate behind a dead click.
- **Make the next shift different.** Patient combinations, anatomy, object placement, tool choices, bills and visible purchases create variety. Prefer a new interaction between existing systems over a detached minigame.
- **Keep the scale human.** Short walks, expressive silhouettes, ordinary objects and strong timing. Keep the game readable with sound off and comfortable on modest hardware. Save complexity for decisions the player can feel.

The useful reference points are observation and mounting pressure in *Papers, Please*, readable silhouettes and tactile jobs in *Schedule I*, and contradictory first impressions and callbacks in *Beholder* and *Death and Taxes*. The clinic's own hook is the link between manual skill, reading people and paying tomorrow's rent.

## A shift, from the player's side

1. **Open.** NEW GAME gives two short probation notices. Space or click skips. Continue loads the existing career. In Reception look at the cash/rent, heat, patients and NEXT stamps. Broken panes, paperwork and overdue notices establish the stakes.
2. **Choose a chart.** Look at a waiting patient for an intake clue. E admits them. The Diagnose station can call the next chart directly. Identity follows that appointment. Walking straight to OP without admission is practice, a common cause of apparent missing income.
3. **Diagnose.** Inspect the patient, clothing and site. Interview on the clipboard, use the probe or monitor as appropriate, scan the intended site, then choose the treatment site and kit. Hidden cases require matching evidence. SEND TO OP creates a referral. Walk through the OP door and engage the real table.
4. **Operate.** Follow the active case's step list. External, Internal and Surface presentations have different work. A surface closure can skip extraction entirely. For a hidden object, read the film, plan and mark the opening, take a blade and cut, recover from any complication, grip and extract the object, close and dress as instructed. Finish the required counts and report.
5. **Decide how clean is clean enough.** In a five-pair Seal, two pairs can be enough to continue. The remaining eyelets stay empty. A repair stitch has its own objective and cost. It never silently fills a normal closure pair.
6. **Sign once.** Read the patient's reaction and itemized invoice. Return beside the station for the next appointment. Three settled visits open the day sheet. Inspect rent, penalties and upgrades before starting the next day. Preview and practice must never post to the live career.
7. **Between appointments.** Use the standing Office monitor for the chart, finances and upgrades. Aim at the chair with free hands to sit. The seated OS displays finances, probation and the patient manifest. Look back through the observation window. Outside the street entrance find the DELIVERY pad. Bring a box through Reception and the Office to STAFF ONLY. A visitor occasionally waits left of the front entrance for 50 seconds. E with a cradled vial trades one for $30. A whole crate stays in your hands.

**Example choice.** A hurried dockhand might tolerate two stitches. With ordinary thread those three omitted pairs save $21 in materials before any deduction. A patient who mentioned audits may be worth the extra care, particularly near the inspection threshold. The same hand movement has a different value because of who is watching.

### Controls by context

| Where | Interaction |
|---|---|
| Walking | Mouse look, WASD, Shift brisk walk, Ctrl or C crouch, Space low hop. E interacts at the reticle. Doors stay open. Esc pauses or closes a panel. M from pause returns to title. |
| Carrying | F grabs or drops a box, or gathers one item. Hold F or tap G to drop the stack. RMB tosses. R opens or closes. LMB opens a shut box. Hold LMB to stock or pour. E racks or scoops when offered, otherwise it operates the environment. Opening an overlay, losing focus or entering a station releases the grip. |
| Seated Office | Mouse or A/D swivels. Q/E cycles views. 1–3 selects pages at the PC or focuses a physical view away from it. Space/S/Esc stands. |
| Exam and OP | Cursor visible, fixed station lens. Follow the clipboard or physical tray. Drag a tool or use T for transfer where available. Q/E rotate, wheel and Z zoom, Esc or OVERVIEW steps back in OP. |
| Access | X toggles the film. Draw at least 12 mm of ink. CLEAR MARK works before cutting. Ink is a reference. Lift after reaching the target. An imperfect opening can be extended. |
| Extraction | LMB moves forceps. Hold RMB within grasp range and pull against resistance. Release to drop. Actual clearance drives progress. RMB must never navigate back here. |
| Development | F9 opens case, character, cash, reset, blood tuning and delivery controls. Shift+F9 toggles native and 360p. F6 cycles eligible presentations in unsigned Exam or practice. Debug N rerolls where supported. Preserve the parked career. |

## People and consequences

Posture, one bold accessory, restrained colors and characteristic motion sell the silhouette. Use absurd but specific excuses. Give each character an intake clue, a short interruption for trouble and an outcome-specific report reaction. Preserve the sightline to the operating site. Keep hidden character IDs and values in design notes, tests and F9 only.

| Internal profile | What the player can notice | Shortcut | Spotless | Incident bonus | Base fee |
|---|---|---:|---:|---:|---:|
| dockhand | Slumped work cap, shift starting soon | 0 | 0 | 0 | ×1.00 |
| fixer_suit | Stiff collar, wants discretion and speed | 0 | 0 | +1 | ×1.25 |
| connected_local | Relaxed beanie, casually mentions inspections | +2 | −1 | +1 | ×1.00 |
| litigious_vip | Rigid pose, thick glasses, documented everything | +2 | −1 | +1 | ×1.35 |
| cheapskate_cab | Nervous lean and head wrap, counts every expense | 0 | 0 | 0 | ×0.85 |
| med_student | Exhausted slouch and glasses, notices equipment | +1 | 0 | +1 | ×0.95 |

These are character terms, not total invoice deltas. Scale the base once. Respect case-specific costs, the shortcut rule and the incident bonus once per visit. A repaired complication still happened. Only spotless full closure earns cooling. Never underflow heat or double-post on repeated signatures.

### Current financial tuning

| Rule | Current behavior |
|---|---|
| Opening wallet | $165 for a fresh survival clinic. Leave the existing legacy desk funding flag enabled. The 3D career has finite funds. |
| Blades | Rusty $0, wider and riskier. Precision $35, tighter. Taking one off the tray is free. Reserve the fee on its first qualifying cut, reconcile on settlement. A broke player can still use the free blade. |
| Thread | $7 per completed pair including emergency repairs. Bulk contract reduces this to $5. Check partial closure still yields a real saving after deductions. |
| Rent | $86 on day one, +$6 per day. First shortfall carries debt and a final notice. Payment clears the warning. A consecutive shortfall forecloses. |
| Board heat | Audit at day end from 6, $40 fine and 2 points cooling. HUD becomes critical at 8. Reaching 10 revokes the license immediately. Keep the older 100-point desk scale separate. |
| Upgrades | $60 bulk thread, $75 emergency kit (35% slower vessel loss), $95 lamp (25% less stray cut trauma), $145 shredder (one point incident relief), $80 six-bay storage rack. PC and day sheet share ownership. |

Balance lives in [economy.rs](src/economy.rs), [patients.rs](src/op3d/patients.rs), [tools.rs](src/op3d/tools.rs) and individual case data. Recheck numbers before tuning. Do not copy this table into a second runtime registry.

## Last completed pass

**Artist Office and swivel chair.** The active Office uses `BüroEXP.glb` fitted around the permanent portals, with a second glazed opening aligned to OP. Stand to use the existing accounts overlay. F lifts ten independent accessories including the reading lamp. The blue visitor chairs stay put. Sit with empty hands to swivel between three desk views. See [the verified setup](docs/FPS_CLINIC_PROGRESS.md). No ordering or networking was added.

**Stage 3B Step 1 delivered the physical foundation.** The first-person hospital, operating systems, patients, economy, intro and movement were already working. The two carry passes added synchronized grips, opening packages, individual items, shelf stocking, scooping and physics spills. Market purchases, treatment use of the new supplies and new visitors were explicitly deferred.

- **World.** The Office origin is (2.81, 0, 3.16) in metres, Y up. Its interior is 4.20 × 6.00 × 3.00 m. The windowless south wall now opens into a 4.20 × 3.20 × 3.00 m annex spanning X 2.81–7.01 and Z 9.32–12.52. The rear wall ends at Z 12.68. Keep the west entrance, west observation pane and east yard window intact.
- **Blender.** The second doorway is 1.92 × 2.30 m. Cut local X 1.14–3.06, Y 0–2.30 through Z 6.00–6.16. Use unscaled empty `Office_SecretDoor_Opening` at local (2.10, 0, 6.08), world (4.91, 0, 9.24). The fitted `BüroEXP.glb` importer splits the raw wall slabs at these openings. Rust owns doors, anchors and collision. Follow the [artist handoff](docs/BLENDER_ASSET_HANDOFF.md).
- **Props.** One SED-X and one COAG-V fictional package start outside with ten items each. The 17-parcel pool includes one plain non-fillable carton. Each of the 160 item identities can occupy a package, a bay, the cradle or a loose Rapier body. Physical contents are session-local.
- **Handling.** Pass A replaced the old velocity follower with swept kinematic grips. Both hands follow the solved pose. Loose cargo runs at 90 Hz. Pass B adds four hinged folds, 12° working tilt, safe wall tuck, rapid parabolic transfers and contact-triggered spills. Look for an open top to pluck one cap or a side to take the whole package.
- **Storage.** Buy `secret_shelves` or preview it from F9. Each of the six bays holds one box or ten loose items of one type. Tap F to gather up to ten matching items. Hold F for 350 ms or tap G to release the stack. Loose cargo moves aside for installation. If you're standing in the rack footprint, step forward. Hold LMB on a bay or matching open package to put them back. E pulls items into an open box. A full, occupied or mismatched destination explains the refusal. See the [handling guide](docs/BLACK_MARKET_AND_CARRY_BIBLE.md).
- **Clinic polish.** Planted turns and measured strides drive the doctor. A separate lower-body sensor pushes free cargo. Reception visitors fidget and speak while waiting. The exam shirt folds above the skin-matched site. Repairable wear lives in `clinic_wear.rs`.
- **Persistence.** Paid rack ownership saves. F9 preview never changes ownership. Day rollover preserves the session's pile. Relaunch restores the starter pool. New Game resets the session. Individual locations, doses and bay occupancy do not yet persist across launches.
- **Evidence.** The explorer found the available south wall, conflicting grille, drain, lawn and portal ordering. Independent review caught the dual-camera query, range edge, packaging overhang, fence escapes, obstructed door resets and misleading installation text. The second review signed off after fixes. See the [verification record](docs/FPS_CLINIC_PROGRESS.md) for what was actually tested.

## Reading map for every kind of prompt

Use the first-minute routine above, then add all rows that apply. Follow [AGENTS.md](AGENTS.md) if it expands these requirements. Read a document once per relevant context and reuse it while unchanged. The links below cover all 20 other project Markdown files present at handoff.

| Work | Open these documents | Why |
|---|---|---|
| Every new session | [AGENTS](AGENTS.md) · [Code map](docs/CODE_MAP.md) · [OP progress](docs/OP3D_PROGRESS.md) | Local workflow, protected flags, source ownership, active controls and version heading. The menu embeds that heading. Preserve its versioning instruction. |
| Setup and orientation | [README](README.md) | Build, packaging and high-level controls. Check newer progress notes for later features. |
| Any gameplay or patient change | [Core loop](docs/CORE_LOOP_VISION.md) · [Patient bible](docs/PATIENT_DESIGN_BIBLE.md) | Identity, the reason for trade-offs, posture, dialogue, economic consequences and future character memory. |
| Characters, tools, rooms or art | [Low-poly art bible](docs/LOW_POLY_ART_BIBLE.md) · [Style contract](docs/STYLE_CONTRACT.md) | Silhouette, shading, drape, palette, materials and camera. See version caveats below. |
| Interface, OP or Exam | [UI principles](docs/UI_DESIGN_PRINCIPLES.md) · [Archived tools](docs/ARCHIVED_TOOLS.md) · [OP progress](docs/OP3D_PROGRESS.md) | Prompts, hierarchy, physical affordances, active procedures and the list of parked tools to keep out of circulation. |
| Clinic, FPS, movement or cameras, part 1 | [Layout](docs/CLINIC_LAYOUT_AND_FPS_BIBLE.md) · [Movement](docs/MOVEMENT_AND_CAMERA_BIBLE.md) · [Blender handoff](docs/BLENDER_ASSET_HANDOFF.md) | One building, station transforms, cursor ownership, controller feel, geometry, cutouts, export and swap rules. |
| Clinic, FPS, movement or cameras, part 2 | [Onboarding](docs/ONBOARDING_AND_VISUAL_GOALS.md) · [Carry](docs/BLACK_MARKET_AND_CARRY_BIBLE.md) · [FPS progress](docs/FPS_CLINIC_PROGRESS.md) · [Future ideas](docs/FUTURE_IDEAS.md) | Also read these for the same work. Intro, decay, cues, props, slot rules, prior bug fixes, audit evidence and deferred features. |
| Earlier design research | [Game design V2](GAME_DESIGN_V2.md) · [Development progress](DEVELOPMENT_PROGRESS.md) | Earlier shift, PC, supplies and career reasoning. Useful for investigating old decisions or save paths. Confirm which systems the live mode actually calls. |
| Historical reference only | [Night Cart original design](archive/night-cart/original-design.md) | Superseded travelling workbench concept. Do not restore its loop or confuse it with the possible future evening phase. |

### When the notes disagree

- The older 2.5D shorthand and desk-era notes coexist with a walkable Bevy 3D clinic. Keep the workstation close-ups. The 3D Office PC and the older desktop are different code paths.
- The older style contract describes 270p and a small film. Current [options](src/options.rs) default to **360p**, with 270p and native options. Preserve saved choices. The world uses nearest sampling and the HUD stays native. The current cached radiograph is 160 × 120. Keep a single shadow key.
- Some backlog prose still says pickup is absent. Boxes and throwing shipped in Step 1. Broader clutter, carts, networking and persistent physical inventory are future work. Earlier roadmaps also describe characters and rent in future tense. Those systems are live.
- The progress documents contain multiple historical stages. Read the newest section first. One older heading, screenshot or proposed struct name is insufficient evidence to undo newer work. Check `git status`, the entry point, runtime branch and tests.
- A proposed feature, a TODO or a `// SCALABILITY:` note is a place to extend later. It does not authorize implementing the next stage now.

## Where the code lives

Start with [Cargo.toml](Cargo.toml) and the resolved [Cargo.lock](Cargo.lock) for version-sensitive changes. At handoff this is a single Rust binary with Bevy 0.20.1, bevy_rapier3d 0.37.0 and Rapier 0.36.1. Preserve the existing dependencies and scheduling.

**Application.** [src/main.rs](src/main.rs) bootstraps the application. [src/op3d/mod.rs](src/op3d/mod.rs) is the central integration point for the active clinic. Read its plugin schedules, `Mode`, `Rig`, `Workspace`, `switch`, `interact` and `cache_view` before changing system ownership. `src/options.rs` stores presentation settings. In the following table paths are relative to [src/op3d](src/op3d/).

| If the request mentions… | Begin here | Follow through to… |
|---|---|---|
| Admission, a missing patient, day progress | `clinic_hub.rs` and `ClinicState` | `cases.rs`, `chart.rs`, `mod.rs` for reservation, referral, signing and transitions |
| Personality, speech or payoff | `patients.rs` plural for six profiles | `patient.rs` singular for fitted bodies, `mannequin.rs`, `garment.rs`, `procedure.rs`, `displays.rs` |
| Exam table, probe, diagnosis | `exam.rs`, `ui.rs` clipboard | `chart.rs`, `cases.rs` evidence and eligibility, `radiograph.rs`, `displays.rs` |
| A new case or anatomy | `cases.rs::REGISTRY`, `CaseDef::plan`, `CaseAnatomySpec` | Site, age, eligibility, hazards, target and steps. Cross-check `radiograph::film_point`, `field.rs`, `fx.rs` and the physical prop. |
| Cut, vessel repair, closure | `procedure.rs`, `field.rs`, `seam.rs` | `ProcedurePlan`, `ComplicationInterrupt`, `Incision`, `ClosureSpec`, `ProcedureSummary`. Keep ink and cut masks independent. |
| Tools, tray, drawer and visual feedback | `tools.rs::DEFINITIONS`, `SCALPELS`, `physics.rs::Bench` | `procedure.rs::PROPS`, `geometry.rs`, `style.rs`, `fx.rs`. Match held, tray and collision shapes. |
| Forceps or dropped fragments | `extraction.rs::Pocket`, `tools.rs` | `collection.rs`, `camera.rs`, `mod.rs::interact`. Preserve damped joint, real clearance and RMB release. |
| Bleeding, monitors or complications | `loss.rs`, `rhythm.rs`, `fx.rs` | `procedure.rs`, `displays.rs`, `dev.rs` for the live blood setting |
| HUD, goals, intro, F9 | `ui.rs`, `onboarding.rs`, `dev.rs` | `clinic_fps.rs::display`, `clinic_decay.rs`, `displays.rs`, `mod.rs` gating |
| Continuous hospital and cameras | `rooms.rs`, `scene.rs`, `layout.rs`, `camera.rs` | `lighting.rs`, `clinic_world.rs`, `clinic_fps.rs`. The real OP asset is `assets/models/OPSaalEXPUPDATED.glb`. |
| Walls, windows, doors, Office, exterior | `clinic_architecture.rs`, `office_assets.rs`, `hospital_doors.rs` | `clinic_yard.rs`, `clinic_storage.rs`, `clinic_decay.rs`, `clinic_world.rs` bounds. `office_model.rs` fits the embedded `assets/models/BüroEXP.glb`. `workstation.rs` owns the swivel, `desk_props.rs` the movable items, `clinic_os.rs` the seated screen and `street.rs` the timed visitor. |
| Walk, stance, body and focus | `movement.rs`, `clinic_fps.rs`, `doctor_body.rs` | `movement_tests.rs`, `clinic_connectivity_tests.rs`, door masks, carry release and station picking |
| Props, deliveries, racks | `carry.rs` for pool, controls, reset and slots | `carry_controls.rs` for inputs, `carry_stock.rs` for items, `carry_motion.rs` for pose, `carry_physics.rs` for the solver, `carry_art.rs` for meshes, `clinic_storage.rs` for the rack and `carry_tests.rs` for behavior |
| Office purchases and day sheet | `terminal.rs`, `day_overview.rs`, `clinic_hub.rs` | `src/economy.rs` upgrade registry and modifiers, `src/career.rs` ownership and ledgers, `clinic_world.rs` physical anchors |
| Surgery regressions | `operation_tests.rs` and inline test modules | Run the specific module, then all `op3d::` tests. Broader legacy tests live in `src/tests.rs`. |

**Shared and older systems under `src/`.** Follow `career.rs` and `economy.rs` for durable clinic state. `game.rs`, `view.rs`, `shift.rs`, `clinic.rs`, `progress.rs` and `story.rs` cover shared or older shift, story, progression and desk paths. `pc.rs` and `stock.rs` contain older ordering, lot and pricing logic. `table.rs`, `room.rs` and `station.rs` have older treatment and room interactions. Verify the active caller before changing any of them. A working old stock function alone does not mean the Office terminal orders supplies today.

### Five boundaries to protect

1. **One anatomy.** A case resolves the shared local surgical plane, landmarks, target, region and hazard IDs. Never hand-place a second target on the film. An arm's major vessel label belongs to its region.
2. **Data before special cases.** Add a body to `BODIES`, a tool to `DEFINITIONS`, a prop to `PROPS`, a case to `REGISTRY` or an upgrade to `UPGRADES`. Read the code map's Add 3D content section. Avoid per-case and per-archetype branches scattered across hot loops.
3. **Interrupt and resume.** Steps come from the case. A hazard holds the current step, exposes a physical repair and returns to that step. Off-line work and repaired mistakes remain reportable. Keep progression recoverable without a click-to-complete shortcut.
4. **One bill.** Gameplay records facts in `ProcedureSummary`. Follow `Case::report` and `clinic_hub::score_procedure` for a quote, then `resolve_procedure_outcome` for posting. Preserve the existing career and day-close guards. Keep UI redraw, F9 preview, abandoned attempts and repeated clicks from charging again.
5. **One world, distinct authorities.** The active 3D lens moves between FirstPersonRoam, SeatedAtDesk, StationLocked and UiOverlay. A separate HUD lens exists. Focused roam and seated swivel own the locked cursor. Ignore stale mouse motion on return. The walking capsule, cargo and OP tools have separate simulation responsibilities. Keep body state independent of UI and camera effects.

## Visual and engineering rules

- A rundown clinic should look hand-built. Use flat facets, chunky silhouettes, trim, matte surfaces, restrained stains, purposeful signage and clinical props. Keep procedures non-graphic. Avoid glossy generic panels, neon, emoji, floating arrows, painted cartoon faces, unnecessary lights and new blur or AA.
- Use dark matte `#0E1314` surfaces, readable chalk text, sage for safe, amber for caution and rust-crimson for danger. Show an actionable short goal and why an action is blocked. Let motion and geometry communicate first. Keep native UI legible at small sizes.
- Use butt joints or deliberate offsets, generally at least 0.02 m for new overlays. Keep continuous lighting through doorways. Preserve the walking controller's combined horizontal and downward sweep, grounded stance, camera-only bob and the stop-drop regression coverage.
- Keep work bounded. Reuse meshes, strings, caches and pools. Avoid per-frame heap churn, unbounded searches or growing entity counts. A sleeping physics world must wake on a real change. Include both game cameras in integration tests. Never assume a micro-test exercises the live schedule.
- Preserve the developer switches until explicitly changed. Keep practice, live saves and debug helpers separate. Test session changes, F9, returning from stations, day rollover, shutdown, restart and New Game when touching state.
- Favor a finished, enjoyable interaction with a measurable failure case. Avoid broad rewrites, speculative plugins, gratuitous dependencies, unrelated cleanup and feature creep. Keep a reserve for building, fixing and documenting.

## Future direction

These are design intentions. Pick the next scope with the owner. Prior stage numbering in old docs can differ.

| Horizon | Design question and useful next proof |
|---|---|
| Stage 3B Step 2, proposed | Can physical stock become meaningful without duplicate billing or disappearing inventory? Define the relationship between a delivery, one ten-item crate, an individual use, a saved object and a ledger entry. Decide save migration and recovery before adding the Office order view. Establish the baseline for the two stock tests first. |
| Stage 3B Step 3, proposed | Visitors and disguised inspectors could create conflicting requests and pressure. Reuse appearance and dialogue, keep roles private and give fair conversational clues. Keep visitor outcomes separate from scheduled treatment until settlement. |
| Stage 4, proposed | Returning regulars could remember a specific past decision, with changed dialogue or visible history. Persist a visitor identity distinct from the reusable profile and seed. Update memory only on signed outcomes. |
| After-hours, backlog | After three patients the player might flip CLOSED, repair windows, clean up, fit equipment, receive supplies and prepare trays in the same building. Make this optional and guard against a second daily charge. |
| Broader tactile play, backlog | Extend the existing grip to clipboards, bins, carts and movable clutter. Start with one object that matters. Test a blocked door and a dropped item before growing the set. |
| Later production | More cases and characters, performance and accessibility passes, eventual Steam readiness. Voices, audio and co-op require separate scope. No shipping commitment or release date is implied. |

**Good immediate playtest.** Start a fresh test career apart from the player's save. Can a new player infer the first action, read a patient's attitude, reach the right room and explain the bill? Can they carry a box through two doors, toss it, purchase a rack, retrieve it and see why the rack matters? Record the first point of confusion before adding more systems.

## How to brief the next AI

These are reconstructed working templates based on the recent development requests. They preserve the owner's priorities without needing the deleted conversation. Replace the bracketed parts. Use the small version for ordinary work.

### Short prompt

```text
We're working on Minor Complications in Hospitalv1, Rust / Bevy / Rapier3d.
Read AGENTS.md and START_HERE.md first. Use the reading map for this task.
Check git status and the current code. Preserve uncommitted work and saves.
My goal is [what I want to experience or fix].
Keep [specific behavior]. Leave [non-goals] alone.
Before editing briefly explain the cause or approach and name the relevant files.
Make the smallest complete change, test the affected path and tell me how to try it.
Use concise updates. Be honest about limitations and challenge weak ideas.
```

### Full pass template

```text
STAGE [number] / STEP [number] — [one playable result]

You are working on Minor Complications (Hospitalv1). Read AGENTS.md,
START_HERE.md and the required topical guides. Review the current progress
heading, code map, git status, relevant source and tests. Work forward.
Protect the live clinic, Exam, physical OP, patient, economy, camera, F9,
storage and save paths. Respect the project's performance and visual rules.

1. Outcome
A player starts at [state], does [physical actions] and sees [consequence].
The reason this improves the game is [decision, tension or frustration].
The explicit non-goals are [features to leave for later].

2. Audit before editing
Identify the real cause, exact files, structs, data owners, schedule,
input conflicts and reset paths. Give me an 8–12 line plan before changes.
If the design has a weakness, explain it and choose a better small solution.
Proceed independently on ordinary details. Stop after planning only if I ask.

3. Ownership for a large pass
Use a read-only explorer first. The lead owns integration and documentation.
If delegating implementation, give each writer exclusive file ownership.
After the initial build have an independent read-only reviewer compare the
actual diff against the named docs and acceptance checks. Fix the findings.
Have that reviewer reread the relevant contracts and verify the final result.
If agents are unavailable, explicitly perform and label two self-review passes.

4. Acceptance criteria
[Normal interaction, controls, visual feedback and exact data hooks.]
[Blocked interaction, recovery and an edge case involving physics or UI.]
[What persists and what resets on F9, room change, next patient, rollover,
New Game, quitting and loading. Specify which save must stay untouched.]
[What a player can actually see or measure when this is working.]

5. Verification and handoff
Write focused regression tests. Run cargo check, relevant tests, full tests
and a release build for the milestone. Repeat critical checks after polish.
Smoke test the real executable if possible. Protect the user's saves.
Keep unrelated failures separate. Do not mask failures or claim manual play.
Update relevant guides, progress and code map, and refresh START_HERE.md
when the current milestone, roadmap, paths or contracts change.
Finish with files, tuning values, findings, fixes, results, limitations,
a short playtest route and the next open design question.
```

**Example of the last brief in plain language.** Give the Office a second real door without breaking its window. Build a small utility room and outside delivery pad. Use the existing glove socket for F pickup and drop, RMB toss and E doors or shelving. Keep floor boxes physical and paid bays stable. Add the three F9 helpers, document Blender's exact opening and prove the carry controls cannot interfere with surgery. Stop before inventory purchases, treatment use or visitor systems. This is a record of completed work, not a request to repeat Step 1.

## Verification and keeping this handoff current

Run from the Hospitalv1 root. Add `--offline` when the required crates are already cached.

```powershell
git status --short
cargo check --locked --quiet --message-format=short --color never
cargo test --locked op3d::carry::
cargo test --locked op3d::
cargo test --locked
cargo build --locked --release
git diff --check
```

Use the specific test filter for the changed system. For ordinary docs, validate links, facts and diff. For playable milestones launch `target\release\Hospitalv1.exe` on Windows with a disposable test save or isolated copy. The older `--smoke-test` targets a legacy 2D path. A clean process launch does not prove a full shift or a correct render. Check the real lens, HUD, interaction prompts and focus transitions.

THE NEW OFFICE 3D MODEL IS LOCATED IN ASSESTS DIRECORY

**Recorded Stage 3B.1 baseline, not a promise about later builds.** Two clean checks and two successful release builds. At that earlier milestone 177 OP/clinic tests passed. See the [FPS progress log](docs/FPS_CLINIC_PROGRESS.md) for the latest Pass B results. Both full runs passed 236 of 238. The known failures in `src/tests.rs` were `desktop_orders_physical_pack_and_consumes_it_once` (28 versus 10) and `night_supply_has_deterministic_risk_expiry_and_disposal` ((159, 2, 93) versus (165, 1, 83)). Preserve them as evidence until the relevant scope calls for investigation. The release ran for 27 seconds on Intel Iris Xe with DX12. Temporary debug captures verified selected views. The later Office pass verified the fitted GLB in scripted Windows views. Manual full-shift play and allocation profiling remain open.

**End each significant session** by recording what shipped, what remains an idea, the exact tests and failures, how to try it, any save or asset implications and the next undecided question. Update the first paragraph and last-completed-pass snapshot here when the milestone changes. Put long forensic histories in the progress files. Keep this guide useful even if every chat disappears again.
