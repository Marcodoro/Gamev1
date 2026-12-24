# Minor Complications — Low-Poly Art Bible & Visual Rules

## 1. Core Visual Identity — "Retro 360p Rundown Clinical Comedy"

- Inspiration: gritty, deadpan late-90s / early-2000s PS1–PS2 indie games (*deadpan, chunky, slightly scuffed, funny*).
- NOT modern mobile "clean low-poly", NOT smooth Unreal/Blender mannequins, NOT voxel Minecraft blocks, NOT glossy PBR, NOT hyper-realism.
- Base mood palette anchored to matte **`#0E1314`**, muted desaturated surgical blue-slate, faded concrete/linoleum gray, slightly dirty cotton cream, muted dull skin tones, tarnished/brushed steel. Zero neon, zero pure `#FFFFFF` blown-out patches, zero floating 3D arrows/chevrons/holograms.

## 2. True Low-Res 360p Rendering Spec

- 3D world renders into an offscreen **`640×360`** (or dynamic `360px` vertical height matching window aspect ratio) color target with `Msaa::Off` and **NO FXAA / TAA / bloom / blur**.
- Fullscreen upscale uses **Nearest-Neighbor (`ImageFilterMode::Nearest`)** so every pixel edge stays crunchy and readable.
- **2D HUD / UI / diegetic overlay text** renders on a crisp **native-resolution** layer above the 360p canvas so text stays perfectly legible (zero unreadable pixelated UI).
- World textures (when used): tiny `64×64` or `128×128` nearest-filtered (`ImageFilterMode::Nearest`), muted and subtly worn — never muddy high-res linear-blurred noise.
- Optional lightweight retro polish (keep toggleable & fast on Intel Iris Xe): subtle 4×4 ordered Bayer dithering and gentle color-depth quantization (e.g. 5–6 bits per channel) in sRGB space before output, plus slight dark atmospheric depth falloff matching `#0E1314`.

## 3. Anti-Slop Geometry & Shading Rules

- **Hard flat shading** (`duplicate_vertices()` + `compute_flat_normals()` or split hard edges) on stylized characters, tools, props, towels, drapes — zero smooth capsule shading, zero pinched vertex-normal creases at hips/ankles/armpits.
- **Silhouette before detail:** Every object must read clearly from silhouette alone at 360p. Separate distinct forms cleanly (neck ≠ torso ≠ shoulder ≠ upper arm ≠ forearm ≠ hand; leg ≠ leg).
- **Low segment budgets:** limbs 6–8 sides, heads slightly boxy-faceted (not smooth eggs or raw cubes), rigid hardware fasteners/props 6–8 sides with recognizable faceted collars/heads/threads, chunky readable tools (scalpel, forceps, swab, suture holder).

## 4. 3D Living Characters (Funny, NOT Blank Mannequins)

- **Symmetric arms/legs by default**, properly proportioned to the torso (never wider than thighs, never floating detached shoulder sausages, never boxing-glove mittens).
- **Real 3D facial geometry:** recessed/framed eye sockets or protruding low-poly eyeballs with 3D pupil disks/caps, separate **3D beveled eyelids** that **blink** on randomized deadpan intervals (and subtle occasional eye glance/squint/brow shift), 3D angled blocky eyebrows, 3D wedge nose, 3D side ears, 3D mouth/jaw recess or bar, and varied blocky hairstyles/glasses/hats (no stray floating spheres).
- **Deadpan comedy through clean archetype silhouettes:** Fridge, Beanpole, Pear, Sloucher, etc. — unmistakable varied builds, oversized shoes/hands where intentional, grounded posture on Exam/OP table and Clinic Hub benches.

## 5. Authentic Surgical Drape & Terminology Rules

- Terminology: full-body sheet = **"surgical drape"**; small cloth = **"surgical towel"**.
- A surgical drape is a **broad, draped cloth sheet** spanning across the patient AND hanging softly down over the **sides/ends of the OP table** — NEVER shrink-wrapped around arms and legs like a vacuum-sealed onesie or single mermaid leg!
- The fenestration window must sit flush on the exposed forearm/site with muted matte contrast — NO glowing `#FFFFFF` blowout, NO dirty blurry pixelated sticker smear.

## 6. Non-Graphic Clinical Discipline

- Stylized, clean, matte geometric surgical recess shading only — NO gore, NO realistic tissue/injury textures, NO bleeding/fluid splashes.

## 7. Physics-Based Tactility Standard (Rapier3d)

- Tools, trays, dropped/bumped items, props, and patient reactions stay physically grounded via Rapier3d rigid bodies, contacts, and spring/impulse feedback. Never replace physical tactile play with lifeless static snapping — while keeping player grab/drag controls crisp and responsive (funny physics, never frustrating broken input).

## 8. Performance & Architecture Standard

- 60+ FPS target on Intel Iris Xe, O(1) picking, zero per-frame heap allocations in hot paths, shared mesh/material handles, single shadow-light budget, data-driven registries (`BodyArchetype`, `ToolDef`, `PropDef`, `RevealSpec`, `ClosureSpec`, `ClinicRoomSlot`).

## Project references

- Keep the measured `assets/models/OPSaalEXPUPDATED.glb` layout and all working systems, hitboxes and displays. Restyle forward. Never roll back git history for an art change.
- Use `src/op3d/style.rs` for the palette and cached assets. Use 0.78–0.96 roughness and zero metallic for matte surfaces. Brushed hardware uses 0.30–0.50 roughness. Prefer single-step chamfers and 8–12 sides for heads, torsos and curved fabric frames. Use faded olive, dingy putty and desaturated cold slate for the worn European basement clinic.
- `lighting.rs` keeps a focused table pool, legible dark grays in unused bays and quiet contact shading under furniture, people and the surgical towel. Keep all instructions in the HUD, framing and subtle matte value shifts. Never use glowing outlines or flashing beacons.
- `mod.rs`, `camera.rs`, `ui.rs` and `displays.rs` own the world canvas, pointer projection, native text and instrument pixels. Preserve crisp ECG and imaging visibility. See [UI principles](UI_DESIGN_PRINCIPLES.md).
- `patient.rs`, `mannequin.rs`, `garment.rs` and `clinic_hub.rs` share seeded proportions. Check hair, glasses, brows, clothes and expressions in the Hub, Exam and OP. Preserve the normalized garment lift and the fitted sleeve opening.
- `geometry.rs`, `fx.rs`, `procedure.rs` and `seam.rs` share SiteAnchor. Keep the warm amber wash strictly on skin, internal sites sealed until Access, external objects visible and sutures dark matte blue or charcoal. A bolt has a chamfered hex head, stepped thread ridges and a chamfered tip.
- `tools.rs`, `physics.rs`, `collection.rs` and `layout.rs` keep tool contact, tray and room bounds together. See [the code map](CODE_MAP.md#add-3d-content) before adding assets.

## Review checklist

1. Check crisp facets, deliberate silhouettes and personality on all three patient poses.
2. Check for clean blocks of matte color, sharp pixels, readable instruments and no world-space clutter.
3. Check contact grounding, the garment opening, wash, progressive reveal and close-up sutures.
4. Verify the room anchors, SEND TO OP, RETURN TO CLINIC, performance and existing gameplay.

<details>
<summary>Original project art notes, preserved for reference</summary>

Sections 1–8 above govern this pass wherever these earlier examples differ.

Minor Complications — Low-Poly Art Bible & Visual Rules

Purpose: Single source of truth for how every 3D mesh, patient, prop, room, light, and material in Minor Complications must look.
Rule: Keep all existing architecture, gameplay systems, rooms (OPSaalEXPUPDATED.glb), hitboxes, displays, and Stage 5B–5D features moving forward. Do NOT revert code or roll back git history to match this file — restyle meshes, normals, palettes, and character details forward.

1. The Core Vibe

"Deadpan, chunky, retro low-poly indie medical sim (~360p-inspired crispness)."

Think grounded PS1/PS2-era indie craft in a dim, worn-out European basement clinic:

Immediately readable silhouettes made of intentional flat-shaded facets, hard edges, and slightly chunky proportions.

Dry, understated, slightly absurd comedy in the patients — they should look like awkward, funny real people who wandered into a sketchy rundown clinic.

Calm, matte, clinical mood built around #0E1314.

It is NOT:

Smooth-shaded Blender capsules, rounded "bean" mannequins, or generic asset-store/AI-slop characters.

Glossy plastic, sterile bright white mobile-game lighting, or muddy procedural noise textures.

Raw lazy unshaped debug cubes either — every important object still needs a recognizable, well-proportioned low-poly silhouette with crisp beveled or faceted edges.

Arcade neon, holograms, floating 3D arrows, or graphic gore.

2. Geometry & Shading Rules (How to Program Low-Poly Here)

Faceting & Normals

Prefer flat shading / hard edges (compute_flat_normals or split vertex normals) on characters, furniture, tools, garments, and low-poly props so light catches crisp plane changes instead of turning everything into soft mush.

Use low, deliberate radial segment counts (e.g., 6–10 sides for limbs, tubes, and small hardware; 8–12 sides for heads, torsos, and curved drape frames). Only go slightly higher where a close-up silhouette genuinely needs it (like a screw head or round table lamp).

Keep bevels crisp and single-step (chamfers, not high-subdivision rounded fillets).

Materials & Color Palette

Matte by default: Keep most surfaces in roughness: 0.78..=0.96, metallic: 0.0. Only actual metal (scalpel, forceps, trays, bolt/screw, lamp frame, door hardware) uses high metallic with restrained muted brushed roughness (0.30..=0.50).

Solid/blocked color readability: Prefer clean, deliberate muted color blocks with slight tonal variation per part — no muddy procedural grain/noise textures slapped across everything.

Anchored palette:

Deep clinic base / UI: #0E1314

Worn concrete / tile / walls: desaturated cold slate, dingy putty, faded olive-gray

Surgical drape: muted slate-blue (matte non-woven)

Surgical towel: warm dingy off-white / cream (matte cotton)

Antiseptic wash: warm muted amber (sits strictly on the skin layer)

Suture thread: dark matte blue / charcoal

Crisp edges — no blurry post-process smear: Do not re-enable blurry FXAA that washes out dark matte silhouettes, diegetic displays (displays.rs), or UI text. Keep edges sharp.

Zero World-Space Clutter

NO floating 3D arrows, chevrons, or holograms in the world.

NO neon glows, saturated outlines, or flashing beacons on props or patients.

All guidance lives in the #0E1314 2D HUD overlay, camera framing, and subtle matte hover value shifts.

3. Patient Design Rules (Funny, Deadpan & Memorable)

Patients are the soul of the game. Never reduce them to blank, smooth department-store mannequins.

Chunky, charming silhouettes: Slightly awkward, exaggerated proportions driven by BODY_QUIRKS (e.g., wide shoulders, long lanky neck, boxy dad-torso, slightly oversized flat-faceted head, slouchy/stiff posture).

Consistent across all 3 spaces: Seated patients in Clinic Hub, standing/seated patients in Exam / Office, and lying patients in OP must share the same unmistakable low-poly character style.

Dry comedic character details (low-poly only): Use simple faceted props/blocks for distinct hair shapes, glasses, hats, brows, neutral/unbothered deadpan faces, or clothing color combos so patients immediately read as funny individuals.

Gameplay compatibility (non-negotiable):

Restyling patients must never break SiteAnchor positioning, garment.rs lift/cutout (0.0..=1.0), ExternalVisible vs. InternalHidden visibility rules, disinfection wash coverage, scalpel access slots, or zoomed suture closure.

All InternalHidden sites stay completely clean and intact on the outside until Action::Access.

4. Props, Tools & Foreign Objects

Recognizable, faceted silhouettes — never raw stacked rectangles, and never smooth hyper-real CAD meshes.

Example (bolt/screw): 6-sided chamfered hex head, crisp low-poly shaft, clean faceted stepped thread ridges, chamfered tip — brushed muted steel catching the overhead lamp.

Surgical drape & surgical towel: Use exact terminology (surgical drape = full-body fenestrated sheet; surgical towel = small cloth). Keep thin, crisp faceted draping folds with flat-matte shading and subtle grounded contact darkening underneath so nothing floats.

Recessed access slot: Crisp faceted beveled opening aligned flush to the limb with subtle recessed value darkening (strictly non-graphic mannequin shading).

5. Lighting & Clinic Mood

Stay within the existing shadow-casting light budget (do not add extra shadow lights).

Dim, grounded, dry atmosphere: Overhead OP lamp gives a clear focused pool over the table; walls and unused expansion bays fall off calmly into moody shadows with readable dark-gray detail (never pure crushed black and never bright flat daylight).

Contact grounding: Use subtle fake AO / contact-shadow darkening beneath tables, tray stands, benches, seated patients, and the surgical towel so objects feel physically heavy and seated.

6. Performance & Engineering Guardrails

Target: 60+ FPS on Intel Iris Xe.

Picking: O(1) picking (no per-frame linear mesh/triangle scans).

Hot paths: Zero per-frame heap allocations in update/render/picking loops.

Asset swaps: Keep OPSaalEXPUPDATED.glb anchors, room layout (ClinicRoomSlot), and procedural mesh builders centralized so future .glb updates drop in cleanly.

7. Quick Checklist for AI Coding Agents (Codex)

Before finishing any visual or geometry task:

Are the normals faceted / crisp where appropriate — no smooth "AI blob" capsules?

Do the patients still look funny, chunky, and full of personality across Hub, Exam, and OP?

Are surfaces clean matte color blocks without muddy noise textures or glossy plastic sheen?

Are edges and in-world display texts sharp (no blurry FXAA smear)?

Are there zero floating 3D arrows and zero neon colors in the scene?

Did you keep all existing gameplay, git history, OPSaalEXPUPDATED.glb anchors, and SEND TO OP / RETURN TO CLINIC flows intact?

</details>
