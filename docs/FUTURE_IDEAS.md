# Long-term backlog

## More Interactive Physics Objects & Tactile Clinic Clutter

Future work can let the player grab, nudge, knock over or throw objects in every room. Start with rolling carts, clipboards, pill bottles, chairs, trash bins, trays and desk clutter. Keep the current pass static.

Use the current ClinicPropAnchor and furniture bounds as placement and reset data. Split an individual moving mesh from its startup batch when needed, replace its static blocker with a Rapier3d RigidBody::Dynamic and matched simple shapes, then drive the rendering from that body. Give carts constrained wheels and use a damped grip, speed limits and sleep thresholds. Preserve the walking collision mask and keep clutter out of surgical picking. Test a blocked door and a dropped item before expanding the set.

### Carrying and carts

The [movement contract](MOVEMENT_AND_CAMERA_BIBLE.md) defines the right-glove CarrySocket and PlayerMovementState. A future grip can follow the socket with a damped constraint in world space. Keep the held object out of the owner's collision mask. Reserve group 3 for loose items and carts and use bounded pushes outside the walking solver to avoid feedback jitter. Keep the instrument worlds separate. There is no active pickup, throwing or networking system in this pass.

## Other possible work

Future visitors, inventory ordering, multiplayer and character voices require separate design passes. Keep local camera and cursor state independent of authoritative admissions and billing.
