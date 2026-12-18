# St. Klemm V2 — The night cart

**Design proposal for the next playable slice · Baseline 0.7.0 · No V2 systems implemented**

> Run a shabby night clinic where the patients have impossible problems. Rig a cart, make a promise, then see if your contraption works when the patient sneezes.

The moment to build toward is a player watching a loose capsule roll straight into a mug they put there and saying, **“Wait. I can do that on purpose tomorrow.”** The next morning they can afford a proper catcher. They might keep the mug.

Build one excellent shift before adding cases, rooms or an engine-wide camera change. The test of this direction is whether someone willingly replays **the same patient** with a different setup, even when the second run pays nothing.

## 1. Why the current game runs out of reasons to play

These are design hypotheses from the current rules and screens. We have automated evidence that many interactions work. We have no retention study and no observation of a new player learning unaided.

| What 0.7 does well | Where it loses the player | Decision |
| --- | --- | --- |
| The office is full of throwable objects. The handset, clock and globe open useful destinations. | The fastest competent play is to click through. Moving the furniture solves almost nothing. A broken prop mainly costs money. | Put the equipment the player will actually use in this room. Make preparation persist. |
| A case has a name, symptom, tools, targets, follow-up and a bill. | The player often matches a highlighted item, follows a prescribed gesture, then changes to a different task. The result of one action rarely changes the next physical problem. | Give the patient one concrete wish. Carry a physical result from the table through handover. |
| The OP automatically tidies itself. | This also erases useful experiments. Room objects and the close-up live in separate simulations. A clever placement cannot help at the table. | Keep the safety reset for loose clutter. Preserve intentional cart fixtures and completed work. |
| There are two jobs, ranks, 15 upgrade levels, stars, three projects, premiums, faction meters and debt. | Too many answers to “what went up?” and too few to “what can I do differently now?” Some of the best purchases skip play. | Put the bottleneck, the purchase and its effect in the same scene. Retire redundant progression gates. |
| Extra payments finally shorten the career. | The debt is still a distant negative goal. A player can succeed financially and see almost the same workplace tomorrow. | Make restoring a functioning local clinic the visible campaign. Debt limits choices along the way. |
| The noir story gives the office personality. | Both factions lose five points for each unfulfilled nightly job, including jobs never accepted. Starting at 50, ignoring one faction for seven nights takes it to 15 and ends the career. An apparently optional activity is mandatory. | Remove passive faction decay and forced wrongdoing. Refusing work must leave a viable public clinic. |
| Labels, animated help, highlights and reset already exist. | “Use the syringe” can mean find a sprite, click its body, move its tip, press a second button, release it or look at another view. Tool names do not identify the missing action. | Teach the exact hand movement at the point where it becomes possible. |

**Code anchors.** Follow `src/game.rs` from `choose` through `setup`, `discharge`, `invoice` and `settle`. Compare `src/room.rs` with `src/table.rs` for the two physical spaces. See `src/progress.rs` for the goal rotation and project gates, `src/story.rs` for `close` and `ending`, and `src/coach.rs` plus `src/options.rs` for guidance. Preserve the existing separation of previews from posted money.

## 2. Research that changes the design

The evidence below comes from documented gameplay sequences, developer accounts, reviews and individual player reports. Player comments illustrate different experiences. They don't establish how often those experiences occur. I did not personally play these comparison games or measure their retention.

| Evidence | What to take into St. Klemm | What to leave behind |
| --- | --- | --- |
| In [Teardown’s design notes](https://blog.voxagon.se/2020/11/05/teardown-design-notes.html), Dennis Gustafsson describes failed prototypes, unrestricted preparation, a player-triggered challenge and saves during preparation. Even a larger level can make preparation tedious. | Separate playful setup from a short commitment. Let the player test the cart on a dummy, then deliberately ring the service bell. | Long walks, forced speed throughout the shift and a reset of the whole night after a mistake. |
| [PlateUp!’s creator](https://news.xbox.com/en-us/2024/02/16/plateup-combining-kitchen-chaos-and-management/) describes starting with one dish, moving appliances and later choosing menu complexity or customer pressure. A [Steam player review](https://steamcommunity.com/id/SappyZoe/recommended/1599600/) singles out layout ownership and limited space as the pleasure and constraint of automation. | Offer control over the next complication. Equipment competes for physical space. A rearrangement can be as valuable as a purchase. | Co-op throughput tuned for several hands. One player must always have time to think. |
| A [Hardspace: Shipbreaker gameplay walkthrough](https://www.gamespew.com/2022/09/how-to-depressurize-a-ship-in-hardspace-shipbreaker/) shows a scanner changing the plan when adjacent compartments differ. [PC Gamer’s hands-on review](https://www.pcgamer.com/hardspace-shipbreaker-review/) describes salvaging individually valuable parts and preparing for risky extractions. | A scan should reveal a property that changes where the player puts something. Save partial successes when the rest goes wrong. | A mandatory scan whose only outcome is permission to continue. |
| [Tamaster’s player review](https://steamcommunity.com/id/tho545454/recommended/1161580) values precision and tangible tool upgrades but reports unclear story progress. [Another experienced player](https://steamcommunity.com/id/leosefcik/recommended/1161580) enjoys discovering routes yet finds the late game repetitive once hazards and tools are familiar. | Make the next restoration and its requirements visible. Later patients should combine familiar rules in ways that invalidate yesterday’s default arrangement. | More health bars, more identical pieces or a bigger debt as substitutes for mastery. |
| In [PC Gamer’s Two Point Hospital review](https://www.pcgamer.com/two-point-hospital-review/), reputation attracts patients, putting pressure on shared diagnosis capacity. The player’s earlier success creates the next management problem. | Completing a local contract earns a new choice of work. The queue becomes interesting because different patients can use the same setup. | Punishing success with unavoidable extra work. Cap the shift and let players decline. |
| [Factorio’s developers](https://www.factorio.com/blog/post/fff-361) explain why they combined tips and playable mini-tutorials, using prerequisites and player actions to surface relevant lessons. | Use the same interaction state for the marker, the help animation and practice. Offer help after a specific mistake. | A front-loaded manual or two conflicting help systems. |

**A useful screen-level detail.** In PlateUp!’s [actual day-seven preparation screen](https://www.plateupgame.com/screenshots/BuildTime.png), five expected groups, party sizes, available money and a selected research desk’s cost are visible alongside the kitchen itself. The player can see both the problem and where a solution would fit before starting service. For St. Klemm, pin the next two device silhouettes to the cart handle. Hovering over a rental should preview its footprint on the real surface and show the cash left afterward. Keep the player’s hands and the relevant equipment in view.

The most transferable pattern is that **a problem survives long enough for the player to form a theory, change something and observe the difference**. If an upgrade simply deletes the problem, or randomness replaces it before the player can retry, the chance to learn disappears.

## 3. One direction — a small clinic built around one travelling workbench

The doctor is also the night engineer. Patients arrive with absurd wearable devices and peculiar requests. The player repairs fictional gadgets, handles improbable cargo and makes choices about service. All interactions are stylized toy physics. No real diagnoses, substances, anatomy lessons or medical techniques.

The **cart** links the office, treatment bay and handover. It can already be useful in the existing cutaway view. In a future 3D clinic, players will be able to walk around it, dock it and reach its shelves. A doorway click moves it instantly for the first prototype.

### What the player does

1. **Look at the arrivals.** The appointment rail shows a portrait, a tiny looping symptom, the guaranteed fee and one optional wish. The first patient is ready now. A starter cart is preloaded. No compulsory management visit.
2. **Choose the approach.** Pick the next patient among those waiting. At the cart, try a free dry run, borrow a fixture for one case or keep a familiar setup. The patient reacts in preview. Reading, planning and help never consume a promise.
3. **Make one promise.** Accept the base job or also promise a visible result such as keeping the patient's souvenir dry. The displayed fee, extra amount and failure outcome are fixed before the bell. Declining a wish costs no reputation.
4. **Do one linked physical job.** Grip, position, secure, release. The unusual patient rule changes what moves. A scan, if useful, reveals the next impulse or hidden weight. The player can use a fixture, improvise a stop or steer by hand. The same objects are still there when the job ends.
5. **Hand over the result.** The patient uses it. Their reaction and a printed receipt explain exactly what happened. Normal billing is automatic. A dropped souvenir can be recovered. An accepted but missed wish loses only its supplement and produces a specific response.
6. **Keep or change the setup.** The next portrait slides forward. A compatible job makes keeping a jig attractive. A higher-value job may warrant rebuilding. At close, review one costly incident, pay expenses and choose the next improvement or extra debt payment. The new fixture is on the cart at opening.

### Physical rules worth learning

- Two mounting sockets, a clear work surface and a shallow loose tray. The basic fictional tool is tethered to the cart and always available. Fixtures occupy sockets. Loose props consume actual space and can move. A free starter rail and a padded catch tray are available from the beginning.
- Left drag moves a tool or loose object. Right hold grips a marked part. Release right to let go. Q/E or the wheel rotates. Moving directly over a legal mount shows the seated silhouette. Release on the silhouette to attach. A visible latch and a small tug confirm that it holds.
- **Free experiment.** Pull the striped test handle to replay the next pulse using a dummy puck and the actual constraints. Reset restores the setup. A stencil marks the last landing point. The player can move one object and compare.
- **Commitment.** The player rings the bell. Only a specifically accepted express promise measures time, in clearly telegraphed machine cycles. A missed window still allows normal completion. Pause and help freeze the mechanism. No requirement to wait for every body to sleep.
- **Failure stays local.** A gutter returns escaped pieces to the tray. A failed latch opens visibly. An essential tool has a free replacement. Fixing a mistake costs position or an optional opportunity. No cascade of repair fee, bad diagnosis, lost rank and lost night for one slip.
- **Reset policy.** Reset the current attempt, preserve completed latches and the last deliberate mounted arrangement. Clear stray props between cases. A player can pin one safe prop placement as a reusable setup after a successful test. No raw Rapier handles or velocities in a save.

### The rhythm to aim for

| Horizon | Player experience | Evidence it works |
| --- | --- | --- |
| 30 seconds | Spot a wobble, catch a part, hear a latch, see the patient try it. | The player can point to what their hand changed. |
| 5 minutes | Complete one or two cases using the same rig differently. Decide whether to reconfigure or take the easy fit. | They can say why a different tool or placement would help. |
| One night, initially 8–12 minutes | Three paid appointments, a result to remember and one affordable improvement or deliberate saving decision. | They can name a thing they want to try next night. |
| One hour | A visibly repaired bay, a preferred rig, an unlocked supplier and a patient returning because of an earlier result. | Two players’ carts look and work differently. |
| Ten hours | A debt-free route is attainable. Run a distinctive specialist or general clinic, finish outstanding neighborhood commitments, or retire with a short illustrated record of the place. | Continuing is a choice. A satisfying ending is a success, even if it happens earlier. |

These are pacing targets to test. No promise of ten hours of unique content. If players stop experimenting after twenty minutes, fix that before producing a campaign.

## 4. A complete night — the orchestra has a gig

All names, figures and outcomes below are proposed tuning examples. The slice needs just the first patient and a repeat booking.

**21:55 — office.** Cash €205. Debt €9,700. A brass sign above the empty left bay reads “Twin catcher · €320 · see it work.” A little wind-up model shows it holding two pucks. The music school sent three people. Their portraits show which device is misbehaving. The player notices two round parts and chooses to see those patients consecutively.

**22:00 — Lotte and the hiccup accordion.** Three buckles have sprung open on a wearable accordion. Each closed buckle plays a note and ejects a felt button sideways. Lotte wants her silver button back. A vibrating bellows and an arrow show the next impulse. The player rotates the free rail toward the tray, braces it with the office mug and pulls the dummy lever. The button jumps the lip. Moving the mug closer produces a satisfying clink. During the live job two buckles are easy. The third button bumps the mug and spins into the tray. Lotte plays a chord and pockets the silver button. **€150 + €40.** The player keeps the rail where it is.

**23:40 — Theo and the echo helmet.** A badge rattles inside a transparent helmet. Returning it in two pulses pays extra. The player could watch the free demonstration and catch it by hand. Instead they borrow a magnetic stop for €20, leaving the other mount for the rail. The test shows the badge sticks to the stop but the felt button from the previous case would not. The player angles the guide, catches the badge and releases it into its matching slot on the second pulse. The helmet repeats Theo’s thank-you twice. **€145 + €35, less €20.** The rental bought reliability and let the player keep a useful layout.

**02:10 — Mara and the runaway raincoat.** Two toy clouds on a coat must be latched into place. Mara would like the paper concert ticket on her lap kept dry. The rented magnet has gone back. The player accepts the wish and tries to shield the ticket with the mug instead of relocating it. A cloud knocks it over and stamps a wet ring on the ticket. The basic repair succeeds. Mara folds the ticket into a paper boat and sails it back across the tray. **€160, no €40 supplement.** The receipt shows the wet ring beside the missed promise. The player can replay this setup for free after the shift. A retry never changes the posted bill.

**05:30 — close.** The receipt can be expanded, but the important result is visible immediately.

| Cash movement | Amount | Running cash |
| --- | ---: | ---: |
| Opening | | €205 |
| Three completed jobs | +€455 | €660 |
| Two fulfilled wishes | +€75 | €735 |
| Stop rental | −€20 | €715 |
| Rent and wages | −€270 | €445 |
| Required installment | −€100 | **€345** |
| Buy the twin catcher | −€320 | **€25** |

Debt is now €9,600. The player could instead pay €300 extra and keep €45, or keep the entire €345 liquid. Tomorrow’s free appointments cover the compulsory costs even with €25 in the drawer. The two promises earned a return visit from the band, with two opposing ejectors. The twin catcher would let the player handle both at once. The bracket physically unfolds on the cart. **That return booking is the reason to start the next day.**

Today’s game would mostly have rewarded three isolated tool sequences. Here the first case teaches the player something useful for the second, the second tests a purchase, and the third gives them a specific plan to improve. The comedy has an observable cause.

## 5. Economy and campaign

### Prices should answer a question

Keep the existing €10,000 debt, mandatory €100 installment and extra payments as a comparison baseline. Use the existing €270 base overhead for this example. Start the slice with only cash and clinic trust visible. New saves still start at zero suspicion. Hide the police meter until the player knowingly accepts a shady offer.

- **Safety floor.** The three free-route jobs must cover base overhead and the installment if completed without bonuses. With €455 in base fees, that leaves €85. Test this for every generated slate. Exclude voluntary wages, rentals and investments from the guarantee, and show their effects before purchase. Keep the starter cart usable at zero cash.
- **No phantom expenses.** Quote the guaranteed fee, optional supplement, rental and expected evening balance together. Charge once. If a promise is declined, do not list its value as a loss. If a promise fails, show the event that caused it. No pay for practice. No reroll on reload.
- **Buying versus borrowing.** A basic stop might cost €100 or €20 per use. Five uses buy it. A specialist who needs it every night should buy early. A generalist may prefer to keep the socket and cash available. Owned fixtures can be stored and remounted free. Let players try expensive equipment in the office before spending money.
- **A purchase changes a gesture.** The twin catcher holds a second moving part while the player works. A swivel mount redirects a guide without clearing the deck. A padded drawer rescues one loose prop but occupies the tray. Prototype only the catcher. A faster progress bar is insufficient.
- **People change capacity.** Eventually let Mia hold one marked lever or prepare the next rig for her existing nightly wage. Show her occupied hand and when it becomes free. A player working alone can always solve the same case in a different order. Do not build autonomous staff pathfinding for this.
- **Quality changes demand.** Keep one visible patient promise and a record of what happened. Fulfilled promises bring optional referral cases with new combinations and higher fees. A disappointed visitor may return with a repair request that restores trust. No permanent exclusion for one mistake.
- **Difficulty belongs to the player.** A normal contract has no timer. Express work binds a player to a number of pulses for an extra fee. Premium work requires keeping a fragile object intact. Only offer constraints with a known feasible route. Don't stack both before the player has independently completed each.
- **Growth changes the room.** Repair the shutter at the first public milestone, open a previously dark work bay at the second, and turn the shabby waiting area into a neighborhood clinic at the third. Give each a use, such as a test bench, a second saved setup or a choice of referrals. Leave the old paint and the player's ridiculous mug visible.

### Where long-term balance can fail

At €140 retained per night before discretionary spending, paying all surplus toward debt gives an optimistic average reduction of €240 including the compulsory payment. That is about **42 nights**, or roughly seven hours at ten minutes each. With no extra payments it takes **100 nights**, nearly seventeen hours. This is a warning about repetition, not a content plan. A €320 purchase that earns just €15 extra each night takes over 21 nights to recoup. Make it fun immediately or lower the price.

During the slice, simulate a frugal route, a rental-heavy route and an equipment-first route across the same slates. Compare net cash, distinct actions, missed promises and time until a meaningful purchase. Target a first useful purchase within two successful nights, a substantial change within five, and a visible difference the next morning. If there are only six interesting nights, end the prototype on night six. Never inflate prices to stretch it.

### Keep, change, park

| Current system | V2 decision |
| --- | --- |
| Rapier objects, breakage, room art, short sounds, hand controls | Keep. Add a cheap recovery path. Reserve destructive slapstick for loose props and fictional devices. |
| Three appointments, seeded nightly variation | Keep the count for the slice. Let the player order them after the first lesson. Persist the slate and the player’s choice. |
| Probe, X-ray, distinct treatment tools | Use a scan only when it answers a planning question. A picture might reveal a hidden counterweight. Cut rote double confirmation. |
| Separate station after every case | Replace with one case-specific handover. Retain the existing gripper or scale where it changes the result. A job that has no useful handover ends at the table. |
| Care versus administration chosen at opening | Move this choice into play. Hands-on service, self-service equipment and paid assistance can coexist in one shift. |
| Automatic bonuses, stars, job ranks, projects and five ladders | Keep the reliable accounting. Freeze new currencies. Convert useful unlocks into demonstrated clinic capabilities. Fold duplicate bonuses into one promise. Archive old ranks as certificates. |
| Faction errands, compulsory loss, duplicate billing decisions | Park for the slice. Later offer a voluntary noir branch with explicit commitments, visible risk and a way out. Ordinary work stays profitable. |
| Existing saves and modes | Keep 0.7 careers loadable under their own rules. Test V2 with an opt-in separate save. Never silently erase paid upgrades or convert balances. |

## 6. Guidance — teach the next movement where it happens

Use a **single actionable cue** anchored to the live object. The patient's face and their moving gadget explain the outcome. A solid outline identifies the object. A striped socket shows the destination. A ghost shows motion. A click and a check mark confirm completion. Shape and sound carry the same information as color. No flashing wall of arrows.

### The first minute

1. **Start in the room.** A patient's file visibly rattles in time with their accordion. Clicking the file or the waiting patient leads to the same cart. No compulsory role, faction briefing, shopping trip or separate tutorial. Keep the story letter available on the desk.
2. **Show the problem.** A loose buckle plays one sour note. The patient points at it. A two-second loop shows what a closed buckle looks and sounds like. The first demonstration has no running cost.
3. **Teach one action.** The tool handle gets a moving outline. A left-mouse icon depresses and stays down. A short ghost travels from handle to ring. On actual pickup the handle highlight disappears immediately.
4. **Teach grip.** When the tip enters the ring, the jaws preview closure. Only now show the right-button cue. Show the elastic connection as soon as the grip succeeds. Releasing early gently springs it back. The ring remains available.
5. **Teach release.** The socket grows a visible notch when aligned. The right button on the icon rises. Releasing locks the buckle and produces a note. Leave the next buckle with a subtler outline. The third has no ghost unless requested.
6. **Let the player make a discovery.** The first ejected button lands in a wide tray. The next one rolls past the same spot. Offer the free rail and test lever. Leave room for the player to try the mug. Pay for the completed repair even if they ignore this optional lesson.

### Worked interaction — the existing fictional syringe

Reframe the sprite as a **color pump** for a cartoon cloud badge. The patient wants its missing stripe restored. No real substances, dosing, body targets or real-world procedure. Preserve the existing two-stage press and release.

```text
 [shelf]       [cart handle]──○      ◈ reservoir       [striped badge]
 outline        left stays down       matching mark     empty stripe
                          ○ → ◈      hold right         fill window
                                       release right → match stripe
                                                        chime + pattern
```

| Observed state | What changes on screen | Example short German cue |
| --- | --- | --- |
| Searching the room | A pulse travels from the empty badge to the actual shelf item. A locator follows it even if moved. | „Die Farbpumpe fehlt.“ |
| Clicking the nose or empty table | Only the grabbable handle lights. A ghost presses and holds at that handle. | „Hier links halten.“ |
| Holding the body over the right symbol | Draw a small line from the actual tip to its matching socket. | „Den Ring zur Raute ziehen.“ |
| Aligned but not gripping | The socket and tip form a complete diamond. Animate the second mouse button or Space. | „Rechts dazuhalten.“ |
| Full but still holding right | Freeze the filled window. Show the right button rising, left still depressed. | „Nur rechts loslassen.“ |
| Wrong socket | Two different shapes wobble apart. No loss of progress. | „Gleiche Zeichen verbinden.“ |
| Completed | The stripe appears on the patient's badge, the patient reacts, the tool goes quiet. | „Streifen zurück!“ |

Re-use the live state predicates in `Table::ready`, `seam_ready`, grip and release state, and `coach::current`. The ghost, input acceptance and success mark must agree on geometry. A help animation should begin at the missing step, using the current mirrored orientation and the player's bindings.

**Escalation.** Start with a visible affordance. After roughly four seconds without progress while looking at the task, offer a ghost. After two failed attempts at the same transition, show one reason and a replay button. H opens a pause-safe demonstration. F1 opens a practice copy of this exact arrangement. Returning restores the live cart. Reset explains precisely what will move. Stop automatic prompts after demonstrated success, with an always-available “show me” control. No counting time while paused, reading or unfocused.

**Priority rule.** During a grip, the current hand action owns the cue. On release, show the outcome. Optional offers stay pinned to the file. Rewards never cover the target or displace a corrective hint. The receipt is for reflection after the action.

## 7. Build order and decision gates

Estimates are rough focused developer days for one person familiar with this repository, with the current art style, local saves and no new dependencies. They include basic tests, exclude external playtest scheduling and may double if input or collision assumptions fail. Stop at each decision gate. Do not schedule the whole campaign from this table.

| Priority | Deliverable | Complexity and effort | Pass condition |
| --- | --- | --- | --- |
| P0 · next session | Record an unaided 0.7 first case. Mock the cart on paper using the existing seal tool, a rail and three tokens. Ask a second person to predict the next landing. | Low · 0.5–1 day | Identify the first point of confusion and a plausible reason to move the rail. Rewrite the puzzle if the rail has only one obvious place. |
| P1 · prove the toy | Isolated test scene using the existing table, one accordion, one pulse, a dummy handle, a free rail, a mug and a reset. No campaign, cash, new room or staff. | Medium–high · 3–6 days | Two reliably different solutions. A tester chooses to try another setup with no currency reward. A missed button is recoverable. |
| P2 · prove comprehension | Live markers, grip/release feedback, context replay, patient reaction and input recovery during pause. | Medium · 2–4 days | At least four of five first-time testers finish the first latch unaided. No one needs a verbal explanation of what success looks like. |
| P3 · prove continuity | Office-to-table docking, one saved arrangement, identical dummy and live parameters, partial-result handover. Rebook the same device with one changed property. | High · 3–6 days | Moving a fixture in the office predictably changes both cases. Reset, pause and reload cannot duplicate or lose parts. |
| P4 · prove the economy | One three-case night with a choice of order, wishes, rental, one permanent fixture, auto-billing and the next morning. | Medium–high · 3–5 days | Cash reconciles down to the last euro. A free route works. A player can name what they want to afford and demonstrate what it changes. |
| P5 · decide whether to expand | Five-night seeded trial, one returning visitor, one visible bay repair, balance and low-end profiling. | Medium · 3–5 days | Multiple viable approaches emerge. Players change preparation in response to what happened yesterday. If they only click through, revisit P1. |
| Later · 3D feasibility | Build a single walkable room with a docked work surface, depth cues and an optional locked interaction camera. Compare against the same puzzle in cutaway. | High · 5–10 days for a spike only | Proceed only if depth enables a useful physical solution, pickup accuracy holds and the target laptop stays responsive. Full conversion is a separate estimate. |

**Scope boundary for tomorrow.** Finish P0 and start P1. A satisfactory end-of-session demonstration is one person placing an ordinary object, testing it, seeing a bad bounce and improving it. A new menu, another patient list or a larger map does not advance this test.

### Technical risks and constraints

- **Two worlds.** The current 640×360 cutaway uses Rapier3D with constrained axes, room gravity and a separate treatment surface. Represent each mounted item by a stable identity, socket and local pose. Recreate it in the active scene at the existing scale. Start with one work plane. Do not promise arbitrary objects can cross worlds until collisions and art agree.
- **Rolling requires a force.** A horizontal top-down table has no room gravity. Use a short visible bellows impulse, a damped puck and shaped colliders. A purely painted mug cannot catch anything. Prototype a shallow U-shaped insert or a simple deflector. Cap speeds and test glancing impacts and wedged pieces. An ordinary shot should settle without turning into an accidental throw.
- **Fair replay.** Persist the seed, order, promise and fixture slots. Freeze the same source impulse and starting transforms for rehearsal and live play. Use a marked landing band, not a pixel-perfect trajectory claim. Validate a known solution for each authored layout before adding bounded random offsets. No hidden dice roll after commitment.
- **Money and save safety.** Reuse the preview/commit distinction in `Game::invoice` and `settle`. Bind payments to a case identity. Reopening help, resetting, hovering, reloading and replaying must never reissue money. Keep the existing free-play and career saves separate from the experiment.
- **Performance.** Simulate one active cart at the existing fixed step. Sleep resting bodies, bound debris, and run rehearsal on demand. Record frame times with the current case and the same scene under worst-case contact load on the UHD 620. Compare median and slowest 1% frames before deciding on 3D. No hardware performance claim yet.

### Playtest script and reasons to stop

Give a new player a single sentence, “Help Lotte get her accordion working and return her silver button.” Then stay quiet. Note the first click, first successful grip, first unexplained error, requests for help, the moment they predict an outcome and any voluntary retry. Ask what they think they earned and why. Give an experienced player the same seed, then reverse the ejection direction without changing the controls.

- **If people read but still miss:** inspect the handle hotspot, coordinate transform and response latency before adding text.
- **If everyone uses the same solution:** change the relationship between the exit, guide and tray. Do not raise the price of the winning tool.
- **If physics is funny only to observers:** shorten the recovery, protect completed steps and let the player deliberately reproduce the accident.
- **If buying equipment ends the fun:** make equipment change the action or reveal a more interesting optional job. Remove the purchase if it only deletes play.
- **If players understand everything and still quit:** ask them to replay for free with a different setup. If they decline, the physical problem itself needs another iteration. Do not add a reward streak.

The next major update earns its scope when a tester remembers a particular patient, can explain what went wrong, and has their own idea for tomorrow.
