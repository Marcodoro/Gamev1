# Complications – St. Klemm code map

Single binary, flat modules. See [AGENTS.md](../AGENTS.md) for workflow and [README.md](../README.md) for play and packaging. Cargo.lock resolves Bevy 0.20.1, bevy_rapier3d 0.37.0 and rapier3d 0.36.1.

## Follow a frame

- `src/main.rs` creates the texture in `setup`. The save and preferences load through `Game::launch` on a worker while `view::loading` renders. Update runs `play → beeps → smoke_test` in order. Windows defaults to DX12 for the UHD 620. `src/sound.rs` turns `Cue` into a finite `Voice`.
- `src/view.rs` shares `actions` and `layout` between drawing and `hit`. `play` maps window input into the 640×360 `src/pixel.rs` Canvas. Only the close-up uses `world_cursor` to undo the drawing offset `SHIFT`. Table tests already use local coordinates.
- `src/game.rs` owns `Game` and `Page`. Buttons and keys dispatch through `choose`. `escape` closes one layer, parks in-flight cases and pauses only at Desk. `tick` routes `Hand` to `play_room`, the current table or `Counter::update` and consumes events. Tutorial suspends the live game. Pause, settings and help stop treatment time.

## Change a system

- **Admission** — `src/shift.rs` draws the core queue. `src/clinic.rs` owns eligibility, pricing, referral slots and return booking. `src/ward.rs` shares file hit regions with `view::hit`. Lobby choices 11–16 rotate one file into the current slot before admission. Use `Game::file` for clinical generation and VIP status, `identity` for the portrait, `c.cases` for capacity. Contract targets follow the file.
- **Cases and money** — In `src/game.rs` follow `queue_id`, `leg`, `variant`, `goal_id`, `room_seed` and `setup`. `charges` and `invoice` power preview and `settle`. `src/career.rs` handles ranks, `offer`, `premium`, `finish_day` and `next_day`. KLEMM-7 adds the six-file permutation and two visit codes (person plus previous treatment) before the story fields, and reads versions 1–6. Paid bits lock reselection and prevent paying twice. Seed zero preserves legacy and practice layouts. `src/options.rs` handles separate `Prefs`, settings and the animated help sheet.
- **Clinical handoffs** — `Game::tick` records survey sites, drops, protection and learned tools. `Game::setup` transfers sites into cooling and calls `Table::seat_splint` before replacing Align. Extraction resolves suction in `Table::resistance` and `step`. Keep `coach::current`, the moving pointer in `theatre`, H and the task rules in sync.
- **Progression** — `src/progress.rs` owns the rotating two-case goals, stars, project gates, repayment cap and six previous net balances. `Game::invoice` credits the second qualifying case. Store the closed net in `next_day` after any extra payments. `Page::Projects` is available only at the desk.
- **Career mode** — `src/story.rs` stores the optional debt and contracts. `target` and `identity` drive both portraits and the queue. `invoice` applies `fulfill` on a copy. Only `settle` commits, checks `ending` and closes the accounts once after three cases. `src/night.rs` draws the title, letter, PC and ending.
- **Treatment** — `src/table.rs` owns `Task`, `Hand`, `Table::step`, `drive`, `resistance` and `Event`. `is_film` gates the X-ray and `special` routes probe results. `Task::Seal` uses `seam` for the elastic fasteners. Keep `center`, `stop_sites`, `priority` and hit tolerances shared with `src/coach.rs` (`current`, `lens`), `src/theatre.rs` and `src/instruments.rs` (syringe, cooling and X-ray).
- **Aftercare and stock** — `src/station.rs` uses `Scene::station` for the active counter. `Counter::ready` checks released items immediately. `src/view.rs` draws `bill` and `ledger` from the same career data.
- **Rooms** — `src/room.rs` owns `Kind`, support surfaces, `Scene::decorated`, `update` and impact damage. `src/ward.rs` draws reception. `src/rooms.rs` draws the study and OP, then `loose` calls `src/props.rs` for rotated sprites. Both physics systems step their own Rapier PhysicsWorld at 120 Hz, 32 art pixels per unit. Gravity acts in rooms only. `Kind::handling` sets grip, bounce and damping. Keep `surfaces` in sync with shelf art. Held OP tools clear their neighbours. Reset the OP scene after scans and discharge.

## Validate from the repository root

- `cargo fmt --all -- --check` and `cargo check --locked --quiet --message-format=short --color never`
- `cargo test --locked` or append a test name. In `src/tests.rs`, `move_hand`, `treat` and `serve` exercise real steps. `render_and_check_click_targets` writes frames under `target/screens`.
- For window or startup changes, `cargo run --locked -- --smoke-test` bypasses the player save, visits settings and practice, starts a career, selects a file through `view::hit` and captures the probe texture at `target/window.png`.
