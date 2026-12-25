# Minor Complications — Core Loop & Design Vision (AI Onboarding Guide)

> Purpose: Keep all future development and AI coding passes aligned on what makes **Minor Complications** (`Hospitalv1`) unique, cohesive, and addictive—without drifting into menu bloat, generic cozy hospital tropes, or blind clones of other games.

---

## 1. Game Identity
**Minor Complications** is a **tactile, deadpan, back-alley urgent-care hustle** built in Rust / Bevy / Rapier3d.
- **Tone:** Dry, restrained, slightly sketchy dark comedy (`"2/5 pairs — optimistic"`). Never slapstick ragdoll farce, never sterile cozy hospital tycoon, never neon/edgy gore.
- **Visual Pillar:** Matte `#0E1314`, flat-faceted low-poly, clinical minimalism, non-graphic injuries/vessels. Strictly follow `docs/LOW_POLY_ART_BIBLE.md`, `docs/STYLE_CONTRACT.md`, and `docs/UI_DESIGN_PRINCIPLES.md`.
- **Interaction Pillar:** Physics-first surgery (`Rapier3d`) where tools sit physically on the tray, cuts are unrailed/freehand from X-ray deduction, and mistakes create live physical complications rather than instant game-overs.

---

## 2. Design Inspirations (Synthesized, Never Copied Blindly)
1. **Papers, Please — Observation & Pressure:**
   - Core skill outside the wound is **reading discrepancies** (how a person looks vs. what they claim) under economic pressure (daily rent + oversight heat).
2. **Schedule I — Memorable Low-Poly Hustle:**
   - Ultra-simple low-poly characters stay unforgettable via bold **silhouette cues + distinct attitude**, paired with a clean-vs-dirty profit & heat loop.
3. **Beholder / Death and Taxes — Anti-Stereotype Motives & Echoes:**
   - People are not one-note cartoons (`suit` does not always equal `strict`). Hidden motives reward reading intake dialogue, and future passes hook recurring patient memory/consequences.
4. **Trauma Center / Tactile Physics Sims — Responsive Risk:**
   - Controls stay **crisp and responsive**—never make cheap tools sluggish/laggy to simulate cost. Cheap/risky tools trade safety/precision for speed or `$0` upfront cost (e.g., aggressive blade reach near vessels).

---

## 3. Core Loop Architecture (Why Every Choice Matters)
The game succeeds only when **playing clean has a real cost** and **cutting corners has real tension**:
1. **Diagnose / Intake (`ClinicHub` & `Exam`):**
   - Inspect X-ray (`CaseAnatomySpec` single source of truth) + read the patient's appearance and 1–2 lines of dialogue to judge both **where to cut** and **who is on the table**.
2. **OP Room (`Rapier3d` Physics):**
   - **Scalpel choice on tray:** `$0` Rusty/Aggressive blade (fast, wide/deep reach -> vessel risk) vs. Paid Precision blade.
   - **Freehand planning & cutting:** Draw ink mark from X-ray (no training-wheel dotted trace), cut freehand (mistakes/vessel nicks trigger real bleed & emergency 1-stitch repair).
   - **Physics Forceps (`RMB`):** Pinch and pull dynamic foreign objects against tissue resistance via Rapier joints.
   - **Closure (`Seal`):** Full `5/5` (clean, higher material cost) vs. `2/5` shortcut (saves time/material, leaves visible gaps, variable suspicion depending on *who* the patient is).
3. **Settlement & Multi-Day Pressure:**
   - Single centralized settlement boundary (`ProcedureSummary` -> `resolve_procedure_outcome`) updates `ClinicState` (`cash`, `suspicion`) and the 3-patient `DayCycleState` ledger once per signed invoice.
   - Daily Rent + Suspicion Audit/Shutdown thresholds turn `Cash` vs. `Suspicion` into a real survival tug-of-war.
4. **Under-the-Table Clinic Hustle (Stage 3):**
   - Walk-in drug seekers (`stock-pricing` inventory) offer high-margin dirty cash at a suspicion gamble, scaling cleanly into **disguised unmarked police officers** where the player's observation skills decide survival.

---

## 4. Strict Anti-Slop & Anti-Bloat Rules for Future AIs
- **Never gate fun behind pre-OP shopping menus.** Keep decisions physical in the room or compact in `ClinicHub`.
- **Never spoil hidden traits with stat numbers on the normal HUD** (no `"Shortcut Suspicion: +2"` badges). Show temperament through visuals, speech, and post-report reactions.
- **Never tie cheap gear to frustrating input lag/drag.** Cheap = risky/messy/volatile, not unresponsive controls.
- **Never hardcode per-case or per-organ booleans.** Extend data registries (`CaseAnatomySpec`, `ToolSpec`, `SurgicalHazardSpec`, `PatientArchetype`, `WalkInArchetype`).
- **Audio stays deferred** until the full core loop (Characters -> Economy/Rent/Audits -> Walk-Ins) is playtested and fun without sound.