# Clinic storage and carry · Stage 3B

## Three steps

1. **Physical handling, this pass.** Bring marked fictional supplies in from the exterior pad, open doors, stack them on concrete or pay for reliable storage. A box represents four abstract units. No sales or use in treatment.
2. **Future inventory.** Reuse the stock ledger for ordering and clinical consumption. One crate = four doses. A sealed box and a single use are different units. Charge and consume once at their respective boundaries. The intended tension is keeping scarce fictional resources available for care versus committing them to future requests.
3. **Future encounters.** Visitors and inspections may read the same physical placements and remaining counts. Keep encounter decisions separate from item handling and the day ledger. No visitor simulation or inspection logic in Step 1.

## Handling contract

- Only focused FirstPersonRoam controls world props. Aim within 2.8 m. F grabs or drops, RMB tosses. E keeps door and station ownership unless an eligible box targets a free rack opening. Release on loss of camera ownership, focus or opening F9. Keep surgery's RMB forceps independent.
- CarryableProp holds the label, response, reach, rack compatibility and impulse. SupplyCrateData adds the fictional SKU and remaining doses. The plain carton needs only the physical contract. The glove's CarrySocket is a target for damped, capped velocity. Never parent or warp a carried body to the camera. Release a stretched grip beyond 2.2 m. Allow a newly grabbed centre up to 0.20 s to enter range because the 2.8 m ray measures to the nearest face.
- Group 3 props collide with each other and the shared group 1 building geometry. The group 2 doctor only sees the building. Keep body simulation independent of changes to the KCC and the OP instrument worlds.
- Loose items tumble, collide and sleep. Each purchased ShelfSlot can own one entity. A rack placement requires an unobstructed bay. Seated items are KinematicPositionBased. F clears ownership and restores Dynamic. Never bill for dropping, retrieving or tossing.
- Use the actual storage interior in [the floor plan](CLINIC_LAYOUT_AND_FPS_BIBLE.md) for is_inside_secret_room. Future stock and inspection queries should use the current physical centre regardless of shelf ownership. The Office, delivery mat and Reception are outside the zone.
- Use [the Office handoff](BLENDER_ASSET_HANDOFF.md) for the shared south wall. Keep signs, colour bands and lettering matte and legible. Never add locator arrows.

## Playable limits

- SED-X uses a sage-blue band. COAG-V uses rust amber. Both start at 4/4. The empty taped carton can be carried and thrown but cannot be racked. Lettering and geometric bands are baked at startup.
- Step at 90 Hz with up to 100 ms of accumulated time. A box targets the forward glove with 0.23 m reach beyond the grip. Limit speed to 8.5 m/s and angular speed to 7 rad/s. A supply box weighs 1.4 kg and gets an 8.4 N·s impulse. The carton weighs 0.44 kg and gets 3.4 N·s. Use CCD and keep all doors solid to props until the leaf has moved clear.
- The storage rack costs $80 through the normal upgrade registry, bit 16. The PC and day sheet share the purchase. Defer fitting if a person or pile would intersect the hardware. Six slots sit at X 4.11, 4.91 and 5.71, Z 12.18, over the 0.40 and 1.10 m boards. Aim at an opening above the marked lip. Move to the approach point under velocity control. A blocked insertion must time out, leaving the player holding the item.
- F9 queues one outside delivery per press or previews the shelf state. Preview never spends money or changes the save. The pool holds eight of each supply type and one carton. Both starter supplies sit outside. The empty carton starts in storage. Deliveries and placements last across shifts in the current session. New Game restores the starter pool. Reloading a save restores purchased hardware and starts a fresh pool. Persisting physical inventory belongs to Step 2.
