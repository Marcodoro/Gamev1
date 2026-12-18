# Complications | Development progress

## 18 December 2026 · Klinik-PC and supplies

This is the current handover. The earlier medical restoration notes below describe the previous build. Follow the [medical design](GAME_DESIGN_V2.md), especially section 5, and the [code map](docs/CODE_MAP.md).

### Playable result

Run [Spiel/St-Klemm.exe](Spiel/St-Klemm.exe) or extract [St-Klemm-Complications-KlinikPC-Windows-x64.zip](St-Klemm-Complications-KlinikPC-Windows-x64.zip) in full. The Windows outputs are local build artifacts. The earlier release ZIP remains separate.

1. Choose **Spielen → Neue Karriere → Pflege** and enter the office. The physical terminal, keyboard and **Klinik-PC** shortcut open KlemmOS in both career and free play.
2. Open **Bestellungen**. Buy Echo-Film for 14, or use the free sample. The ordering window shows expiry, price, remaining cash, available slots and a suitable patient if one is waiting. The shipment arrives immediately. Use **Zum Lager** or close the window and desktop with Esc, then click the left door or the office case.
3. Inspect the selected pack. Drag it to the green **OP-Tablett** or click the ticket button. Dragging to a different bay exchanges shelf assignments. The tray reserves a slot. Red crosses mark expired packages. Select one to dispose of it.
4. Choose **Fallwahl** and open the first probe case. Suitable cards carry a small cross. Hold the probe at signal one to measure both with the linked ring. Complete the procedure, station and bill. For the other supply, buy a Frostkern for 10 and choose a direct cooling order. Cool both sites without visiting the icebox. Mia or an already complete survey preserves the core.
5. The existing hospital loop, optional noir contracts, training, debt, staff, rank and next-day patients continue. There is no separate delivery phase. All supplies are optional.

### Completed in this session

- Removed calibration from tool physics, purchases, labels and help. Standard spring response and tolerances apply. The old paid upgrade transfers to an insulated rack. Old cash and investment history remain intact.
- Six functioning desktop windows with pixel icons, close and minimize controls, a taskbar and predictable Esc handling. **Finanzen** separates case income, inventory, other expenses, debt and closing forecast. **Klinikbau** shares the existing upgrade logic and adds a 72-cost rack with four bays instead of two. It changes the room and extends new legal stock by one night.
- **Kontakte** handles Mia, suppliers, existing campaign contracts and revision. **E-Mail** links live intake or follow-up information, expiry and balance notes to the relevant view. **Bestellungen** and **Schwarzmarkt** feed the same persistent stock.
- The night supplier charges 5 for film or 3 for a core. Risk is assessed at checkout using the existing administration discount on 22 suspicion. Night goods only last through the current night. The game shows the projected total and blocks an embargo or an order causing immediate career closure. There is no random malfunction. Free play keeps its existing inspection consequences.
- The physical stock room uses the existing 120 Hz Rapier room solver. Shelf, hand and tray use common slot coordinates. Pack selection, shelf swaps, unpreparing, expiry, disposal and daily expenses survive save/load. A missed drop returns to the last assigned location.
- Actual tool use records a pending consumption. The invoice removes the prepared pack on a copy, and only settlement commits it. Previewing a bill is safe. Unrelated treatments, duplicate cooling help and skipping the probe leave the pack available. Orders and risk are paid immediately, independent of treatment checkpoints.

### Files and compatibility

- New `src/pc.rs` contains the desktop, live app data, buttons and dispatch. New `src/stock.rs` owns lots, shelf mapping, order rules, room input and persistence fields. New `src/storeroom.rs` draws the door, rack, ticket and tray.
- `src/game.rs` integrates room states, shared purchases, staff, use and settlement. `src/career.rs` writes KLEMM-8 and reads KLEMM-1 through 7. Field 10 is the rack entitlement. Six new words after visits and before optional story fields encode night spending, a one-based packed slot or zero, and four lots. A nonzero lot stores inclusive expiry night times four, plus two for night stock and one for Frostkern. Older saves receive the sample. Back up saves before returning to an older executable.
- `src/main.rs`, `src/view.rs`, `src/night.rs`, `src/rooms.rs`, `src/room.rs`, `src/ward.rs` handle launch checks, PC and inventory routing, contracts, the office and intake. `src/table.rs`, `src/theatre.rs`, `src/coach.rs`, `src/options.rs` handle tool response, linked readings, contextual help and feedback. `src/tests.rs` extends the existing gameplay and rendering checks. Updated both development documents, `docs/CODE_MAP.md`, `README.md` and `Spiel/Spielanleitung.txt`. No dependency or engine changes.

### Verification and limits

- Formatting, locked Cargo check, focused diff and whitespace checks passed. **51 tests passed, zero failed.** New coverage includes a physical terminal click, minimize and restore, Esc, full-rack refusal, shelf exchange, dragging to the tray, save/reload, invoice previews and single consumption, both supply effects, risk refusal, expiry and disposal, staff and inbox navigation, rack purchases and invalid saves. Existing full shifts and clinical interaction tests still pass.
- Built the optimized Windows binary with `cargo build --release --locked`. The updated `--smoke-test` runs without the player's save. It opens settings and practice, starts a career, clicks the PC and order window, buys film, exits both layers, enters the side door and prepares the purchased slot through the ticket. It verifies the first patient reaches a film-enabled examination and saves the submitted frame to `target/window.png`. Both release and extracted ZIP passed. The local and packaged executable hashes match the optimized binary.
- Visually inspected the generated desktop, finance, construction, ordering, contacts, inbox, contract, stock and linked probe frames under `target/screens`. The physical drag and complete billing paths were exercised by tests. No human usability or low-end frame-time trial was performed.
- No known blocking bug in the checked paths. This slice supports one active or minimized window at a time. Opening another replaces it. Email is a live briefing with three entries, without an archive. Shelf positions snap to bays on release. The clinic tracks two consumables and one tray. Damage simulation for inventory, additional treatment equipment, a second examination station, logistics timers and expanded rehab are intentionally deferred.

### Next session

1. Start with the M4 player test. Observe whether a new player finds the side door, identifies the freshly delivered pack, understands the reserved slot, chooses the matching patient and recognizes consumption. Verify a red expired pack and a no-supply playthrough.
2. Compare the three routes of standard treatment, legal packs and short-dated packs over three matched nights. Record time saved, unused units, audit cost, cash after wages and how often the rack or Mia changes decisions. Profile the loaded room on an integrated GPU.
3. Fix any confusion or dominant strategy before adding items. If the two existing uses hold up, prototype one operation or rehab supply whose placement changes a later movement. Preserve the viable standard procedure and add a real trajectory and checkpoint test.

---

## Previous session · Medical career restoration and first connected shift

Read [GAME_DESIGN_V2.md](GAME_DESIGN_V2.md) for the current direction and [docs/CODE_MAP.md](docs/CODE_MAP.md) to locate systems. St. Klemm is the hospital. Complications is the game. Keep new work in the existing career and free play.

### Play this build

- On Windows, run [Spiel/St-Klemm.exe](Spiel/St-Klemm.exe) beside its DLL. The existing executable name and save path are intentional. The distribution is [St-Klemm-Complications-Windows-x64.zip](St-Klemm-Complications-Windows-x64.zip). Extract the entire folder first. Neither personal saves nor settings are in the ZIP. Release artifacts are local and ignored by Git.
- Choose **Spielen → Neue Karriere**, confirm the letter, choose **Pflege**, then click the yellow file or **Fallwahl**. Hover records to compare time, tools, fees and remaining cash. Click a file or a seated patient. The office shortcut **1** still opens the next case directly.
- For a quick comparison buy **Depot I** for 90 from **Kasse + Bau**. Select **Echoambulanz**. Grab the probe with the left button and measure both numbered points to keep the second site's position, receive protection and avoid an ice stop. Holding right or Space at the first point takes a short reading. Fully serve the station and bill regularly to invite a patient back.
- On another shift try **Kasse + Bau → Alle Ausbauten → Werkstatt I** for 125. Select **Splitter-OP**. Notice the heavy piece and the wider green suction area. Release early outside the tray for a recoverable complication. R recovers a lost tool or fragment, H shows contextual animated help and F1 opens practice.

### Milestones against the revised design

| Milestone | Result | What is playable |
| --- | --- | --- |
| M1. Hospital and intake | Implemented and tested | Restored the medical title flow, office, waiting room, OP, station, practice, progression and accounts. Choose three of four to six records. The order persists, VIP and job targets follow the right person and declined contracts carry no automatic standing loss. |
| M2. Physical consequences | Implemented and tested | First-point short reading versus full probe, moving Echo, stored cooling sites, actual splint pose driving the press, quick strips versus paid clasps, recoverable glass loss changing closure. There is no extra payment for causing the complication. |
| M3. Investment and continuity | Implemented and tested for two specialties | The Depot and Werkstatt unlock new referrals and visible OP equipment. Suction moves a real fragment before awarding progress. Mia supplies ice and covers a first loss. Aftercare feeds a named visit into the following night. Bill, station and shift report explain the return. |
| M4. Comprehension and replay | Partial | Contextual markers, animated buttons, a movement demonstration on hesitation or a miss, new tool help and feedback use the live task. Demonstrations retire on success in the running session. Native and automated checks passed. First-time player observation, multi-night balance and low-end profiling remain open. |
| M5–M6. Rehabilitation and distinct departments | Planned | Existing rehabilitation decisions, career tracks, staff, ranks, projects and debt remain. Full physical rehab, dedicated specialty rooms, new staff roles and a long-term patient history are future work. |

### Decisions and boundaries

- Retired Night Cart from the executable and the active design. Retained the original research and applied it to physical transfer between procedures, choosing whom to admit, patient continuity, visible purchases and situational teaching. [archive/night-cart/original-design.md](archive/night-cart/original-design.md) holds the prior proposal. [implementation.patch](archive/night-cart/implementation.patch) includes the prior source, tests and progress report. Restore only in a separate clean checkout of `73b0eca`. The previous Windows ZIP remains separate. No runtime mode switch or new dependency was added.
- Chose two specialist services on the existing OP floor first. Their affordances can be tested using the established physics and layout. They reuse case profiles with new mechanics. Existing clinics with the matching upgrades qualify immediately. Separate room layouts need their own playable purpose. No playable content depends on accepting noir jobs.
- A clean case means correct treatment, no referral to the senior doctor and at least 70 stability. A return also requires at least 70 satisfaction, hands-on station completion and a regular invoice. Only the first eligible bill each night books one visit. It replaces the alternative record for one night, occupies a normal slot if selected and cannot schedule itself. The saved previous procedure determines the new complaint and blue or violet result. This is intentionally a small history.
- The current medical procedures are fictional game rules. Confirmations remain for replacing saves and consequential story actions. The release keeps Cargo's existing package version and file names to preserve the build and update path.

### Architecture and files

| Area | Changes |
| --- | --- |
| `src/main.rs`, `src/night.rs` | Complications title and career letter, medical startup and a Windows smoke path through the first real career file. |
| `src/clinic.rs`, `src/ward.rs` | New clinical rules module for availability, fee, exam expense and past treatment. Reception draws and hit-tests the same cards. Files 0–2 are the scheduled set, 3 is the alternative or return, 4 is Echo and 5 is surgical. |
| `src/game.rs`, `src/story.rs` | Admission rotates the selected file into the next treatment slot. The file determines procedural randomness and identity. The case counter owns capacity. Setup and event handling transfer survey sites, shields, splint pose and losses. Invoice previews run on a copy. Settlement commits the visit, rewards, standing and night results. |
| `src/career.rs` | KLEMM-7 adds a six-value permutation and current and next visit codes after project fields and before the optional story. Zero means no visit. Nonzero codes combine the person with a stable treatment index in `Visit::HISTORY`. Older versions 1–6 load with defaults. Keep the current patient count and history order stable or migrate the encoding before extending them. |
| `src/table.rs`, `src/instruments.rs`, `src/theatre.rs` | Preserve 120 Hz Rapier. Actual pin locations, piece mass, spring suction, moving signal, pack capacity, table cues and action demonstrations. Existing sound events provide feedback including a rising clasp sequence. |
| `src/coach.rs`, `src/options.rs`, `src/rooms.rs`, `src/view.rs` | Live gestures and H help, equipment in the room, file comparisons, diagnosis choices, treatment status, station invitation, receipt and follow-up navigation. |
| `src/tests.rs`, `README.md`, `Spiel/Spielanleitung.txt`, `docs/CODE_MAP.md` | Regression tests, German player documentation and development navigation. No changes to Cargo.toml, Cargo.lock, the room solver, the station solver or the audio backend. |

### Verification

- `cargo fmt --all -- --check`, `cargo check --locked --quiet --message-format=short --color never` and `git diff --check` passed. Reviewed the focused source changes. The archived patch passed `git apply --check --cached --whitespace=nowarn archive/night-cart/implementation.patch` against the original index.
- `cargo test --locked --quiet` passed **46 tests, 0 failures**. Coverage includes real fixed-step mouse trajectories, two reading routes, both primary closure choices, actual release into suction with no early credit, a dropped piece with and without Mia, a complete three-case shift, VIP reordering, next-night patient identity and complaint, a paid-case lock, malformed roster rejection, older save migration and ten funded nights without contracts. An old campaign test assumed an automatic jump to the OP. Updated it to verify the new reception route and the specific returning patient before entering the OP.
- Reviewed the generated frames under `target/screens` including title, office, admissions, referrals, investigation, closure, suction, bill and build screens. Corrected overlapping captions and free examination labels. The frame outputs are regenerated by `render_and_check_click_targets`.
- `cargo build --release --locked` passed on Windows. The optimized exe and the copy extracted from the distribution both exited 0 with `--smoke-test`. It opens Bevy, checks settings and practice, enters a new career without accessing the player's save, picks a reception card with the live hit test and captures the examination texture at `target/window.png`. Verified matching SHA-256 for the packaged exe, local game and release output. The ZIP also contains the runtime DLL, German instructions and licenses.

### Limitations and next session

No known launch or progression blocker remains in the exercised paths. Automated trajectories establish reachability. They cannot establish enjoyment, readability for a new player, audio quality or frame pacing. The smoke image is the submitted texture, not a GPU readback. The existing checkpoint design reopens an interrupted case at the desk and restores paid premiums, without restoring live physics. A paid case must be finished before choosing another patient. Older executables cannot read KLEMM-7. Keep a copy of the old save before switching back.

1. Begin with M4. Watch a first-time player open a file from the desk, compare expected spend, find the probe's active end, try a short reading, release a fragment and recover it. Check whether they can explain the change of closure and the follow-up offer. Repeat with sound muted and guides disabled. Fix the specific failed cues first.
2. Run three matched-seed career paths through at least three shifts. Compare early Depot, early workshop and saving for staff. Track cash after rent, time per case, chosen versus skipped referrals, actual losses, repeat bookings and satisfaction. Tune the risk and fee tradeoff if one purchase dominates. Verify DirectX 12 frame times and pointer latency on an integrated GPU during throwing, suction and station stacking.
3. Once those checks pass, implement one M5 rehabilitation interaction in `station.rs` and `game.rs`. Let the fitted splint affect a balancing task, with existing ward service as the alternative. Feed the outcome into the return visit, explain the difference on the invoice and test both paths and their reloads. Add a save migration if the stored result expands.
4. Only then prototype a dedicated room and one assignable staff responsibility. Update this document and the code map with the accepted changes.
