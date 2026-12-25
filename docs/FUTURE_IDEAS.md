# Long-term backlog

## Night Shift / Clocking Off & After-Hours Clinic Upgrades

Backlog only. After treating the third patient, the doctor could flip the street sign to CLOSED or punch a timeclock. Let the day cool into a quiet, dim clinic with pools of working light. Stay in the same walkable building.

Give the player a short physical preparation round. Install the day's purchased equipment, take boards down and repair broken panes, unpack outside black-market deliveries, mop blood evidence and set out tomorrow's trays. Persist completed work so the morning clinic looks different. Keep ownership and the single daily settlement authoritative even when the player skips the evening. No night phase or extra financial charge runs today.

## More Interactive Physics Objects & Tactile Clinic Clutter

Stage 3B Step 1 implements the first carryable boxes in the [carry guide](BLACK_MARKET_AND_CARRY_BIBLE.md). Future work can extend the physical interaction to rolling carts, clipboards, bottles, chairs, trash bins, trays and desk clutter.

Use the current ClinicPropAnchor and furniture bounds as placement and reset data. Split an individual moving mesh from its startup batch when needed, replace its static blocker with a Rapier3d RigidBody::Dynamic and matched simple shapes, then drive the rendering from that body. Give carts constrained wheels and use a damped grip, speed limits and sleep thresholds. Preserve the walking collision mask and keep clutter out of surgical picking. Test a blocked door and a dropped item before expanding the set.

### Carrying and carts

The [movement contract](MOVEMENT_AND_CAMERA_BIBLE.md) defines the right-glove CarrySocket and PlayerMovementState. A future grip can follow the socket with a damped constraint in world space. Keep the held object out of the owner's collision mask. Reserve group 3 for loose items and carts and use bounded pushes outside the walking solver to avoid feedback jitter. Keep the instrument worlds separate. There is no active pickup, throwing or networking system in this pass.

## Other possible work

Future visitors, inventory ordering, multiplayer and character voices require separate design passes. Keep local camera and cursor state independent of authoritative admissions and billing.
