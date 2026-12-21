# Minor Complications

A dry, darkly funny, low-poly 3D hospital management & clinic simulator built with **Rust**, **Bevy 0.20.1**, and **bevy_rapier3d 0.37**.

Run a broke clinic on razor-thin margins: examine absurdly proportioned patients, buy proper gear or cut corners with cheap/sketchy alternatives, and transfer them into the OR—with your clinic's finances, `KlemmOS`, and storage sitting underneath.

> **Status:** Early playable 3D prototype (`v0.x`). The older 2D build (*St. Klemm*) is still inside the repo as a legacy backend and debug view (`F7`).

---

## Visual & Design Direction

- **Rendering:** Low-poly matte scenes rendered to a `270px`-tall nearest-neighbor offscreen target.
- **UI:** Stark utilitarian "anti-slop" layout — flat matte dark surfaces, `0px` corners, surgical teal (`#2A695B`) for active/proper states, amber (`#C98B32`) for warnings/risk/shortcuts.
- **Comedy:** Deadpan clinical presentation contrasted with ridiculous deterministic mannequin proportions and unreliable cheap tools.
- **Assets:** Code-generated UI/sounds/displays plus hot-swappable `.glb` hooks (`op_table.glb`, upcoming `office.glb` / `exam.glb`).

---

## Running Locally

```powershell
# Run dev build
cargo run

# Offline / locked (using existing Cargo cache)
cargo run --offline --locked

# Quick type check
cargo check -q --message-format=short

# Run tests
cargo test --offline --locked

# Release build
cargo build --release --locked

# Headless/window smoke test (legacy 2D test hook)
cargo run --offline --locked -- --smoke-test
```

Windows defaults to DirectX 12; set `WGPU_BACKEND` to override.

> **Note on `Spiel/`:** Any bundled Windows release (`St-Klemm.exe` / `St-Klemm-Complications-KlinikPC-Windows-x64.zip`) reflects the older 2D prototype build. Run from source (`cargo run`) for the current 3D version.

---

## Current Features (3D Prototype)

### Main Menu & Rooms
- **Direct-boot Main Menu** over the live 3D OP overview: `OFFICE ROOM`, `OP ROOM`, and `SETTINGS` (working window/audio controls).
- **Office Hub** (`src/op3d/office.rs`): Placeholder hub (swap-ready for `office.glb`) wired to:
  - **PC** → opens the 2D `KlemmOS` (emails, bills, ledger, supply orders)
  - **Storage** → links to clinic inventory (`src/stock.rs`)
  - **Exam Room** / **OP Room** doors
- **Diagnostic / Exam Room** (`src/op3d/exam.rs`): Exam table with RNG mannequin, rolling swivel stool, diagnostic tray, live vitals monitor + digi-scope corner HUD (`TMP`, `SND`, `PSI`, `ARC` across `ARM` / `SHL` / `TOR`), and a manual diagnosis clipboard that transfers straight into the OP — **even if you guess wrong or skip testing**.
- **OP Room** (`src/op3d/scene.rs`, `src/op3d/cases.rs`): Swap-ready `op_table.glb`, prep table with `ORDER` tray, `X-RAY` lightbox, dual-monitor cart, and rolling swivel stool.

### Procedural RNG Patients (`src/op3d/patient.rs`)
- Deterministic seed-based mannequin generator (`PatientAppearance`) with weighted body quirks: `Standard`, `BobbleHead`, `BigArms`, `LongLegs`, `TinyHead`, `BarrelTorso`, `Lanky`, and `OneBuffArm`.
- Non-distorting pivot hierarchy with dynamically scaled `TreatmentZone` sockets (`Forearm`, `Shoulder`, `Torso`).
- Skin tone, hair style/color, gown color, and accessory pools plus `persistent_marks` hooks for future returning patients.

### Tools (Proper vs. Cheap / Sketchy)

**Exam Room** (`src/op3d/exam.rs`)

| Check | Proper | Cheap / Sketchy | Behavior Difference |
| --- | --- | --- | --- |
| Temp / Heat | `IR SCANNER` | `ANALOG STRIP` | Instant crisp readout vs. slow drifting bar |
| Listening | `DIGI-SCOPE` | `ACOUSTIC TUBE` | Clean waveform vs. muffled static affected by room noise |
| Cuff / Pressure | `AUTO-CUFF` | `MANUAL DIAL` | Consistent reading vs. skew on unusual arm proportions & bump drift |
| Reflex Tap | `RUBBER HAMMER` | `PLASTIC MALLET` | Predictable joint swing vs. weak/erratic taps (`LongLegs` kick) |

**OP Room** (`src/op3d/tools.rs`, `src/op3d/cases.rs`)

| Task | Proper | Cheap / Sketchy | Price (Proper / Cheap) |
| --- | --- | --- | --- |
| Alignment | `STEEL CLAMP` | `SHOP PLIERS` | `32 €` / `9 €` |
| Seam Seal | `MED-STRIP` | `BARGAIN GLUE` | `18 €` / `4 €` |
| Scan | `ECHO-FILM` | `SHADY FILM` | `38 €` / `6 €` |
| Thermal | `CRYO PACK` | `ICE BAG` | `28 €` / `5 €` |

### Room Physics (`src/op3d/physics.rs`)
- Decoupled Rapier3d upright caster helper (`FloorProp`) for movable rolling props like the OR/Exam swivel stool, with obstacle bumpers and speed-gated roll/bump audio.

---

## Controls (3D Mode)

| Input | Action |
| --- | --- |
| Left Click | Zoom into station, click doors/clipboard, use UI buttons |
| Hold Left Mouse | Grab and drag tools or rolling `FloorProp` stools |
| `Q` / `E` | Rotate held tool |
| `T` | Carry held tool to the patient |
| `R` | Reset rolling stool position |
| `Esc` | Step back (overlay → 3D room → room Overview → Main Menu) |
| `N` | Reroll patient seed (debug) |
| `F7` | Toggle classic 2D *St. Klemm* view (dev fallback) |

---

## Project Structure

### Key Documentation
- `AGENTS.md` — Agent/contributor instructions
- `docs/STYLE_CONTRACT.md` — Visual, palette, spacing, and anti-slop UI rules
- `docs/CODE_MAP.md` — Codebase overview
- `docs/OP3D_PROGRESS.md` — Current 3D prototype handover & status

### 3D Prototype (`src/op3d/`)
- `mod.rs` — 3D plugin setup, boot flow, room switching
- `rooms.rs` — `Room3d` registry and station bounds
- `camera.rs` — Locked station camera presets & transitions
- `office.rs` — 3D Office hub & `KlemmOS` / `Storage` / door hooks
- `exam.rs` — Diagnostic room, 4 diagnostic tool pairs, clue table & clipboard
- `scene.rs` — OP room layout & `.glb` loading hooks
- `cases.rs` — OP cases, X-Ray lightbox & Monitor Cart displays
- `patient.rs` — Deterministic RNG mannequin builder & dynamic sockets
- `tools.rs` — OP tool definitions, tray orders & interactions
- `physics.rs` — Rapier3d tool handling & `FloorProp` caster helper
- `ui.rs` — Main Menu, Settings, breadcrumbs, keycap chips & HUD

### Core / Legacy 2D Systems (`src/`)
- Shared clinic & career logic still powering `KlemmOS`, economy, stock, and saves: `career.rs`, `clinic.rs`, `stock.rs`, `pc.rs`, `sound.rs`, `game.rs`, `shift.rs`, `story.rs`, `progress.rs`.
- Legacy 2D room/table/pixel modules (`pixel.rs`, `ward.rs`, `theatre.rs`, `view.rs`, `room.rs`, `rooms.rs`, `props.rs`, `table.rs`, `station.rs`, `storeroom.rs`, `instruments.rs`, `coach.rs`, `options.rs`, `night.rs`, `tests.rs`) remain accessible via `F7`.
- Saves & settings are stored locally in `st-klemm.sav` and `st-klemm.cfg` next to the executable (with dev builds keeping separate data under `target/debug`).

---

## Roadmap (WIP)

- [ ] Fix intermittent room light drop-offs & upgrade matte shading/contrast across all rooms
- [ ] Overhaul X-Ray lightbox, Exam Monitor, and OP Dual-Monitor graphics to match the digi-scope HUD
- [ ] Anchored scroll-wheel surgical zoom & close-up precision controls
- [ ] Scalable `SurfaceMark` / optional stylized trauma FX (`GoreLevel`)
- [ ] Gameplay overhaul: patient chart (age, insurance, VIP), short interview (`Anamnese`), waiting room queue, bills & external suspicion, shady billing (unnecessary scans, placebo, rehab kickbacks, over-60 joint swaps)
- [ ] Replace placeholder "paper strip" surgical tasks with physical, tactile mechanical procedures
- [ ] Swap in final `office.glb` / `exam.glb` models
- [ ] Full consequence loop (`A+`–`F` result clipboard, returning patients, fines) & legacy 2D OP cleanup
