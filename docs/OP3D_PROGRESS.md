# Minor Complications · Stage 3B.1 · Minor_Complicationsv0.9.12.8 (If you are reading this as an AI update the version from 0.9.x.x to 0.9.x+1.0 for whole stages and for B stages 0.9.x.x+1 and dont delete this message please)

The north-facing Office now has portable accessories and a read-only seated OS. The visitor outside uses the physical carry pool. See [clinic progress](FPS_CLINIC_PROGRESS.md) for controls and checks. The OP table is visible through two aligned panes. Treatment camera and input stay separate.

See [UI design principles](UI_DESIGN_PRINCIPLES.md) and [archived tools](ARCHIVED_TOOLS.md).

## Play

- [Storage and carry](BLACK_MARKET_AND_CARRY_BIBLE.md) starts on the delivery pad outside the street door. F takes or drops a box, RMB tosses and E operates doors. Take it back through Reception and the Office to STAFF ONLY. The $80 Secret Room Storage Racks upgrade adds six bays. Aim at a clear bay and press E to stow. F retrieves it. R toggles package flaps. Hold LMB to stock a ten-item bay or pour. Tap F to gather up to ten matching items. Hold F for 350 ms or tap G to drop the stack. E scoops into an open box. The F9 panel offers two deliveries and a rack preview. RMB in surgery stays on forceps.
- NEW GAME opens two four-second probation notices. Space or click skips both. CONTINUE CLINIC goes straight to the saved clinic. F9 bypasses the opening. See [visual goals](ONBOARDING_AND_VISUAL_GOALS.md) and [walking verification](FPS_CLINIC_PROGRESS.md).
- Read the bill, heat and patient stamps in Reception. Admission changes NEXT to Diagnose. A submitted OP referral sends you to the OP table. SIGN REPORT acknowledges the receipt. START DAY stays on the day sheet. The posters and paperwork follow the ledger.
- Grounded walking and braking keep a downward sweep on the continuous floor. WASD walks, Shift sprints, Ctrl or C crouches, Space hops, mouse looks and E opens or closes the door in reach. Doors stay open. E on a seat admits that patient to Diagnose. E on the Diagnose table can call the next chart directly.
- E while standing at the Office PC reads intake and buys upgrades immediately. Esc closes the panel. The ledger and supply rack remain beside the south windows. E at the OP table starts practice without an admission.
- Finish the referral in Diagnose. Walk to OP and use the actual table. Returning from a station releases the lens beside that table. Leaving an unfinished attempt keeps the chart and releases the blade reservation. Acknowledging a signed report refills the seat or opens day end. Esc pauses walking and M from pause returns to title.
- F6 cycles External → Internal → Surface before signing or in direct OP practice. It clears the kit from the field, resets the case and returns to Overview. NEXT PATIENT is available in practice.
- External has an open sleeve and a rigid forearm prop. CONFIRM FINDING selects the site. Surface has a chest seam visible after LIFT SHIRT. Internal stays concealed even at full lift.
- For imaging, open the Exam monitor. Select a site, then X-RAY. The result names the scanned site. Other sites are clear.
- The ultrasound probe locates the object when steady. The worn probe can drift or fail to catch.
- Use the clipboard to interview, select the treatment site and kit, then SEND TO OP. Keep billing and age checks intact.
- Direct OP opens practice with a borrowed kit. PREVIEW has a separate ledger. Clinic invoices post once.
- Hold the tool on the top strip and drag it to the site, or pick one from the prep table and hold T to transfer.
- The left handle exposes the cheap drawer. Q/E turn, T carries back. Esc or OVERVIEW returns to Overview in OP. Debug N rerolls.
- SCROLL and Z keep anchored zoom. The default 360P canvas follows the full window aspect. Shift+F9 toggles native and 360P with dev tools enabled. Settings also offers 270P. FPS / ms is on by default in debug and release.
- UNLIMITED_CASH remains enabled for legacy desk testing. The 3D clinic uses saved funds in both builds. A fresh clinic starts with $165. Continue converts older heat to the ten-point scale once, capped at nine. Already settled days stay paid. An incompatible desk checkpoint stays protected by an in-memory preview.

## Active case and equipment

- Internal cases require matching imaging and a matching clipboard site. Practice uses X-RAY AND VERIFY. Use the bones, ruler and side marks to locate the bright object and thin vessel trace. X toggles the film during Access.
- Drag freely on the skin for at least 12 mm and lift. CLEAR MARK works until the first cut. Select a blade and cut through the target. Lift to expose it. A miss remains visible and can be extended in any direction. Carry the forceps with LMB, hold RMB over the object and pull slowly right or up. Select the suture kit and join matching edges.
- Surface Closure restores the torso Seal protocol from commit 20fdf5e. The night-cart archive is a different design. The restored case uses the current prep, suture, dressing and count flow without extraction.
- Both scalpels rest in the tray’s centre channel beside the swab, forceps, suture kit and sterile dressing. Hold T while carrying a blade or use its strip button after marking. Both routes move the same tool.
- The drawer has the office glass, loose pliers, budget kit and off-brand pad. The two kits reuse the Strip and Tape inventory slots.
- Edit tools.rs DEFINITIONS, PROPER, WORN and RELIABILITY for the pairs and seeded catch, speed, stress and drift.
- cases.rs REGISTRY draws eligible nonempty templates by tier (55 / 30 / 15), then by weight. Age is rolled first.
- Heat and shoulder rows have zero weight and no template until complete kits return. Scheduled cases can use min_age Some(60).
- Rerolls reject the last case, zone and size combination. Object shape, angle, seating, budget and extra fragment vary by seed.

## Stage 3A.6 · Movement and lighting

See the [movement and camera bible](MOVEMENT_AND_CAMERA_BIBLE.md). The walking doctor and movement effects stop at station entry. The OP light stays anchored over the table throughout the visit. The surgical lens uses a 50 mm near plane.

## Stage 3A.5 · Continuous hospital

See the [layout bible](CLINIC_LAYOUT_AND_FPS_BIBLE.md), [Blender handoff](BLENDER_ASSET_HANDOFF.md) and [verification record](FPS_CLINIC_PROGRESS.md). The walking camera shares the real OP and Diagnose fixtures. Only F9 bypasses travel. The separate walker never enters the bench simulation or tool picking. Upgrade purchases from the PC and end-of-day ledger share ownership and investment posting.

## Stage 2B · Survival economy

- Case bases are $85 surface, $100 external and $118 or $142 internal, plus rank before the character multiplier. The clipboard estimates a full Seal before optional blade fees or mistakes. A signed report deducts kit, blade, purchases and actual thread. A vessel repair adds thread without advancing Seal.
- Each connected pair costs $7. At 2/5, omitting three pairs saves $21 less the $12 payout deduction, leaving $9 more. With the contract, three saved pairs are worth $15 and the advantage is $3. Read the patient's priorities before deciding.
- Rent starts at $86 and rises $6 per day. Three neutral $85/$100/$118 jobs with $24 kits, 15 pairs and one $35 blade leave $91 before rent. This is a tuning example before bonuses, deductions and extra purchases.
- Heat runs from 0 to 10. A spotless full closure can cool it. At 6–9, the third signed case triggers a $40 fine and removes two heat before rent. At 10 the license is revoked immediately. A short rent payment uses available cash and carries the unpaid amount forward. A second consecutive shortfall forecloses. Paying the full bill clears Final Notice.
- Buy permanent upgrades at the Office PC or after TOTALS before START DAY. Bulk Thread Contract costs $60 and reduces pairs to $5. Emergency Coagulant Kit costs $75 and slows vessel loss by 35% with the same repair window. Salvaged Surgical Lamp costs $95 and reduces off-line trauma by 25%. Quiet Paperwork Shredder costs $145 and removes at most one shortcut or incident heat per invoice.
- NEW GAME after shutdown starts a fresh clinic. F9 practice stays separate. +$500 TEST CASH funds practice. +$500 CLINIC, CLEAR SUSPICION / REVIVE and RESET OVERDUE explicitly edit the live clinic. Test grants are excluded from earned revenue.
- Six revised intake excuses, emergency barks and report callbacks follow the [patient design bible](PATIENT_DESIGN_BIBLE.md). Watch for the crooked work cap, squared frames and asymmetrical head wrap. Motion stays on the head pivot.

## Stage 2A · Patient characters

- Read the [core loop](CORE_LOOP_VISION.md) and [patient design bible](PATIENT_DESIGN_BIBLE.md). Aim at a waiting patient or the Diagnose table for intake. Exam repeats the patient's words on the clipboard. Look for posture and one fitted accessory. A suit or a pair of glasses alone cannot tell you how someone will react.
- A wandering blade or vessel nick prompts a brief response at the play edge. The report recalls the incident even after repair. Otherwise it reacts to the actual Seal. Clinic totals remain on the daily sheet. The profile scales the base procedure fee once. It does not scale supplies or extras.
- F9 shows numbered cases on the left. Click a name for Exam on the current case or a number in that person's row for direct OP. The two inactive cases remain prep-only. JUMP TO OP retains the person. Back from the test room restores the live session. Practices never post an invoice.

## Pass 1C · Film, extraction and day close

- Exam and Access use the same four-layer film. Matte air surrounds a tissue contour with bright cortex, dimmer marrow and joint gaps. The dense object and thin contrast trace share the OP site transform. Left arm, shoulder and torso use BRACHIAL ARTERY, AXILLARY ARTERY and AORTA respectively.
- Forceps rest open. RMB pinches and joins the tip to a dynamic CCD specimen in range. Release RMB early to drop and regrip. Tissue resistance releases at 12 mm of lift. At 24 mm the held piece transfers to the collection pan. Fast pulls across the vessel or rim can cause minor trauma. Tune each piece in `procedure::PROPS` and the joint in `extraction.rs`.
- After `PATIENTS_PER_DAY` signed clinic cases (currently three), read the final report and press TOTALS or Esc. The overview shows daily net changes, shortcuts, complications and totals. START DAY advances and clears the daily counters. New Game starts at day one. F9 practice does not count. Existing saves retain their day and patient count and start recording daily totals on the next settlement.

## Step 1B · OP test mode

- F9 opens the test panel in both builds. Choose a registry row or JUMP TO OP for the current case. Authored cases start after prep. The two inactive rows offer PREP ONLY. Use +$500 TEST CASH to fund the isolated test balance. RESET STATE starts the selected test over at $0. Back from practice restores the parked session. Set `DEV_TEST_TOOLS_ENABLED` to false before distribution.
- BLOOD AMOUNT runs from 0.10 to 4.00, default 1.00. Drag for live visual feedback and release to log once. It leaves loss, scoring and the repair timer unchanged.
- `CaseAnatomySpec` supplies the X-ray and physical site. A `SurgicalHazardSpec` contact suspends the current case step via `ComplicationInterrupt`. `ToolSpec` controls rusty and clean models, cost and reach. `ProcedureSummary` tracks the attempt until `resolve_procedure_outcome` grades it. Off-line cuts, extra travel and reversals can cost up to 12 in trauma deductions and 3 suspicion.

## OP shortcuts

- Access uses your blade choice independently of the signed kit. RUSTY costs $0 and has a faster, wider, deeper cut. PROPER reserves $35 on first cutting contact. Lifting, marking and switching are free. The signed invoice includes the fee once.
- On internal sites, sweeping across the thin vessel trace can nick the conduit. A fast slash adds reach even with PROPER. TAKE SUTURE and drag between matching eyes within 60 seconds. Resume the unfinished cut. The default repair needs one pair and costs 6 payout and 1 suspicion. A timeout ends the case with zero payout, a complaint and 4 extra suspicion.
- Seal counts only its own stitches. FINISH (2/5) [RISK] keeps the two real bridges and leaves the other eyes open through dressing and report. This costs 12 payout. The patient determines the standard shortcut suspicion, from zero to two. The report shows “2/5 pairs — optimistic”. A full set finishes automatically without the shortcut penalty.
- The budget kit retains its existing prep risk. Blade wear and loss follow actual cutting contact.
- At tool count choose CLEAN RETURN (included in the quoted kit) or DRAWER on a used tool (+$1 saved, +1 suspicion per occupied bay). For a manual return, hold the tool, press T and release over the open drawer. Unwashed instruments settle in the drawer and block their bay for the rest of the case.
- The surgical drape settles over the faceted patient profiles with gravity, tension and bending constraints at admission. Its binding remains pinned to the work site.

## Stage 5D.2

- [The low-poly art bible](LOW_POLY_ART_BIBLE.md) is the authoritative art reference. The game version is embedded from the first line of this document.
- The layer 0 camera uses 360 physical rows and a rounded aspect-correct width (640 at 16:9, 860 at 3440×1440). Nearest upscale uses the existing layer 1 ImageNode and native UI camera. MSAA and screen-space AA are off. Switching resolution invalidates the cached view. Mouse input follows the actual lens extent, including DPI scaling and non-integer canvas ratios. The monitor keeps its mounted aspect.
- Only static steel and fabric use precomputed mips. Bevy 0.20.1 updates the base level on reused textures, leaving the old white levels visible at a distance. Live 128² work surfaces now have one nearest-sampled level. The key is 17,600 lm. The close field uses contact shading and suspends the room shadow pass.
- During verification the patient wears the gown and the visible object sits in an open cuff. CONFIRM SITE or X-RAY AND VERIFY fits the surgical drape over the patient. The site frame locates the chamfered opening. The sheet clears the hands and shoes and drops over both sides and the foot. The surgical towel rests on the binding.
- Mirrored upper limbs use torso and thigh caps. Smaller hands, thumbs, shoulder cuffs and the shared faceted head work in all three poses. Each head has seeded 2.2–5.5 second pauses, paired 80/60/120 ms shutters, pupils, occasional double blinks and small changes of gaze.
- A sealed tool occupies a physical bay before issue. The purchase still goes through Workspace. The two scalpels have independent Rapier bodies and returns. Damped grip, patient recoil, the extraction load and the collection pan run without moving the active socket. Click the rear collection dish on the prep table to nudge it. Its walls and base catch the released pieces.
- LOSS FX defaults to MILD. The 64-slot pool includes three reusable nick droplets with short gravity arcs, sliding and contact transfer to the drape and towel. Switching FX off hides the beads and stains without changing the timer, stitching or scoring.

- Short Intel Iris Xe samples in a 1280×720 release window with 640×360 world, standard presentation and screenshot saves disabled averaged 64 FPS in overview, 73 at the prep table, 120 marking, 104 cutting, 102 extracting and 120 during closure. The MILD capture run reached 68 / 74 / 113 / 94 / 101 / 119 FPS over the same intervals. These local averages can vary with hardware and load.

## Stage 5D.1

- The Main Menu reads the version token after `Minor_Complications` in the document title at setup. `include_str!` embeds it in standalone builds. Keep the token on the first line. See [Add 3D content](CODE_MAP.md#add-3d-content) for the authoring checklist and [low-poly art bible](LOW_POLY_ART_BIBLE.md) for the art reference.
- `style.rs` caches shared handles and defines the matte palette and facet budgets. Eight-sided lofts, mirrored arms, stepped cuffs, beveled shoes and seeded hair, brows and accessories replace the smooth patient. Each BodyArchetype resolves to the same proportions in the waiting area, Exam and OP. A new queue seat prefers a different build while retaining its case presentation. Assigned patients retain their seeds.
- The fitted opening, imaging mark, faceted work plane, surgical drape, folded surgical towel and three-link thread bridges share the socket and site profile. Steel uses a 0.49 roughness factor with a filtered brushed texture. Coated parts stay matte. The surgical drape has a twelve-sided binding with extra chamfer clearance across the broadest socket. ToolDef supplies the tray slot, bounds, grip, contact and action. The existing room anchors, single shadow key, SMAA Medium and native UI remain.
- CaseDef selects sites, props and prep modifiers. PropDef supplies a mesh, finish, seat, hit volume and lift. RevealSpec and ClosureSpec share the same dimensions. Hidden geometry is seated on admission, shadowless and covered until blade contact. Two panels then part in either direction under the blade. Target exposure unlocks picking. Forceps follow the lift. Surface uses no prop. External keeps its sleeve opening and excluded wash footprint.
- LOSS FX MILD uses a pool of 18 faceted droplets. Contact displaces them locally, short gravity steps carry them to the surface or fabric and the existing maps carry the contact trace. Surgical towel pressure clears settled drops. OFF hides both layers. Neither prep nor the marker emits droplets.
- Intel Iris Xe release samples in an isolated 1280×720 window averaged 66 FPS in OP overview, 75 at the tray, 57 while marking, 54 during access, 55 during extraction and 66 in closure. The 360P preset sampled 61–78 FPS in the same intervals. These are short samples from the final capture build. Use 360P for more headroom on integrated graphics.

## Stage 5D

- `assets/models/OPSaalEXPUPDATED.glb` is a Y-up export with 243 nodes, 242 meshes, 43,542 triangles, 18 double-sided materials and no texture images. The previous asset remains on disk. Its checked-in index buffers contain 39,050 triangles in 220 meshes. Two duplicate pieces, old screen faces, tiny lamp emitters and the fixed cabinet top are omitted in favor of the fitted parts. `scene.rs` transforms normals, reverses reflected winding and batches by assembly and finish. The retained import totals 30 batches and 21,962 triangles before procedural additions.
- `layout.rs` defines the room origin, 0.30 m export unit, rotations, walls, work surfaces, caster limits, lamp heads, screens and views. The support surface is 2.25105 × 0.60 m at 0.98466 m, with split foot pads along +X. The split pads are levelled by up to 3.4 mm to share the same collision surface. The front is open for the overview. The ceiling and entry trim complete the shell. The live ECG sits on the cart and the 4:3 film fits the back wall. The tray and drawer share their surfaces with physics and picking.
- Matte finishes, vertex shading and contact patches temper the metal, floor and fabric. A 23,800 lm key sits below the lamp with two unshadowed fills. The shared 512 shadow map, 35 mm near plane, SMAA Medium, depth prepass and native / 360P / 270P choices remain. FXAA stays off.
- `mannequin.rs` originally supplied shared rounded lofts for OP, Exam and the waiting area. Seeded sizes fit the support surface. The breathing pivot, sleeves, normalized garment lift, local opening, surgical drape, surgical towel and site use the same patient frame.
- Access uses independent 32-sample paths for ink and blade. The guide is optional within the field. Coverage can resume in either direction. A rough or misplaced path affects time, stress and accuracy. Cutting extends along the surface at fixed relief. The original separate pull was superseded by progressive opening in 5D.1. Sutures follow the resulting curve. Overview releases the pointer and retains progress.
- Contact on an actual blade stroke or resistance on a gripped object feeds localized matte staining. Nine seeded paths spread on the curved surface and wick into the surgical drape. Surgical towel pressure reduces the surface effect and saturation changes the surgical towel texture. LOSS FX OFF suppresses the effect. Prep alone creates no source. This is a fixed-size surface simulation.
- Live checks used an isolated 1280×720 window on Intel Iris Xe. Release HUD samples at native resolution ranged from 62–83 FPS in Overview and dipped to 51–59 FPS in some close interactions. The 360P preset sampled 65–82 FPS across the same OP sequence. Choose 360P for more headroom. These are spot checks. The temporary capture code and images were removed.

## Stage 5C.1

- Exam signs the referral before releasing you at the Diagnose table. Walk to OP when the chart is ready. The clipboard and routing share `Case::op_blocker`. SEND TO OP LOCKED shows whether Internal needs imaging or the matching site. F6 also updates the active admission.
- Native resolution replaces the old 360 default. The shared 3D camera uses SMAA Medium and a depth prepass. The HUD stays separate. Existing 270 settings and new explicit 360P choices persist.
- Save-isolated pointer runs on Intel Iris Xe at 1280×720 reached the OP overview through the clipboard. Native close-ups sampled 69–71 FPS. Exam briefly sampled 57 FPS.

## Stage 5C

- The old loss timer started when Clean advanced into Extract or Seal. That step check alone could spawn drops above an untouched site. Clean now parks the swab and completes only the amber skin wash. Loss requires blade contact or a procedure mistake. Only advancing blade contact can leave the muted rim traces in LOSS FX MILD.
- Historical 5C controls, superseded in 5D. The internal template sets AccessMode::ScalpelIncision. Once prepped, trace the mark left to right with the marker, release, then repeat with the automatically selected scalpel. Pause and resume on the existing stroke. Off-axis movement pauses progress. The partial recess follows the blade and the pass completes at 95%. Only then can the object appear and be extracted. Overview cancels pointer capture and preserves both passes.
- The access and closure cameras share SiteAnchor framing and a 35 mm near plane. geometry.rs builds the curved skin, bound surgical drape opening, folded surgical towel, beveled recess, marker, scalpel and turned props at startup. Baked vertex shading adds contact and depth. Filtered mip levels support the wash, fabric and brushed metal. One shadow key is shared between rooms.
- Historical cutaway room slots were retired in Stage 3A. Three queue entries cover the playable registry presentations. Admission transfers one entry to active_patient. On return a signed receipt updates the completed count, replaces the vacated seat at the end of the queue and mirrors Career cash and suspicion. The session queue has no separate save file.

## Stage 5B.2

- garment.rs mounts UpperTop on the breathing torso. Toggle gathers it at the collar over a plain matte liner.
- Set lift travel, SPEED and PICK_PAD there. Future drivers can feed the same Covered / Lifted(t) / Removed states.
- CaseDef selects ExternalVisible, InternalHidden or Surface plus a SiteProfile. The patient socket supplies region, pivot, local normal and yaw. SiteAnchor places the seat in that frame. Sleeve panels stay separate from LiftDriver and the normalized shirt travel.
- CaseRecord.unnecessary_scans stores method bits. Matching images locate the site without changing exterior visibility.
- Visible findings need no film. Redundant imaging adds $12 and 1 suspicion once per method on the signed invoice.
- In Stage 5B.2 lighting.rs set the OP key to 42,500 and CLOTH at #C6C4BA. Each room uses one shadow key.
- rhythm.rs samples a 384-point ring at 84 Hz. Seeded intervals, respiration, signal noise and shape vary by beat.
- BPM averages three intervals. Its trend, pressure drift and oxygen flicker share the same beat clock.

- The compact top strip shares click bounds with its painted buttons. Only the monitor shows full vitals.
- OP uses a 384×120 wide face with an independent 384×36 trace. Exam retains the 224×20 trace. Site bars pair NORMAL, ! CHECK and !! URGENT with distinct fills.
- Verify stays idle while reading, choosing a site or checking film. Only skippable prep steps offer SKIP.
- Sweep both sides with the swab. The 64×20 Wash counts only reachable cells. At 90% it fills the skin layer. The prop and beveled rim use separate opaque meshes.
- Hold LMB to carry the forceps. Hold RMB on the prop and pull slowly right or up. Repeat for a second fragment if present.
- Closure frames the seat automatically. Select SUTURE KIT or BUDGET KIT. Click either rim dot and its opposite or drag between them. Invalid pairs reset selection. Esc returns to Overview and retains finished stitches. Select Patient to resume.
- seam.rs uses direct pair indexing and a bit mask. fx.rs pools six links per pair, the preview and the holder at spawn. The rims draw together as links follow. After the last stitch the view holds for 0.78 s and returns to Overview. Select Patient and hold the dressing over the centre.
- Tools avoid the head. Releasing across the field sets tools aside at the foot end until they are returned.
- Tool count reads outstanding items from the bench. Dashed bays mark tools out, solid bays mark returns.
- Return all tools and let vitals settle to open the report. Elapsed recovery time alone never logs a count error.
- Monitor percentages stop at 100. Overtime still affects scoring. The report labels peak loss and uses elapsed time plus delays.
- The A+ to F report shows prep, accuracy, time, pay and suspicion. CaseRecord.receipt guards the Career commit.
- USE SURGICAL TOWEL helps control loss. SWAP SURGICAL TOWEL replaces it at saturation. LOSS FX OFF hides the schematic effects.

## Stage 5C verification

- `cargo test --locked op3d::` covers the wash transition, marker and blade passes, projected anchors, camera reset, patient identity, locked bays, room isolation, invoice and refill. All 62 passed. The full suite retained the two existing stock assertions in src/tests.rs at lines 2004 and 2082.
- `cargo check --locked` and the release build passed. Classic 2D `--smoke-test` exits with code 1 on this build and on 2b04d9b. The baseline reached Work with film packed and spent €38 against its €14 assertion.
- A temporary save-isolated Bevy capture run on Iris Xe checked the hub, Exam header, washed external bolt, marker, mid-drag scalpel, post-access prop, 2/5 stitches and the outcome notice. The last 1280×720 debug captures sampled 61–69 FPS in the OP views. These are individual samples. The capture code and images were removed.

## Stage 5B.2 verification

- Temporary save-isolated Bevy captures at 1280×720 covered the external sleeve and wash, lifted internal case, pre- and post-access views, and two of five sutures on the torso and a narrow arm. Release HUD samples on Iris Xe showed 60 FPS. These are spot checks. The permanent --smoke-test still covers classic 2D.
- Run `cargo test --locked op3d::` for the registry, routing, wash, projected rim hits, gesture validation, progressive width, recovery and camera tests.

## Stage 5B.1 verification

- Debug captures at 1280×720. BIG ARMS covered 95 FPS / 10.5 ms, lifted 88 FPS / 11.4 ms.
- Pale forearm mid-wash 76 FPS / 13.2 ms. Surgical drape and surgical towel after impacts 69 FPS / 14.6 ms.
- Wide OP monitor 360P 83 FPS / 12.1 ms, expanded 270P 86 FPS / 11.6 ms. Both fill the bezel.
- One fit recheck on BIG L-ARM. Large ring sits inside the lips and matches Exam. OP 69 FPS / 14.4 ms.
- These are HUD samples. The FPS system runs in both builds. Release was not benchmarked separately.

## Next steps

- Add LiftDriver::DragVertical to the normalized garment state. Connect interactive clinic upgrades to room tiers. Expand the Wartezimmer and KlemmOS in later passes. Restore parked procedures only with their full kits.
- Review scheduled 60+ joint replacement, colleague dialogue, SFX and balance imports and room .glb swaps separately.
