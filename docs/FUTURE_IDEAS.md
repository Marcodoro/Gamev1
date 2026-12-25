# Long-term backlog

## More Interactive Physics Objects & Tactile Clinic Clutter

Future work can let the player grab, nudge, knock over or throw objects in every room. Start with rolling carts, clipboards, pill bottles, chairs, trash bins, trays and desk clutter. Keep the current pass static.

Use the current ClinicPropAnchor and furniture bounds as placement and reset data. Split an individual moving mesh from its startup batch when needed, replace its static blocker with a Rapier3d RigidBody::Dynamic and matched simple shapes, then drive the rendering from that body. Give carts constrained wheels and use a damped grip, speed limits and sleep thresholds. Preserve the walking collision mask and keep clutter out of surgical picking. Test a blocked door and a dropped item before expanding the set.

## Other possible work

Future visitors, inventory ordering, multiplayer and character voices require separate design passes. Keep local camera and cursor state independent of authoritative admissions and billing.
