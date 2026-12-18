# Complications | Medical game design V2

**Current direction · December 2026**
Complications is a physics-based doctor and hospital management game set in St. Klemm. You run a slightly absurd night clinic. People remember how you treated them. What you can do tomorrow depends on whom you accepted, what you learned with your hands and how you spent the proceeds.

Use this document for design intent. [Development progress](DEVELOPMENT_PROGRESS.md) records what ships, what remains an idea and how to verify the build. The [superseded proposal](archive/night-cart/original-design.md) is retained for historical context only. Its implementation and roadmap are retired.

## 1. What should keep the player coming back?

One patient should give the player a reason to take the next one. A doctor who spots a second moving signal gets to use that measurement a minute later. A player who loses a shard has a chance to rescue the case. Good ward service can bring that same patient back with a very specific complaint. An investment should make the next shift feel different under the mouse.

Keep the doctor's desk, the waiting room, the instrument shelf, investigations, operations, the ward, rehabilitation, staff and the accounts. Office clutter should be playful and useful. The file chooses a patient, the clock opens the accounts, the badge leads to staff and the globe shows the next objective. Keep a direct route for returning players. Avoid extra travel and repeated confirmations.

The game speaks German. Aim for dry warmth, pixel portraits, a rain-streaked skyline, warm desk lamps and the sound of the night shift. Let the hospital's bureaucracy, the equipment and impossible symptoms carry the jokes. Give each patient a face and a reason to care about the outcome. Keep every examination and treatment a clearly invented rule involving stylized limbs, lights, signals, elastic catches or fasteners. This is entertainment with no clinical instruction.

| Time horizon | A question the player can answer |
| --- | --- |
| First 30 seconds in the OP | Where do I grab, which part of the tool works, and how do I know it worked? |
| One case | Was that extra measurement worth taking? Can I still rescue a slip? |
| One night | Which three patients should I take, and can I afford an improvement after the fixed costs? |
| A few shifts | Should I open another specialty, hire Mia, invest in a project or pay down the loan? Who will return? |
| A career | What kind of hospital did I build, and can it operate independently? |

## 2. Research that changes the design

The evidence below comes from documented gameplay sequences, developer accounts, reviews and individual player reports. Player comments illustrate different experiences. They don't establish how often those experiences occur. I did not personally play these comparison games or measure their retention.

| Evidence | What to take into Complications | What to leave behind |
| --- | --- | --- |
| In [Teardown’s design notes](https://blog.voxagon.se/2020/11/05/teardown-design-notes.html), Dennis Gustafsson describes failed prototypes, unrestricted preparation, a player-triggered challenge and saves during preparation. Even a larger level can make preparation tedious. | Separate playful setup from a short commitment. Let the doctor compare files, practice a tool and deliberately begin the examination. | Long walks, forced speed throughout the shift and a reset of the whole night after a mistake. |
| [PlateUp!’s creator](https://news.xbox.com/en-us/2024/02/16/plateup-combining-kitchen-chaos-and-management/) describes starting with one dish, moving appliances and later choosing menu complexity or customer pressure. A [Steam player review](https://steamcommunity.com/id/SappyZoe/recommended/1599600/) singles out layout ownership and limited space as the pleasure and constraint of automation. | Offer control over the next complication. Offer more cases than available appointments. Give players a choice between making a risky procedure easier and opening another specialty. | Co-op throughput tuned for several hands. One player must always have time to think. |
| A [Hardspace: Shipbreaker gameplay walkthrough](https://www.gamespew.com/2022/09/how-to-depressurize-a-ship-in-hardspace-shipbreaker/) shows a scanner changing the plan when adjacent compartments differ. [PC Gamer’s hands-on review](https://www.pcgamer.com/hardspace-shipbreaker-review/) describes salvaging individually valuable parts and preparing for risky extractions. | A scan should reveal a property that changes where the player puts something. Save partial successes when the rest goes wrong. | A mandatory scan whose only outcome is permission to continue. |
| [Tamaster’s player review](https://steamcommunity.com/id/tho545454/recommended/1161580) values precision and tangible tool upgrades but reports unclear story progress. [Another experienced player](https://steamcommunity.com/id/leosefcik/recommended/1161580) enjoys discovering routes yet finds the late game repetitive once hazards and tools are familiar. | Show the next specialty and how to unlock it. Let a familiar patient come back with a new problem caused by the previous treatment. | More health bars, more identical pieces or a bigger debt as substitutes for mastery. |
| In [PC Gamer’s Two Point Hospital review](https://www.pcgamer.com/two-point-hospital-review/), reputation attracts patients, putting pressure on shared diagnosis capacity. The player’s earlier success creates the next management problem. | Successful care earns a return visit. Choosing that person means leaving another file for a later shift. | Punishing success with unavoidable extra work. Cap the shift and let players decline. |
| [Factorio’s developers](https://www.factorio.com/blog/post/fff-361) explain why they combined tips and playable mini-tutorials, using prerequisites and player actions to surface relevant lessons. | Use the same interaction state for the marker, the help animation and practice. Offer help after a specific mistake. | A front-loaded manual or two conflicting help systems. |

**Make the comparison at the point of decision.** The [PlateUp! preparation screen](https://www.plateupgame.com/screenshots/BuildTime.png) places expected demand, resources and possible changes together. In Complications the intake cards show the fee, required device, cost and available slots together. Hover gives a specific risk or opportunity and the cash remaining after investigation. Put the effect of an installed upgrade on the instrument or the ward itself.

The transferable finding is that a problem must survive long enough for the player to form a theory, change something and see the difference. Keep the same case and objectives across retries. An upgrade can give the player another way to control that problem. Automating every interesting gesture would erode the reason to improve.

## 3. The playable shift

### Admit one person at a time

Start a career, read the letter, choose a duty and pick up the file on the doctor's desk. Offer three scheduled patients and a fourth alternative. Specialist referrals can expand the list to six. Exactly three can be settled in a night. A referral competes with the other files, so accepting an interesting case has a real opportunity cost. Keep the three original appointments available if the player just wants to get to work. A patient may be declined by taking a different case. No passive penalty for declining ordinary referrals.

The first career night offers an open seam, an X-ray case, an injection and a routine alternative. Later shifts use the seeded case generator. A file carries the person, complaint, VIP status, procedure, layout, objective and any job targeting that person. Moving it up the list must preserve all of these. Commit the order on admission. After paying a case premium, lock the case until settlement so a reload cannot transfer the premium to someone else.

| Intake | Base fee | What the player weighs |
| --- | ---: | --- |
| Standard | 92 | A routine order starts immediately. A diagnostic file takes time and a scan fee. |
| X-ray | 114 | Pull the carriage across the image and interpret the shapes before a two-part procedure. |
| Follow-up | 132 | A named patient returns with a symptom connected to yesterday's treatment. |
| Echoambulanz | 138 | Find a moving second signal or take a short reading and manage the cooling pack. |
| Splitter-OP | 168 | Handle heavy glass under tension, choose a release point and manage closure risk. |

Add 52 for the original VIP file wherever it appears. The displayed intake amount already includes this. Keep base, diagnostic expense and possible performance rewards distinct. Cards should reveal the problem's character without giving away the diagnosis. Retain the patient's own words and the physical device as the focus inside the OP.

### Examine, decide and operate

1. **Find the active device.** Highlight the actual device in its current position. Allow a click or a drag to the marked area and keep a matching button for accessibility. Already prescribed simple cases can start directly.
2. **Make the examination matter.** On a probe case, hover the working head over the first signal. Hold the secondary control during that first reading for a quick result. Complete both for a one-impact buffer. On Echo cases the second signal drifts. A full measurement freezes the two sites for cooling and prepares a double pack. A short reading trades those benefits for time. Standard unscanned diagnosis is still available only where the original case allows it.
3. **Read the result.** X-ray shapes distinguish glass and fractures. Blue and violet findings point to different fictional instruments. A wrong glass or fracture interpretation costs stability and pay, then a senior doctor redirects the case. A mistaken color selection gets an immediate cue and can be retried. Preserve the opportunity to finish.
4. **Choose a method.** A primary open seam accepts two quick strips or three tensioned clasps for an extra 24. A fracture keeps the player's actual accepted splint position and angle when locating both pins. In a glass case the player can carry pieces into the tray or release them into an installed suction funnel. A heavy piece should visibly lag behind the jaws. Credit a piece only when it reaches the tray.
5. **Respond to a complication.** A lost fragment still has to be retrieved. Normally the extraction ends with two patches. An unprotected loss requires three clasps instead, without a premium for causing a complication. Mia covers one loss. Make the impending change visible immediately. Preserve completed steps through tool recovery.
6. **Finish care.** Deliver requested items in care duty or assemble a weight order in administration. A self-completed station pays a premium. A courier can save time, with a fee and no premium or return appointment. The bill previews regular care, fictional referral options and their consequences. The music rehab offer fits a singing closure or Echo case. Rehabilitation currently remains a decision at billing. Physical follow-through is a later milestone.
7. **Give the person a future.** Once per night, the first eligible regular bill after hands-on aftercare schedules a return for the following night. Require correct treatment, at least 70 stability and at least 70 satisfaction. A return replaces the alternative file, never adds a fourth shift slot and cannot book itself again. A missed invitation expires. Keep the prior procedure with the portrait. A humming strip, singing clasp, flashing splint, steaming serum or violet ice aftermath should suggest why the patient remembers this particular doctor.

### Make feedback legible

Keep the tool and the active target in view together. Start with a moving mouse button, a ring around the grip and a short verb. After pickup, guide the working tip to the current target. Give a separate cue for squeeze, hold, release, rotation or waiting. A ring filling, a retaining click, a check mark and a changed physical state should agree. Use both shape and color. The sound of tension should be distinguishable from a bump and a successful latch.

Help should react to the missing action. After hesitation on a new tool or a missed attempt, show a short motion in the scene. Retire that demonstration after success. Keep essential markers and recovery available. H pauses for the current tool's animated instructions, F1 opens practice, F2 controls guides and zoom, R recovers tools and Tab returns to the OP. Guide and interaction must use the same target, tolerances and screen transform. Test with sound off and again with guides off.

## 4. Hospital development and money

Use existing thresholds and bank balances so an established clinic still matters. The player chooses how to develop across several commitments.

- **Diagnostic route.** Depot I costs 90, adds a visible monitor, opens Echo referrals and lowers investigation costs by 6. The next level removes the X-ray surcharge. A full exam offers an advantage over buying speed from the express lab.
- **Surgical route.** Werkstatt I costs 125, adds suction equipment, opens heavy-glass referrals and reduces breakage costs. The funnel also works in ordinary extractions. Further upgrades protect a collision and then cover repairs.
- **Care route.** Improve comfort and ward service, pursue repeat visits, hire Mia after promotion or invest in projects. Mia supplies a second cold pack and covers the first dropped piece per case. She costs 42 per shift before the final secretariat upgrade. Dismissing her after she worked cannot erase wages.
- **Management route.** Budget for service, complaints, repairs and staff, choose shifts in either career track, pursue public objectives and use surplus for projects or extra repayments. Duties change play at the station. Rank thresholds at 2, 6, 12 and 24 reward sustained good care or regular administration. Keep debt and optional noir contacts as story pressure. Only breaking an accepted promise costs faction standing. Running a public clinic must remain viable.

**A first-night decision.** The standard career opens with 165. Buying the Depot leaves 75. A probe now costs 6, leaving 69 before settlement. An Echo case with a base of 138 therefore contributes 132 before performance rewards and hospital expenses. Buying the workshop instead leaves 40. Its referral earns 168 less the 18 X-ray charge, with a heavier physical challenge. Neither purchase pays the rent on its own. Standard rent and wages are 145 and 125, plus a 100 career installment, before complaints or staff. Show the predicted cash after obligations in the ledger.

Use short and long goals together. A voluntary per-patient challenge pays 12 once. Two qualifying treatments toward the rotating night objective earn 80 and one permanent star. The express lab, courier and precision exam unlock at one, two and four stars and cost 150, 240 and 380. The exam adds a demanding optional target of 90 stability in 45 seconds for 65. Later, compare six shifts of net balances and decide when to make extra repayments. Debt starts at 10,000. The current win is ownership at zero debt. A distinctive clinical reputation and a visible department history should eventually make that ownership feel earned.

## 5. Preparing for a patient at the office PC

The next patient gives the computer its purpose. A doctor who anticipates a difficult moving signal can pay for a linked reading, spend time getting the second sample by hand or take the quick result. There is always a standard route through treatment. Opening the desktop, ordering stock and visiting the cellar are optional.

**KlemmOS.** Use the computer or keyboard in the office, or the Klinik-PC shortcut. Keep clickable pixel icons, the night skyline and a taskbar. An application has a title bar, a minimize control and a close control. Esc closes an active window, then leaves the desktop. Existing tactile shortcuts to the book, personnel and patient files stay available.

| Window | Decision with a consequence |
| --- | --- |
| Finanzen | Compare patient income and stock spending with rent, wages, penalties and the next loan payment. The forecast assumes no further cases. |
| Klinikbau | Select a project and inspect its benefit, price and projected balances before buying. The new Kühlregal costs 72, turns the boarded lower rack into two additional bays and extends new legal stock by one night. |
| Bestellungen | Compare a proposed pack with an eligible file, remaining funds and free space. A legal order arrives in a free shelf bay immediately. |
| Schwarzmarkt | Nachtfalter offers short-dated fictional stock. The exact risk is quoted before checkout and applied immediately, even if the package goes unused. |
| Kontakte | Call Mia to change staff duty, open either supplier, or review career contracts and the once-nightly audit. Keep the existing promise and reputation rules. |
| E-Mail | Three live notes cover intake and returns, stock and expiry, and the forecast. Each leads straight to the relevant decision. No inbox maintenance or fabricated unread count. |

**The cellar.** The side door and the office case lead to one small physical room. Inspect a package, lift it, swap shelf positions or place it on the illuminated OP tray. A ticket button is an alternative to dragging. A package on the tray reserves its original slot, so unpacking always works. A second prepared item replaces the first. The old one stays in stock. Shelf assignments persist. Missing the destination restores the last placement without destroying an expensive item.

| Fictional pack | Clinic / Nachtfalter | Actual effect |
| --- | --- | --- |
| Echo-Film | 14 / 5 | Hold the probe steady at signal one. A linked ring measures signal two simultaneously. The complete result gives the existing impact buffer and transfers the signal positions to cooling. A lab shortcut bypasses the film. |
| Frostkern | 10 / 3 | Completing the first cooling target leaves enough cold for the second. The player still controls both placements. Mia or a full survey provides the same benefit and preserves the pack. |

New and migrated clinics receive a sample film. Standard deliveries remain valid through the next night, or through two more nights with the insulated rack. Night stock expires after the current night. Its base suspicion cost is 22, reduced by existing administration rules. The supplier refuses an order that would immediately close a career or violate a trade embargo. In free play the existing inspection threshold can trigger a fine. Actual effectiveness is predictable. Mark expired stock with a red cross, keep it out of the OP and provide disposal from the ticket.

The intake screen marks suitable patients. On a matching task, teach the changed movement, show the active supply and acknowledge successful use. Consume one unit at settlement after activation, including when a later step fails. A preview, incompatible case or abandoned attempt before activation must preserve the unit. Stock cost is paid on ordering and must never be subtracted again at billing.

## 6. Implementation constraints

- Stay with the existing Rust binary, Bevy 0.20.1, bevy_rapier3d 0.37 and Rapier 0.36.1. Preserve the 640×360 canvas, shared mouse mapping and 120 Hz physics steps. Retain room gravity and planar instrument motion. Use forces and real contact for active challenges. Credit completions once. Keep bounded offsets and reachable layouts.
- Keep one active treatment simulation. Use simple instrumentation and existing sprites for changes to the room. Keep active hints cheap and avoid extra render passes, background simulations and unbounded particles. Verify performance on the intended low-end hardware before making frame-rate claims.
- The roster determines which clinical file is current. The counter determines how many places remain. Never use queue position as a person's identity. Maintain old save readers. Save committed changes and one-time premiums, with no serialization of a live Rapier scene. Reloading restarts a pending case at the desk. A bill preview cannot mutate money, visits, progress or story.
- Model history only where it affects the next decision. Show the promised return, cost of accepting it and how to decline. Keep physical interventions inside the ordinary clinic. Add a new room when its layout introduces an actual decision.

## 7. Milestones and acceptance gates

| Order | Playable result | Evidence required before expanding |
| --- | --- | --- |
| M1. Restore the hospital and admit patients | Main launch, office, roster, ward, management and original practice share one game. | Choose out of order, reload, finish three cases and verify identity, fees, VIP, contracts and premium ownership. A career ignoring faction work must survive financially viable nights. |
| M2. Make clinical decisions physical | Short and full readings, two closure routes, pin placement, dropped glass and a safe recovery. | Drive actual tools with fixed-step input. Prove a different physical outcome from the previous action. Verify no payment for an accidental complication and no instant suction credit. |
| M3. Make investments matter tomorrow | Two specialty services in the existing OP, visible equipment, staff intervention, a named follow-up and a legible bill. | Buy each upgrade with real funds, compare the procedure before and after purchase, handle a loss with and without Mia and revisit a saved patient after a whole shift. |
| Preparation. Office to OP | A single working path through both supply routes, the physical rack and an existing case. | Launch into the clinic, order and stage an item, reload, use it during treatment and reconcile the bill. Verify capacity, expiry, blocked orders, shared staff and construction actions, and Esc at every layer. |
| M4. Validate comprehension and replay | Tune the first three nights with new players. | Observe whether players pick a file, find the grip, recover a slip, explain a deduction, pick an upgrade and recognize a return without verbal coaching. Compare early Depot, workshop and care strategies. Check frame times and pointer latency on low-end hardware. |
| M5. Extend rehabilitation and specialist practice | Add one physical rehab decision to the existing ward and one condition that reuses its outcome. | A saved result must change a later movement or choice. Offer a viable alternative, preserve short shifts and keep declined work optional. Test both outcomes and save migration before adding more cases. |
| M6. Develop a recognizable institution | A first dedicated room with an assignable staff duty, specialist milestones and a visible history of patients helped. | Compare two hospitals with similar earnings. Their rooms, tools, staffing choices and patients should play differently. Preserve a viable generalist career. |

The office and supply slice precedes M4. Include it in the first-time playtest, especially whether the doctor understands which patient will benefit. Treat M4–M6 as future work. Stop adding content if a player cannot identify the next gesture, if every strategy converges on one mandatory purchase or if resets become more profitable than finishing a difficult case. Fix that specific friction first.
