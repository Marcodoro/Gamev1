# Minor Complications · Stage 5B.1 · Minor_Complicationsv0.9.8.2 (If you are reading this as an AI update the version from 0.9.x.x to 0.9.x+1.0 for whole stages and for B stages 0.9.x.x+1 and dont delete this message please)

See [UI design principles](UI_DESIGN_PRINCIPLES.md) and [archived tools](ARCHIVED_TOOLS.md).

## Play

- Office → Exam → Patient. Click the shirt or LIFT SHIRT, then CONFIRM FINDING when visible. The clipboard takes the selected site.
- For imaging, open the Exam monitor. Select a site, then X-RAY. The result names the scanned site. Other sites are clear.
- The ultrasound probe locates the object when steady. The worn probe can drift or fail to catch.
- Use the clipboard to interview, select the treatment site and kit, then SEND TO OP. Keep billing and age checks intact.
- Direct OP opens practice with a borrowed kit. PREVIEW has a separate ledger. Clinic invoices post once.
- Hold the tool on the top strip and drag it to the site, or pick one from the prep table and hold T to transfer.
- The left handle exposes the cheap drawer. Q/E turn, T carries back. Esc/RMB returns to Overview. Debug N rerolls.
- SCROLL and Z keep anchored zoom. RES 270P and 360P use square pixels. FPS / ms is on by default in debug and release.
- Keep UNLIMITED_CASH enabled in both builds until explicitly disabled by the user. €99,999 refills without replacing saved cash.

## Active case and equipment

- Foreign Object Retrieval is the only active treatment. Exam retains imaging and referral.
- The proper tray has antiseptic swab, forceps, closure strips and sterile dressing.
- The drawer has budget wipe, loose pliers, weak tape and off-brand pad.
- Edit tools.rs CATALOG, PROPER, WORN and RELIABILITY for the pairs and seeded catch, speed, stress and drift.
- cases.rs REGISTRY draws eligible nonempty templates by tier (55 / 30 / 15), then by weight. Age is rolled first.
- Heat and shoulder rows have zero weight and no template until complete kits return. Scheduled cases can use min_age Some(60).
- Rerolls reject the last case, zone and size combination. Object shape, angle, seating, budget and extra fragment vary by seed.

## Stage 5B.1

- garment.rs mounts UpperTop on the breathing torso. Toggle gathers it at the collar over a plain matte liner.
- Set lift travel, SPEED and PICK_PAD there. Future drivers can feed the same Covered / Lifted(t) / Removed states.
- cases.rs CaseVisibility allows visible limb findings, torso findings at 0.7 lift, or RequiresImaging.
- Visible findings need no film. Redundant imaging adds €12 and 6 suspicion once per method on the signed invoice.
- lighting.rs caps the OP key at 46,000 and CLOTH at #C6C4BA. Each room uses one shadow key.
- rhythm.rs samples a 384-point ring at 84 Hz. Seeded intervals, respiration, signal noise and shape vary by beat.
- BPM averages three intervals. Its trend, pressure drift and oxygen flicker share the same beat clock.

- The compact top strip shares click bounds with its painted buttons. Only the monitor shows full vitals.
- OP uses a 384×120 wide face with an independent 384×36 trace. Exam retains the 224×20 trace. Site bars pair NORMAL, ! CHECK and !! URGENT with distinct fills.
- Step 1 stays idle while reading, choosing a site or checking film. Only skippable prep steps offer SKIP.
- Step 2 sweeps tools.rs SWAB_RADIUS over a 64×20 coverage mask. fx.rs blends amber onto the cached surface and fills at 90%.
- Step 3 has a bevel and raised lips. Tune SLOT_HALF, SLOT_OFFSET and RIM_DEPTH in fx.rs. Grip the prop and pull steadily. A second fragment has its own seat.
- Step 4 uses four snapping strips followed by a broad central pad hold. Completed slots survive a retry.
- Tools avoid the head. Releasing across the field sets tools aside at the foot end until they are returned.
- Step 5 reads outstanding items from the bench. Dashed bays mark tools out, solid bays mark returns.
- Return all tools and let vitals settle to open the report. Elapsed recovery time alone never logs a count error.
- Monitor percentages stop at 100. Overtime still affects scoring. The report labels peak loss and uses elapsed time plus delays.
- The A+ to F report shows prep, accuracy, time, pay and suspicion. CaseRecord.receipt guards the Career commit.
- loss.rs pools 48 drops and 40 persistent drape marks. Tool ends keep their stain for this patient, even after return.
- USE TOWEL helps control loss. SWAP TOWEL replaces saturated cloth. LOSS FX OFF hides the schematic effects.

## Verification

- Debug captures at 1280×720. BIG ARMS covered 95 FPS / 10.5 ms, lifted 88 FPS / 11.4 ms.
- Pale forearm mid-wash 76 FPS / 13.2 ms. Drape and absorbent cloth after impacts 69 FPS / 14.6 ms.
- Wide OP monitor 360P 83 FPS / 12.1 ms, expanded 270P 86 FPS / 11.6 ms. Both fill the bezel.
- One fit recheck on BIG L-ARM. Large ring sits inside the lips and matches Exam. OP 69 FPS / 14.4 ms.
- These are HUD samples. The FPS system runs in both builds. Release was not benchmarked separately.

## Stage 5C

- Playtest handling, time pressure and return clarity. Restore parked procedures only with their full kits.
- Review scheduled 60+ joint replacement, colleague dialogue, SFX and balance imports and room .glb swaps separately.
