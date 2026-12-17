# St. Klemm code map

Single binary, flat modules. See [AGENTS.md](../AGENTS.md) for workflow and [README.md](../README.md) for play and packaging. Cargo.lock resolves Bevy 0.20.1, bevy_rapier3d 0.37.0 and rapier3d 0.36.1.

## Follow a frame

- `src/main.rs` creates the texture in `setup`. Update runs `play → beeps → smoke_test` in order. Windows defaults to DX12 for the UHD 620. `src/sound.rs` turns `Cue` into a finite `Voice`.
- `src/view.rs` shares `actions` and `layout` between drawing and `hit`. `play` maps window input into the 640×360 `src/pixel.rs` Canvas. Only the close-up uses `world_cursor` to undo the drawing offset `SHIFT`. Table tests already use local coordinates.
- `src/game.rs` owns `Game` and `Page`. Buttons and keys dispatch through `choose`. `tick` routes `Hand` to `play_room`, the current table or `Counter::update` and consumes events. Tutorial suspends the live game. Pause, settings and help stop treatment time.

## Change a system

- **Cases and money** — `src/shift.rs` provides `draw` and `queue`. In `src/game.rs` follow `identity`, `leg`, `variant`, `goal_id`, `room_seed` and `setup`. Keep layouts consistent across tasks for one patient. `charges` and `invoice` power preview and `settle`. `src/career.rs` posts wages and inspections in `finish_day` and reads KLEMM-1/2/3 checkpoints. New saves use KLEMM-3. Seed zero preserves legacy and practice layouts. `src/options.rs` handles separate `Prefs`, settings and the animated help sheet.
- **Treatment** — `src/table.rs` owns `Task`, `Hand`, `Table::step`, `drive`, `resistance` and `Event`. Keep `center`, `stop_sites`, `priority` and hit tolerances shared with `src/coach.rs` (`current`, `lens`), `src/theatre.rs` and `src/instruments.rs` (syringe, cooling and X-ray).
- **Aftercare and stock** — `src/station.rs` uses `Scene::station` for the active counter. `Counter::ready` requires released, settled items. `src/view.rs` draws `bill` and `ledger` from the same career data.
- **Rooms** — `src/room.rs` owns `Kind`, support surfaces, `Scene::decorated`, `update` and impact damage. `src/ward.rs` draws reception. `src/rooms.rs` draws the study and OP, then `loose` calls `src/props.rs` for rotated sprites. Both physics systems step their own Rapier PhysicsWorld at 120 Hz, 32 art pixels per unit. Gravity acts in rooms only.

## Validate from the repository root

- `cargo fmt --all -- --check` and `cargo check --locked --quiet --message-format=short --color never`
- `cargo test --locked` or append a test name. In `src/tests.rs`, `move_hand`, `treat` and `serve` exercise real steps. `render_and_check_click_targets` writes frames under `target/screens`.
- For window or startup changes, `cargo run --locked -- --smoke-test` bypasses the player save and writes the submitted texture to `target/window.png`.
