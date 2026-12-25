# Long-term backlog

## Night Shift / Clocking Off & After-Hours Clinic Upgrades

Backlog only. After treating the third patient, the doctor could flip the street sign to CLOSED or punch a timeclock. Let the day cool into a quiet, dim clinic with pools of working light. Stay in the same walkable building.

Give the player a short physical preparation round. Install the day's purchased equipment, take boards down and repair broken panes, unpack outside black-market deliveries, mop blood evidence and set out tomorrow's trays. Persist completed work so the morning clinic looks different. Keep ownership and the single daily settlement authoritative even when the player skips the evening. No night phase or extra financial charge runs today.

## More Interactive Physics Objects & Tactile Clinic Clutter

The [carry guide](BLACK_MARKET_AND_CARRY_BIBLE.md) covers working packages, loose medicaments and portable Office pieces. Extend those grips to rolling carts, clipboards, bottles and trays.

Use the current ClinicPropAnchor and furniture bounds as placement and reset data. Split an individual moving mesh from its startup batch when needed, replace its static blocker with a Rapier3d RigidBody::Dynamic and matched simple shapes, then drive the rendering from that body. Give carts constrained wheels and use a damped grip, speed limits and sleep thresholds. Preserve the walking collision mask and keep clutter out of surgical picking. Test a blocked door and a dropped item before expanding the set.

### Carrying and carts

The [movement contract](MOVEMENT_AND_CAMERA_BIBLE.md) defines the right-glove CarrySocket and PlayerMovementState. Keep the current swept grip for hand-held props. Keep the held object out of the owner's collision mask. Reserve group 3 for loose items and carts and use bounded pushes outside the walking solver to avoid feedback jitter. Keep the instrument worlds separate. Networking remains deferred.

## Working Dot-Matrix Printer

A print command could wake the blue sideboard printer. Advance a continuous sheet one line at a time, flex it over the roller, then leave a perforated edge in the outbox. Let the doctor tear off a readable day summary, audit subpoena or supply invoice with F. Carry, inspect and file the sheet like any other desk object. Reprints must never settle a day or charge an invoice twice.

## Random Police / Board Auditor Inspections

During a shift, a police cruiser or County Health inspector could arrive outside without an appointment. Signal the visit through the window and give the player a fair chance to respond. Inspect visible contraband crates and loose street cash in the clinic. Use the actual storage layout and log each finding once. Keep the entrance, deliveries and active treatment accessible throughout. These visits and physical cash remain future work.

## Other possible work

Further visitor types, inventory ordering, multiplayer and character voices require separate design passes. Keep local camera and cursor state independent of authoritative admissions and billing.
