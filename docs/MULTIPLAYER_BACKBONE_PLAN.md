# Minor Complications | Multiplayer Backbone Plan

**Status:** Draft for owner review · **Target milestone:** Co-op architecture & UDP prototype  
**Baseline:** `v0.9.12.4` (Stage 3B Step 1 · Rust / Bevy `0.20.1` / `bevy_rapier3d 0.37.0`)

This document defines the minimum architectural sequence to make **Minor Complications** multiplayer-capable early—starting with raw UDP loopback for fast local iteration, then layering Steamworks (`AppID 480`) on top later.

> **Rule for Codex / AI agents:** Never execute multiple steps in one pass. Read `AGENTS.md`, `START_HERE.md`, `docs/CODE_MAP.md`, and the newest section of `docs/FPS_CLINIC_PROGRESS.md` first. Check `git status --short` and audit the live Rust structs before proposing changes. Do not skip **Step 0**.

---

## Step 0 — Owner Design Lock (Must Be Filled Before Coding)

Do not guess these in code. Owner must lock these four decisions before Step 1 begins:

1. **Player count:** `2` players (or `2–4` players).
2. **Station concurrency rule (critical):**
   - *Option A (Exclusive lock):* Only 1 player can occupy Exam or OP at a time (`StationLocked`). Other players see that player's body at the table, handle Reception/admissions, carry/prep crates (`SED-X`, `COAG-V`), use the Office PC, or manage patients.
   - *Option B (Shared OP):* A second player can assist at the active OP table (e.g., hand tools, suction/clamp, prep supplies) while the primary operator cuts/extracts.
   - *Owner choice:* `[FILL IN: Option A or Option B]`
3. **Shift & economy authority:**
   - Is clinic cash, heat, rent, and upgrade ownership **shared clinic state** (recommended), and can **only the Host** or **any player** click `SIGN` / `NEXT DAY`?
   - *Owner choice:* `[FILL IN: Host-only / Ready-check / Any player]`
4. **Co-op failure / disconnect rule:**
   - If a Client drops mid-shift while holding a `CarryableProp` or occupying a station, does the Server immediately release the grip (`Dynamic` physics) and unlock the station? (Default recommended: **Yes**.)

---

## Technical Direction (Why This Stack)

- **Topology:** **Host-authoritative Listen Server.** One player runs Host (Server + local Client in one process); other players connect as Clients. No dedicated server required.
- **Simulation authority:** Host runs `ClinicState`, patient progression, `ProcedureSummary` billing, `hospital_doors.rs`, and the 90 Hz `bevy_rapier3d` world (`carry_physics.rs`). Clients send intents/inputs and render replicated/interpolated state.
- **Transport strategy — UDP first, Steam second:**
  - **Step 2–3 use raw UDP (`127.0.0.1`)** so two instances can run and be tested on one PC in seconds.
  - **Step 4 adds Steamworks (`AppID 480` / Spacewar)** via `steam_appid.txt` for internet friend testing without paying Steam Direct up front.
- **Candidate crates for Bevy `0.20.1`:**
  - Prefer **`bevy_replicon` (`~0.45`) + `bevy_replicon_renet2` (`~0.21`)** (native UDP out of the box, optional `steam` / `renet2_steam` transport later, compatible with keeping `bevy_rapier3d 0.37.0` on the host without forcing an Avian physics rewrite).
  - *Verify exact crate versions and feature flags against `Cargo.toml`, `Cargo.lock`, and Bevy `0.20.1` before adding dependencies in Step 2.*

### Non-Goals During Steps 1–3
- No Steamworks SDK, `steam_appid.txt`, or lobby UI until Step 4.
- No client-side Rapier rollback prediction (`carry_physics.rs` stays server-authoritative with client smoothing).
- No co-op voice chat, character creator, or new Stage 3B Step 2 / Stage 4 gameplay content.
- No changes to the five core boundaries in `START_HERE.md` (*One anatomy*, *Data before special cases*, *Interrupt and resume*, *One bill*, *One world, distinct authorities*).

---

## Step 1 — Decouple Singleplayer Doctor vs. World (No Netcode Yet)

**Goal:** Refactor `src/op3d/` so "a doctor in the clinic" is a spawned player entity with an ID, rather than implicit global singleton resources—while keeping singleplayer 100% playable and passing all existing tests.

### Audit Targets Before Editing
Inspect the actual ownership and schedules in:
- `src/op3d/mod.rs` (`Mode`, `Rig`, `Workspace`, `switch`, `interact`, `cache_view`)
- `src/op3d/movement.rs`, `src/op3d/clinic_fps.rs`, `src/op3d/doctor_body.rs`
- `src/op3d/carry.rs`, `src/op3d/carry_physics.rs` (`CarrySocket` ownership)
- `src/op3d/camera.rs`, `src/op3d/ui.rs`, `src/op3d/dev.rs`
- `src/op3d/clinic_hub.rs` (`ClinicState`, station locking, signing guards)
- `src/career.rs`, `src/economy.rs`

### Concrete Work
1. Introduce a `PlayerId` / `DoctorPlayer` entity component (`LocalPlayer` marker for the local camera/HUD owner) instead of assuming one global doctor transform and grip.
2. Bind `CarrySocket` and held-crate references per `DoctorPlayer` entity instead of a single global socket.
3. Explicitly separate:
   - **Shared World Authority State** (patients, doors, crate physics, clinic cash, heat, upgrades, station occupancy `Option<PlayerId>`).
   - **Local Client Presentation State** (`FirstPersonRoam` / `StationLocked` / `UiOverlay`, cursor lock, `OpCamera`, local HUD prompts, F9 dev menu).
4. Ensure `StationLocked` tracks which `PlayerId` holds a station (`Exam`, `OP`, `OfficePC`) so two doctors cannot occupy the same exclusive console simultaneously (adjust per Step 0 decision).
5. Preserve `F9`, `Shift+F9`, `F6`, practice mode isolation, and existing save paths.

### Acceptance Criteria (Step 1)
- Singleplayer boot, New Game, Continue, Reception admission, Exam, full OP procedure, signing, day rollover, and box carrying/racking behave identically to `v0.9.12.4`.
- No double-billing, phantom `OpCamera` raycasts, or stale mouse delta on station exit.
- `cargo check --locked`, `cargo test --locked op3d::`, and `cargo test --locked` match or beat the baseline (`177/177` in `op3d::`; known legacy failures in `src/tests.rs` left untouched unless scoped).

---

## Step 2 — Minimal UDP Loopback (`127.0.0.1`) Walk & Crate Toss

**Goal:** Launch two local windows (`--host` and `--join 127.0.0.1`) over UDP. Two doctors walk around the clinic, open doors, see each other's bodies/gloves, and toss a `SED-X` box back and forth.

### Concrete Work
1. Add `bevy_replicon` + `bevy_replicon_renet2` (UDP transport) behind clean launch flags or a minimal title-screen Host/Join toggle (`Singleplayer`, `Host UDP`, `Join 127.0.0.1`). Keep Singleplayer launching cleanly via Host-only / offline mode.
2. Replicate `DoctorPlayer` spawn/despawn, world position, look yaw/pitch, crouch stance, and visible remote doctor silhouette (`doctor_body.rs` / glove rig — hidden for `LocalPlayer` first-person view, visible for remote players).
3. Replicate `hospital_doors.rs` open/close state via server authority (`E` sends door toggle intent to server).
4. Replicate `CarryableProp` transforms and grip state (`F` grab/drop, `RMB` toss send intents to host; host runs 90 Hz Rapier `carry_physics.rs` and replicates positions/rotations; clients interpolate).
5. Handle client disconnect cleanly: drop any held `CarryableProp` back to Dynamic physics, clear station occupancy, despawn remote avatar.

### Acceptance Criteria (Step 2)
- Host + Client running simultaneously on `127.0.0.1` in two windows.
- Both players see each other smoothly walk through Reception, Office, Delivery pad, and `STAFF ONLY` annex.
- Host or Client can grab a crate, toss it through a doorway, and rack it (`ShelfSlot`), with both screens agreeing on where the box landed.
- Client disconnecting while holding a crate leaves the crate physical and usable for the Host (no stuck lock).
- Dedicated offline singleplayer still works without opening network sockets if configured as offline/local host.

---

## Step 3 — Network One Full Co-op Shift (Admission -> OP -> Settlement)

**Goal:** Two players complete a full 3-patient day together over UDP with zero double-billing, zero desynced patients, and working day rollover.

### Concrete Work
1. Replicate `ClinicState` summary, active patient list, waiting/admitted/in-OP states, cash, rent, heat, and owned upgrades (`UPGRADES`).
2. Route player actions as validated intents to Host:
   - Admit patient (`E` / Diagnose call next)
   - Claim / release station (`Exam`, `OP`, `OfficePC`)
   - Diagnostic actions (`exam.rs`, radiograph reveal, treatment kit selection, `SEND TO OP`)
   - Surgical actions per Step 0 concurrency rule (tool pick, ink mark, cut, repair, extraction, closure counts, dress)
   - Sign invoice & advance day (`SIGN`, `NEXT DAY`)
3. **One-bill guard over network:** Host enforces idempotent settlement (`ProcedureSummary` -> `resolve_procedure_outcome`) so simultaneous clicks or high-latency retries can never charge/pay twice or underflow heat.
4. Show clear UI feedback when a station is occupied by the other doctor (e.g., `"OP IN USE BY PARTNER"` instead of a silent dead click).

### Acceptance Criteria (Step 3)
- Two clients on `127.0.0.1` complete all 3 signed visits, inspect the day sheet, buy an upgrade on the Office PC (or day sheet), and roll into Day 2 together.
- Host and Client show identical cash, rent, heat, invoice text, and unlocked upgrades.
- Both players spamming `E` on a door or `SIGN` on an invoice produces exactly one state transition and one ledger entry.
- Practice / `F9` debug previews stay strictly isolated or host-gated and cannot corrupt live career ledgers.

---

## Step 4 — Steamworks Transport & Lobby Testing (`AppID 480`)

**Goal:** Replace/augment UDP IP entry with Steam Friend Invites / Lobbies using Valve's free test `AppID 480` (Spacewar), so a real friend can join over the internet.

### Prerequisites (Manual Owner Setup — Not Automated by Codex)
1. Steam desktop client installed, running, and logged in on two separate machines/accounts for real internet playtesting.
2. Place `steam_appid.txt` containing `480` next to the built executable during local/prototype testing (**never ship `480` in a real Steam release**).
3. Verify `Steamworks SDK` redistributable (`steam_api64.dll` on Windows) sits beside the binary.

### Concrete Work
1. Wire `bevy-steamworks` (`~0.17`) + `renet2_steam` (via `bevy_replicon_renet2`'s `steam` feature) alongside the existing UDP transport (keep UDP available via CLI/dev flag for fast same-PC regression testing!).
2. Implement basic Steam Lobby creation, **unique game metadata tag filtering** (critical on polluted `AppID 480`—e.g. `game_id = "minor_complications_proto"`), and Steam Friend Invite / Rich Presence join handling.
3. Verify NAT traversal with a second Steam account over the internet (not just LAN).

### Acceptance Criteria (Step 4)
- Host creates a Steam lobby; a friend on a separate Steam account joins via Steam Invite / Lobby without typing an IP address.
- Lobby search ignores unrelated `AppID 480` lobbies.
- UDP local loopback mode still works via flag for single-PC debugging.

---

## Verification Checklist (Run After Every Step)

```powershell
git status --short
cargo check --locked --quiet --message-format=short --color never
cargo test --locked op3d::
cargo test --locked
cargo build --locked --release
git diff --check