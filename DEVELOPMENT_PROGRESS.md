# Complications | Development progress

**18 December 2026 · Medical career restoration and first connected shift**

Read [GAME_DESIGN_V2.md](GAME_DESIGN_V2.md) for the current direction and [docs/CODE_MAP.md](docs/CODE_MAP.md) to locate systems. St. Klemm is the hospital. Complications is the game. Keep new work in the existing career and free play.

## Play this build

- On Windows, run [Spiel/St-Klemm.exe](Spiel/St-Klemm.exe) beside its DLL. The existing executable name and save path are intentional. The distribution is [St-Klemm-Complications-Windows-x64.zip](St-Klemm-Complications-Windows-x64.zip). Extract the entire folder first. Neither personal saves nor settings are in the ZIP. Release artifacts are local and ignored by Git.
- Choose **Spielen → Neue Karriere**, confirm the letter, choose **Pflege**, then click the yellow file or **Fallwahl**. Hover records to compare time, tools, fees and remaining cash. Click a file or a seated patient. The office shortcut **1** still opens the next case directly.
- For a quick comparison buy **Depot I** for 90 from **Kasse + Bau**. Select **Echoambulanz**. Grab the probe with the left button and measure both numbered points to keep the second site's position, receive protection and avoid an ice stop. Holding right or Space at the first point takes a short reading. Fully serve the station and bill regularly to invite a patient back.
- On another shift try **Kasse + Bau → Alle Ausbauten → Werkstatt I** for 125. Select **Splitter-OP**. Notice the heavy piece and the wider green suction area. Release early outside the tray for a recoverable complication. R recovers a lost tool or fragment, H shows contextual animated help and F1 opens practice.

## Milestones against the revised design

| Milestone | Result | What is playable |
| --- | --- | --- |
| M1. Hospital and intake | Implemented and tested | Restored the medical title flow, office, waiting room, OP, station, practice, progression and accounts. Choose three of four to six records. The order persists, VIP and job targets follow the right person and declined contracts carry no automatic standing loss. |
| M2. Physical consequences | Implemented and tested | First-point short reading versus full probe, moving Echo, stored cooling sites, actual splint pose driving the press, quick strips versus paid clasps, recoverable glass loss changing closure. There is no extra payment for causing the complication. |
| M3. Investment and continuity | Implemented and tested for two specialties | The Depot and Werkstatt unlock new referrals and visible OP equipment. Suction moves a real fragment before awarding progress. Mia supplies ice and covers a first loss. Aftercare feeds a named visit into the following night. Bill, station and shift report explain the return. |
| M4. Comprehension and replay | Partial | Contextual markers, animated buttons, a movement demonstration on hesitation or a miss, new tool help and feedback use the live task. Demonstrations retire on success in the running session. Native and automated checks passed. First-time player observation, multi-night balance and low-end profiling remain open. |
| M5–M6. Rehabilitation and distinct departments | Planned | Existing rehabilitation decisions, career tracks, staff, ranks, projects and debt remain. Full physical rehab, dedicated specialty rooms, new staff roles and a long-term patient history are future work. |

## Decisions and boundaries

- Retired Night Cart from the executable and the active design. Retained the original research and applied it to physical transfer between procedures, choosing whom to admit, patient continuity, visible purchases and situational teaching. [archive/night-cart/original-design.md](archive/night-cart/original-design.md) holds the prior proposal. [implementation.patch](archive/night-cart/implementation.patch) includes the prior source, tests and progress report. Restore only in a separate clean checkout of `73b0eca`. The previous Windows ZIP remains separate. No runtime mode switch or new dependency was added.
- Chose two specialist services on the existing OP floor first. Their affordances can be tested using the established physics and layout. They reuse case profiles with new mechanics. Existing clinics with the matching upgrades qualify immediately. Separate room layouts need their own playable purpose. No playable content depends on accepting noir jobs.
- A clean case means correct treatment, no referral to the senior doctor and at least 70 stability. A return also requires at least 70 satisfaction, hands-on station completion and a regular invoice. Only the first eligible bill each night books one visit. It replaces the alternative record for one night, occupies a normal slot if selected and cannot schedule itself. The saved previous procedure determines the new complaint and blue or violet result. This is intentionally a small history.
- The current medical procedures are fictional game rules. Confirmations remain for replacing saves and consequential story actions. The release keeps Cargo's existing package version and file names to preserve the build and update path.

## Architecture and files

| Area | Changes |
| --- | --- |
| `src/main.rs`, `src/night.rs` | Complications title and career letter, medical startup and a Windows smoke path through the first real career file. |
| `src/clinic.rs`, `src/ward.rs` | New clinical rules module for availability, fee, exam expense and past treatment. Reception draws and hit-tests the same cards. Files 0–2 are the scheduled set, 3 is the alternative or return, 4 is Echo and 5 is surgical. |
| `src/game.rs`, `src/story.rs` | Admission rotates the selected file into the next treatment slot. The file determines procedural randomness and identity. The case counter owns capacity. Setup and event handling transfer survey sites, shields, splint pose and losses. Invoice previews run on a copy. Settlement commits the visit, rewards, standing and night results. |
| `src/career.rs` | KLEMM-7 adds a six-value permutation and current and next visit codes after project fields and before the optional story. Zero means no visit. Nonzero codes combine the person with a stable treatment index in `Visit::HISTORY`. Older versions 1–6 load with defaults. Keep the current patient count and history order stable or migrate the encoding before extending them. |
| `src/table.rs`, `src/instruments.rs`, `src/theatre.rs` | Preserve 120 Hz Rapier. Actual pin locations, piece mass, spring suction, moving signal, pack capacity, table cues and action demonstrations. Existing sound events provide feedback including a rising clasp sequence. |
| `src/coach.rs`, `src/options.rs`, `src/rooms.rs`, `src/view.rs` | Live gestures and H help, equipment in the room, file comparisons, diagnosis choices, treatment status, station invitation, receipt and follow-up navigation. |
| `src/tests.rs`, `README.md`, `Spiel/Spielanleitung.txt`, `docs/CODE_MAP.md` | Regression tests, German player documentation and development navigation. No changes to Cargo.toml, Cargo.lock, the room solver, the station solver or the audio backend. |

## Verification

- `cargo fmt --all -- --check`, `cargo check --locked --quiet --message-format=short --color never` and `git diff --check` passed. Reviewed the focused source changes. The archived patch passed `git apply --check --cached --whitespace=nowarn archive/night-cart/implementation.patch` against the original index.
- `cargo test --locked --quiet` passed **46 tests, 0 failures**. Coverage includes real fixed-step mouse trajectories, two reading routes, both primary closure choices, actual release into suction with no early credit, a dropped piece with and without Mia, a complete three-case shift, VIP reordering, next-night patient identity and complaint, a paid-case lock, malformed roster rejection, older save migration and ten funded nights without contracts. An old campaign test assumed an automatic jump to the OP. Updated it to verify the new reception route and the specific returning patient before entering the OP.
- Reviewed the generated frames under `target/screens` including title, office, admissions, referrals, investigation, closure, suction, bill and build screens. Corrected overlapping captions and free examination labels. The frame outputs are regenerated by `render_and_check_click_targets`.
- `cargo build --release --locked` passed on Windows. The optimized exe and the copy extracted from the distribution both exited 0 with `--smoke-test`. It opens Bevy, checks settings and practice, enters a new career without accessing the player's save, picks a reception card with the live hit test and captures the examination texture at `target/window.png`. Verified matching SHA-256 for the packaged exe, local game and release output. The ZIP also contains the runtime DLL, German instructions and licenses.

## Limitations and next session

No known launch or progression blocker remains in the exercised paths. Automated trajectories establish reachability. They cannot establish enjoyment, readability for a new player, audio quality or frame pacing. The smoke image is the submitted texture, not a GPU readback. The existing checkpoint design reopens an interrupted case at the desk and restores paid premiums, without restoring live physics. A paid case must be finished before choosing another patient. Older executables cannot read KLEMM-7. Keep a copy of the old save before switching back.

1. Begin with M4. Watch a first-time player open a file from the desk, compare expected spend, find the probe's active end, try a short reading, release a fragment and recover it. Check whether they can explain the change of closure and the follow-up offer. Repeat with sound muted and guides disabled. Fix the specific failed cues first.
2. Run three matched-seed career paths through at least three shifts. Compare early Depot, early workshop and saving for staff. Track cash after rent, time per case, chosen versus skipped referrals, actual losses, repeat bookings and satisfaction. Tune the risk and fee tradeoff if one purchase dominates. Verify DirectX 12 frame times and pointer latency on an integrated GPU during throwing, suction and station stacking.
3. Once those checks pass, implement one M5 rehabilitation interaction in `station.rs` and `game.rs`. Let the fitted splint affect a balancing task, with existing ward service as the alternative. Feed the outcome into the return visit, explain the difference on the invoice and test both paths and their reloads. Add a save migration if the stored result expands.
4. Only then prototype a dedicated room and one assignable staff responsibility. Update this document and the code map with the accepted changes.
