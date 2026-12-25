# Patient & Visitor Design Bible (Characters, Tells & Scalability)

> Purpose: Ensure every patient, walk-in drug seeker, and future undercover officer in **Minor Complications** looks distinct, talks with sharp personality, rewards genuine observation, and shares one scalable data architecture.

---

## 1. Visual Readability Rules (Low-Poly, Zero Slop)
Strictly obey `docs/LOW_POLY_ART_BIBLE.md` and `docs/STYLE_CONTRACT.md`:
- **Silhouette Break First, Color Second:** Never differentiate characters solely by swapping shirt RGB. Every archetype must combine:
  1. **Posture / Body Framing:** e.g., `Neutral`, `BroadSlump`, `RigidUpright`, `NervousLean`, `HeavySlouch`.
  2. **1 Signature Geometric Prop (`HeadAccessory` / Upper Cue):** e.g., `WorkCap`, `ThickGlasses`, `HighCollar`, `HeadBandage`, `Beanie`, `None`.
  3. **Restrained Matte Palette:** 1 muted primary garment tone + 1 small contrasting accent on matte neutral skin/underlayers (no neon, no painted cartoon eyes/mouths).
- **OP Visibility Rule:** Character accessories/posture cues must never obstruct the surgical site, X-ray view, or Rapier3d cutting/forceps camera line.

---

## 2. Anti-Stereotype Design (The "Look vs. Talk" Principle)
If `"Sharp Suit = Always +2 Suspicion"` and `"Beanie = Always 0 Suspicion"`, players stop reading people after 2 minutes.
Separate **Surface Look** from **True Sensitivity**, and always leave **at least one readable clue** in their intake speech:
- **Example A (Deceptively Chill Suit):** Crisp coat + high collar, *but* explicitly demands `"No names on any chart. Cash only, make it quick"` -> actually wants off-the-books speed (`0` shortcut suspicion unless messy bleeding draws attention).
- **Example B (Deceptively Risky Casual):** Rumpled beanie + casual slouch, *but* casually drops `"My sister runs inspections over at County Health"` -> high heat (`+2` shortcut suspicion, `-1` heat cooldown if treated spotless!).

This exact **"spot the clue between how they look and what they say"** loop trains players for **Stage 3 Undercover Officers pretending to be junkies**.

---

## 3. The 3-Beat Character Script
Keep all lines terse, deadpan, specific, and human—never generic AI filler (`"Hello doctor, please fix my arm"` is banned):
1. **Beat 1 — Intake Quote (`ClinicHub` / `Exam`):**
   - `1–2` short sentences conveying: *(a)* bizarre/mundane injury context, *(b)* urgency/mood, and *(c)* a readable clue about money, fussiness, or discretion.
2. **Beat 2 — Mid-OP Complication Bark (`OP`):**
   - Triggered when the player cuts off-line sloppily or hits a `SurgicalHazardSpec` (vessel bleed). Must sound distinctly like *that* person (a stoic dockworker grunts `"You nicked something, hurry up"`, a litigious VIP threatens `"I'm noting the timestamp on this bleed"`).
3. **Beat 3 — Signed Report Payoff (`Report`):**
   - Tailored 1-line reaction to **Clean (`5/5`, no complications)**, **Shortcut (`2/5` optimistic)**, or **Complication Occurred**. This feedback teaches the player whether they read the patient accurately.

---

## 4. Behavioral Traits & Hidden Feedback Rule
Each `PatientArchetype` configures `CharacterBehaviorSpec`:
- `shortcut_suspicion: i32` (`0`, `1`, `2`, etc. added on partial closure `2/5`)
- `clean_suspicion_delta: i32` (`0` normally, `-1` for connected/observant patients when finished cleanly `5/5` with zero complications and clean cut — rewards cooling heat intentionally)
- `complication_suspicion_bonus: i32` (extra suspicion if vessel bleed or butchered cut happens)
- `payout_multiplier: f32` (modulates base surgery reward)

**Golden HUD Rule:** Never expose raw numeric modifiers on the standard patient HUD. Only surface `display_role_debug` inside `F9` Dev Test Mode and unit tests.

---

## 5. Scalability Contracts (Upcoming Passes)
1. **Stage 2B (Suture Cost, Rent & Audits):** Reads `shortcut_suspicion`, `clean_suspicion_delta`, `complication_suspicion_bonus`, and `payout_multiplier` straight through `resolve_procedure_outcome` without altering `PatientArchetype`.
2. **Stage 3 (Walk-In Drug Seekers & Undercover Police):** Reuses `CharacterAppearanceSpec` + `CharacterDialogueSpec` on `WalkInArchetype`. Undercover officers will reuse street-seeker silhouettes with subtle **Look-vs-Talk discrepancies** (e.g. overly stiff posture or slightly wrong slang) that alert players can catch before selling stock.
3. **Stage 4 (Recurring Regulars & Persistent Scars):** Future persistent `KnownVisitorId` records can attach directly onto `PatientArchetype` to recall prior `2/5` shortcuts (`"Still got a lump from last week, doc — don't skimp on thread today"`).