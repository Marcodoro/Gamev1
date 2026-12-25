# Minor Complications — Basic Clinic Layout & First-Person Bible (Stage 3A Spec)

> Purpose: Exact spatial, visual, lighting, interaction, and physics blueprint for the walkable first-person clinic. Future AIs MUST read this alongside `LOW_POLY_ART_BIBLE.md`, `STYLE_CONTRACT.md`, and `UI_DESIGN_PRINCIPLES.md` and verify their implementation against every rule below.

---

## 1. Core Spatial Rule: "Compact, Grimy, 3-Second Desire Path"
- **No Empty Corridors, No Barren Grayboxes:** Keep the clinic tight, dense, and immediately readable inside a **single ~`8.5m × 6.5m × 3.0m` footprint** (or tightly equivalent proportions).
- **Walkway Clearance Rule:** With a `0.35m` radius FPS player capsule, every doorway/archway must be **at least `1.6m` wide**, and every walkway around desks/benches must have **at least `1.2m` clearance** so the player never snags or feels trapped.
- **Immediate Sightline Framing:** On spawning inside Reception, looking forward should show:
  1. The **Waiting Patient** in your immediate zone,
  2. The **Supply / Ledger Corner** right along the path, and
  3. A **framed open archway into the OP Bay** where the surgical table and dimmed X-ray lightbox are visibly waiting.

---

## 2. The 3 Clinic Zones (Exact Functional Layout)

### Zone 1 — Front Reception & Waiting Area (South / Entry Side)
- **Architectural Cues:**
  - Locked/frosted street entry door with matte `"CLINIC"` / hours plate + dirty doormat separating street threshold from clinic tiles.
  - Front reception counter desk (`~1.0m` tall) with a small partition frame/lip, crooked clipboards, and corner waste bin.
  - Low-poly waiting bench/chair positioned cleanly facing the room (**zero clipping into walls or counter**).
- **Active Gameplay Elements:**
  - **Scheduled Patient Spawn Anchor:** The currently queued `PatientArchetype` spawns physically seated/standing here using their Stage 2 silhouette, oversized props, and idle posture motion (`NervousLean` tremble, `HeavySlouch` droop, etc.).
  - **Stage 3B Reserved Anchor:** Reserve a clear standing spot right in front of the reception counter (`walkin_anchor`) with `// SCALABILITY (Stage 3B)` comments for future Walk-In Drug Seekers & Undercover Officers.

### Zone 2 — Supply & Ledger Corner (Mid-Room Desire-Path Pit Stop)
- **Architectural Cues:**
  - Wall-mounted shelf rack + backroom side desk placed directly along the path between Reception and the OP Archway.
  - Wall notice board (`RENT DUE` / faded clinic license frame) + exposed ceiling pipe/conduit runs linking into the OP bay.
- **Physicalized Upgrade Props (Driven from `ClinicState.owned_upgrades`):**
  Every upgrade bought at End-of-Day visibly transforms this corner / OP bay:
  1. `"bulk_sutures"` -> Stacked sealed suture crates / cardboard supply boxes on the shelf.
  2. `"coagulant_tray"` -> Matte medical cooler / clamped tray canister beside the OP cart.
  3. `"precision_lamp"` -> Upgraded articulated surgical overhead lamp fixture casting clean non-shadow fill onto the OP bay.
  4. `"shredder_retainer"` -> Heavy matte cross-cut paper shredder + loose shredded strips basket sitting right next to the Ledger desk.
- **Interactables:**
  - **Ledger / Desk Clipboard (`ClinicLedger`):** `[E]` opens a compact `#0E1314` clinic status/rent/upgrade overview overlay (`Esc` closes cleanly).
  - **Supply Shelf (`SupplyShelf`):** `[E]` displays current supply status / `"STOCK ACCESS — STAGE 3B"` placeholder hook ready for `stock-pricing`.
- **Stage 3B Reserved Anchor:** Leave a clean `stock_shelf_anchor` on the shelf rack for physical drug bottles/pill boxes.

### Zone 3 — Exam / OP Bay (North / Partitioned Surgical Side)
- **Architectural Cues:**
  - Partition wall with a wide **`1.6m–2.0m` open archway** (subtle frame trim, distinct darker/cleaner floor zone tile compared to Reception).
  - Inside: existing surgical OP table, rolling instrument tray, X-ray wall lightbox, and wall surgical cabinet.
- **Interactables:**
  - **Exam / OP Table (`ExamineOrOperatePatient`):** `[E]` enters the existing surgical/X-ray pipeline cleanly (or interacting directly with the waiting patient / OP bay depending on step—must feel unmistakable!).
  - **Post-Surgery Return:** After signing a patient's report (when day is not yet complete), return the player cleanly into `FirstPersonRoam` near the OP bay / desk ready for the next patient (and after Patient #3, enter `EndOfDayOverview` cleanly in `UiOverlay`).

---

## 3. Anti-Graybox Visual & Lighting Rules (Low-Poly, Zero Slop)
Strictly obey `LOW_POLY_ART_BIBLE.md` and `STYLE_CONTRACT.md`:
- **Never render flat unframed single-color boxes:** Break up wall/floor flatness with low-poly baseboards, archway frame trim, distinct zone floor bands, ceiling joists/pipes, and believable clutter (bins, stacked boxes, desk clipboards).
- **Lighting Budget (NO Extra Shadow-Casting Lights):**
  - Keep existing directional/shadow budget untouched.
  - Differentiate zones using matte surface contrast + restrained unlit emissive accents (e.g., muted X-ray viewer glow, dim overhead tube strip, subtle street-door frosted slit) + at most lightweight non-shadow-casting fill if allowed by `STYLE_CONTRACT.md` — **zero neon, zero bloom/glow slop**.

---

## 4. First-Person Controller & `CameraControlMode` Engineering Contract
1. **Controller Physics (`bevy_rapier3d`):**
   - `KinematicCharacterController` + `Collider::capsule_y` (`radius ~0.35m`, player height `~1.8m`, camera eye height `~1.65m`). Never use a dynamic tumbling rigidbody for FPS walking.
   - Smooth `WASD` planar movement relative to body yaw (`~4.0–4.5 m/s`), gentle `Shift` brisk walk (`~6.0 m/s`), clean wall sliding, zero snagging on props.
2. **Camera Rig & Motion Feel:**
   - Body yaw + clamped child pitch (`-78°..+78°`), comfortable FPS FOV (`~68°–72°`).
   - Gentle sinusoidal head-bob **only when horizontally moving** (`0.0` offset when idle, disabled completely in `StationLocked` / `UiOverlay`).
3. **Centralized `CameraControlMode` & Cursor Lock Hygiene:**
   - `FirstPersonRoam`: Cursor locked & hidden (`CursorGrabMode::Locked`), FPS movement/look + reticle `[E]` active.
   - `StationLocked` (`Exam` / `OP`): Cursor unlocked & visible, FPS movement/look paused, surgical/X-ray camera active with zero interference to scalpel/forceps/suture picking.
   - `UiOverlay` (`EndOfDayOverview`, `GameOver`, `LedgerOverlay`, `F9` Dev Mode, `Esc` Pause): Cursor unlocked & visible, FPS movement/look paused.
   - **First-Frame Delta Guard:** Whenever entering `FirstPersonRoam`, ignore/flush the first mouse-motion frame so stale cursor delta never snaps the camera 180°.
4. **Center-Reticle `[E]` Interactables:**
   - O(1) lightweight check within `~2.8m` reach and comfortable view cone.
   - Crisp matte `#0E1314` center dot + concise prompt (`[E] EXAMINE PATIENT`, `[E] ENTER OP`, `[E] CLINIC LEDGER`, `[E] SUPPLY SHELF`).
   - **`F9` Dev Bypass:** Pressing `F9` unlocks cursor immediately from any mode; `"Jump to OP"` still warps straight into surgery without forcing walking.

---

## 5. Mandatory AI Self-Audit Checklist (Before Reporting Done)
1. Can the player walk seamlessly from Reception -> Supply Corner -> OP Bay with zero stuck spots or narrow doorways?
2. Are zero meshes floating, sunken into the floor, or Z-fighting?
3. Are all 4 `ClinicUpgradeSpec` props visibly mounted/placed cleanly without overlapping walls or walkways?
4. Does the waiting patient render cleanly with Stage 2 silhouettes/idle motion without clipping the bench/desk?
5. Do `Esc`, `F9`, `Exam`, `OP`, `DayOverview`, and `GameOver` all unlock the cursor reliably and restore cleanly without a 180° camera snap?

## 6. Stage 3A build coordinates and ownership

Use metres, +Y up, with north along −Z. The interior spans X ±4.25, Z ±3.25 and Y 0–3. Spawn at (0, 0, 2.68) facing the open arch with the eyes about 1.65 m above the tiles. The straight return route runs along X 0. Keep a 1.2 m aisle in front of every bank of furniture. Route the 0.35 m capsule through the centre with at least 0.875 m to either jamb.

| Zone | X / Z bounds | Fit and supports |
|---|---|---|
| Reception | −4.25…1.10 / 0.16…3.25 | Bench along the partition, seat height 0.432, three silhouettes facing +Z. Counter on south wall, bin on its outer end. Street door centred on X 0. |
| Supply and Ledger | 1.10…4.25 / 0.16…3.25 | Rack and desk face +Z. Stock shelf at Y 1.30, sealed thread cartons on the Y 1.68 shelf. Shredder against the right end. |
| Exam / OP | −4.25…4.25 / −3.25…0 | Partition at Z 0…0.16. Finished opening X ±0.96, height 2.35. Table centred at (0, 0.91, −2.69) with film above, cart and cooler to the west, cabinet east. Hang the optional lamp clear of head height. |

The low-poly walkable room belongs to the ClinicHub root. The matching treatment station retains its authored close-up environment. Use the existing single world camera and separate HUD camera. Furniture bounds in `clinic_world.rs` drive solid dimensions and prop placement. Keep optional floor obstacles out of the broad phase until purchased. Maintain one shadow source and transfer the existing fill budget between rooms.

Run manual gravity, autostep, floor snap and wall slide through Rapier. Use actual horizontal displacement for bob. Discard stale motion on entry or refocus. Never lock an unfocused window. Esc pauses walking or dismisses the ledger. F9 takes priority over both. Keep mouse picking and all tool bindings in the fixed stations.

Stage 3B can extend the existing anchor and interaction data. Keep local look, cursor and overlays out of admissions and invoices. Check [FPS clinic progress](FPS_CLINIC_PROGRESS.md) for anchors, measured bounds and verification.
