//! Reticle arbitration. One focus result supplies both the action and its label.
use super::*;

const CADENCE: f32 = 0.10;
const HOLD_DROP: f32 = 0.35;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stream {
    Stock(Place),
    Pour,
    Scoop,
}

#[derive(Default)]
pub(super) struct Controls {
    stream: Option<Stream>,
    delay: f32,
    hold_drop: Option<f32>,
    pub recoil: f32,
    pub use_e: bool,
    warning: Option<(&'static str, f32)>,
}
impl Controls {
    pub fn tick(&mut self, dt: f32) {
        self.delay = (self.delay - dt).max(-dt);
        self.recoil = (self.recoil - dt).max(0.);
        self.warning = self
            .warning
            .and_then(|(msg, left)| (left > dt).then_some((msg, left - dt)));
    }
    fn refuse(&mut self, msg: &'static str) {
        self.warning = Some((msg, 0.82));
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Target {
    #[default]
    Air,
    Occupied,
    Box(usize, Option<usize>),
    Bay(usize, Option<usize>),
    Loose(usize),
}
impl Target {
    fn pluck(self) -> Option<usize> {
        match self {
            Self::Box(_, v) | Self::Bay(_, v) => v,
            Self::Loose(id) => Some(id),
            Self::Air | Self::Occupied => None,
        }
    }
    fn scoop(self) -> Option<usize> {
        match self {
            Self::Box(..) => None,
            _ => self.pluck(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Pour,
    FillBox(usize),
    StockBay(usize),
    Blocked(&'static str),
}

// Cached in the native HUD. Never construct formatted strings in the simulation.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::op3d) struct Readout {
    sku: Supply,
    count: usize,
    hands: bool,
    open: bool,
    rack: bool,
    action: Action,
    take: Option<Supply>,
    scoop: bool,
    scoop_blocked: Option<&'static str>,
}
impl Readout {
    pub(super) fn write(self, s: &mut String, hit: Option<InteractableKind>) -> bool {
        let sku = self.sku.label();
        let _ = write!(s, "{sku} {}/{}   ", self.count, COUNT);
        if self.hands {
            if self.count == COUNT {
                s.push_str("HANDS FULL    ");
            } else if let Some(other) = self.take {
                s.push_str(if other == self.sku {
                    "[F] TAKE    "
                } else {
                    "OTHER TYPE    "
                });
            } else {
                s.push_str("[F] GATHER    ");
            }
            s.push_str("[G] DROP   ");
        }
        if !self.hands && !self.open {
            s.push_str("[LMB/R] OPEN");
            if self.rack {
                s.push_str("    [E] RACK CRATE");
            } else if hit.is_none() {
                s.push_str("    [F] DROP    [RMB] TOSS");
            }
        } else {
            match self.action {
                Action::StockBay(n) => {
                    let _ = write!(s, "BAY {n}/{COUNT}   [HOLD LMB] STOCK");
                }
                Action::FillBox(n) => {
                    let _ = write!(s, "BOX {n}/{COUNT}   [HOLD LMB] FILL");
                }
                Action::Blocked(why) => s.push_str(why),
                Action::Pour => s.push_str("[LMB] POUR"),
            }
            if let Some(reason) = self.scoop_blocked {
                let _ = write!(s, "   {reason}");
            } else if self.scoop {
                s.push_str("    [E] SCOOP");
            } else if self.rack {
                s.push_str("    [E] RACK CRATE");
            } else if hit.is_none() {
                if self.hands {
                    s.push_str("    [RMB] TOSS");
                } else {
                    s.push_str("    [R] CLOSE   [F] DROP   [RMB] TOSS");
                }
            }
        }
        if hit.is_some() && !self.rack && !self.scoop {
            s.push_str("   ");
            return false;
        }
        true
    }
}

fn other_sku(s: Supply) -> &'static str {
    match s {
        Supply::Sed => "HOLDING SED-X - DROP OR STOCK FIRST",
        Supply::Coag => "HOLDING COAG-V - DROP OR STOCK FIRST",
    }
}

impl CarryState {
    fn stationary(&self, i: usize) -> bool {
        let body = self.sim.body(self.items[i].body);
        self.packages.get(i).is_some_and(|p| p.open())
            && body.linvel().length_squared() < 0.04
            && body.angvel().length_squared() < 0.36
    }
    fn target(&self, eye: Vec3, dir: Vec3) -> Target {
        let (hit, limit) = self
            .sim
            .pick(eye, dir, self.held.map(|i| self.items[i].body));
        if let Some(i) = hit {
            if let Some(id) = i.checked_sub(CAP) {
                return match self.units[id].place {
                    Place::Loose => Target::Loose(id),
                    Place::Bay(j) => Target::Bay(j, Some(id)),
                    _ => Target::Air,
                };
            }
            if self.stationary(i) {
                // The rigid parcel envelope is deliberately solid. Only rays
                // entering through its open rim may select individual caps.
                let t = self.sim.pose(self.items[i].body);
                let inv = t.rotation.inverse();
                let p = inv * (eye + dir * limit - t.translation);
                let d = inv * dir;
                if p.y > HALF.y - 0.004 && d.y < -0.02 && p.x.abs() < 0.20 && p.z.abs() < 0.145 {
                    let cap = p + d * ((0.130 - p.y) / d.y);
                    let mut closest = 0.043_f32.powi(2);
                    let mut result = None;
                    for (cell, id) in self.packages[i].contents.0.iter().enumerate() {
                        let dist = cap.xz().distance_squared(cell_offset(cell).xz());
                        if id.is_some() && dist < closest {
                            closest = dist;
                            result = id.map(usize::from);
                        }
                    }
                    return Target::Box(i, result);
                }
            }
            return Target::Box(i, None);
        }
        let bay = self.slot_under_ray(eye, dir, limit);
        // Keep clear bay mouths available for stocking, even beside a
        // neighbouring row of bottles. A real direct hit was handled above.
        if let Some(id) = self
            .sim
            .assist(eye, dir, limit, self.held.map(|i| self.items[i].body))
        {
            match self.units[id].place {
                Place::Loose if bay.is_none() => return Target::Loose(id),
                Place::Bay(j) if bay.is_none() || bay == Some(j) => {
                    return Target::Bay(j, Some(id));
                }
                _ => {}
            }
        }
        if let Some(j) = bay {
            let slot = self.slots[j];
            if slot.occupied_by.is_some() {
                // A mouth alone can block stock, but cannot grant a pickup
                // through a board or beyond the actual reach of the reticle.
                return Target::Occupied;
            }
            // A whole bay remains a forgiving target. Verify sight and
            // reach to the item, including when aiming above a board.
            let ignored = self.held.map(|i| self.items[i].body);
            let visible = slot
                .loose
                .0
                .into_iter()
                .flatten()
                .map(usize::from)
                .find(|&id| {
                    let p = self.sim.body(self.units[id].body).translation();
                    self.sim.pick(eye, (p - eye).normalize_or_zero(), ignored).0 == Some(CAP + id)
                });
            return Target::Bay(j, visible);
        }
        Target::Air
    }

    fn destination(&self, source: Place, sku: Supply, target: Target) -> Action {
        use Action::*;
        let id = self.grid(source).first();
        match target {
            Target::Occupied => Blocked("BAY HOLDS CRATE"),
            Target::Bay(j, _) => {
                let g = self.slots[j].loose;
                if let Some(other) = g.sku().filter(|s| *s != sku) {
                    return Blocked(match other {
                        Supply::Sed => "BAY HOLDS SED-X",
                        Supply::Coag => "BAY HOLDS COAG-V",
                    });
                }
                let Some(cell) = g.free() else {
                    return Blocked("BAY FULL (10/10)");
                };
                let Some(id) = id else {
                    return Blocked("BOX EMPTY");
                };
                if !self.can_stock(j, cell, id) {
                    return Blocked("CLEAR BAY");
                }
                StockBay(g.count())
            }
            Target::Box(i, _) => {
                if desk_item(i).is_some() {
                    return Blocked("ITEM IN WAY");
                }
                if source != Place::Hands || i >= BOXES {
                    return Blocked("CRATE IN WAY");
                }
                let c = self.packages[i];
                if !self.stationary(i) {
                    return Blocked("NEED OPEN STILL BOX");
                }
                if c.sku != sku {
                    return Blocked("WRONG BOX TYPE");
                }
                if c.contents.free().is_none() {
                    return Blocked("BOX FULL (10/10)");
                }
                FillBox(c.contents.count())
            }
            _ if id.is_none() => Blocked("BOX EMPTY"),
            _ => Pour,
        }
    }

    fn rack_aim(&self, target: Target) -> Option<usize> {
        if let Target::Bay(j, None) = target
            && let Some(i) = self.held
            && self.items[i].prop.can_rack_on_shelf
            && matches!(self.items[i].state, PropCarryState::Held { .. })
            && self.slots[j].occupied_by.is_none()
            && self.slots[j].loose.first().is_none()
            && self.rack_path(self.items[i].body, self.slots[j])
        {
            Some(j)
        } else {
            None
        }
    }

    fn scoop_check(&self, i: usize, id: usize) -> Result<(), &'static str> {
        let c = self.packages[i];
        if !c.open() {
            Err("OPEN BOX FIRST [LMB/R]")
        } else if c.sku != Supply::of(id) {
            Err("WRONG TYPE FOR BOX")
        } else if c.contents.count() >= c.max_count {
            Err("BOX FULL (10/10)")
        } else {
            Ok(())
        }
    }

    fn readout(&self, src: Place, target: Target) -> Readout {
        let grid = *self.grid(src);
        let (sku, open) = if let Place::Box(i) = src {
            (self.packages[i].sku, self.packages[i].open())
        } else {
            (grid.sku().unwrap(), true)
        };
        let action = self.destination(src, sku, target);
        let mut scoop_blocked = None;
        let mut scoop = false;
        if let Place::Box(i) = src
            && let Some(id) = target.scoop()
        {
            match self.scoop_check(i, id) {
                Ok(()) => scoop = true,
                Err(why) if matches!(target, Target::Loose(_)) => scoop_blocked = Some(why),
                _ => {}
            }
        }
        Readout {
            sku,
            count: grid.count(),
            hands: src == Place::Hands,
            open,
            rack: self.aim.is_some(),
            action,
            take: target.pluck().map(Supply::of),
            scoop,
            scoop_blocked,
        }
    }

    pub(super) fn update_prompt(&mut self, eye: Vec3, dir: Vec3) {
        let target = self.target(eye, dir);
        self.aim = self.rack_aim(target);
        self.controls.use_e = false;
        self.stock_cue = None;
        self.prompt = if let Some(i) = self.held {
            match self.items[i].state {
                PropCarryState::Releasing { .. } => Prompt::Push,
                PropCarryState::RackSlide { .. } => Prompt::Seating,
                _ if i < BOXES => Prompt::Inventory(self.readout(Place::Box(i), target)),
                _ => Prompt::Holding { rack: false },
            }
        } else if self.cradle.holder.is_some() {
            Prompt::Inventory(self.readout(Place::Hands, target))
        } else if let Some(id) = target.pluck() {
            Prompt::Pluck(Supply::of(id).label())
        } else if let Target::Box(i, _) = target {
            let c = self.packages.get(i).copied();
            if let Some(item) = desk_item(i) {
                Prompt::PickUp(item.label)
            } else {
                Prompt::Grab(self.items[i].prop.item_label, c.map(|p| p.contents.count()))
            }
        } else if self.pending && world::is_inside_secret_room(eye) {
            Prompt::Obstructed
        } else {
            Prompt::None
        };
        if let Prompt::Inventory(ref offer) = self.prompt {
            self.controls.use_e = offer.scoop;
            if matches!(offer.action, Action::StockBay(_))
                && offer.open
                && let Target::Bay(j, _) = target
            {
                self.stock_cue = Some(j);
            }
        }
        if let Some((why, _)) = self.controls.warning {
            self.prompt = Prompt::Warning(why);
        }
        if let Some(t) = self.controls.hold_drop
            && t >= 0.075
            && self.cradle.holder.is_some()
        {
            self.prompt =
                Prompt::HoldDrop(self.cradle.contents.count(), (t / HOLD_DROP * 10.) as usize);
        }
    }

    fn cradle_take(
        &mut self,
        holder: Entity,
        id: usize,
        events: &mut MessageWriter<CarryJuiceEvent>,
    ) {
        let grid = self.cradle.contents;
        if let Some(s) = grid.sku().filter(|s| *s != Supply::of(id)) {
            self.controls.refuse(other_sku(s));
        } else if grid.free().is_none() {
            self.controls.refuse("HANDS FULL (10/10) - STOCK FIRST");
        } else if self.transfer(id, Place::Hands) {
            self.cradle.holder = Some(holder);
            self.controls.warning = None;
            events.write(CarryJuiceEvent::Gather(holder, id));
        }
    }

    fn fire(
        &mut self,
        stream: Stream,
        src: Place,
        target: Target,
        frame: GripFrame,
        events: &mut MessageWriter<CarryJuiceEvent>,
    ) {
        if stream == Stream::Scoop {
            if let Place::Box(i) = src
                && let Some(id) = target.scoop()
            {
                if let Err(why) = self.scoop_check(i, id) {
                    self.controls.refuse(why);
                } else if self.transfer(id, src) {
                    self.controls.warning = None;
                    events.write(CarryJuiceEvent::Scoop(self.items[i].entity, id));
                }
            }
            return;
        }
        let Some(id) = self.grid(src).first() else {
            return;
        };
        let action = self.destination(src, Supply::of(id), target);
        match (stream, action) {
            (Stream::Stock(destination), Action::StockBay(_) | Action::FillBox(_)) => {
                if !self.transfer(id, destination) {
                    return;
                }
                events.write(CarryJuiceEvent::Stock(id));
            }
            (Stream::Pour, Action::Pour) => {
                if !self.pour(id, frame) {
                    self.controls.refuse("MAKE ROOM TO POUR");
                    return;
                }
                events.write(CarryJuiceEvent::Pour(id));
            }
            (_, Action::Blocked(why)) => {
                self.controls.refuse(why);
                return;
            }
            _ => return,
        }
        self.controls.warning = None;
        self.controls.recoil = 0.08;
        if src == Place::Hands && self.cradle.contents.first().is_none() {
            self.cradle = default();
            self.controls.stream = None;
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Local input and typed feedback stay out of the stock model"
    )]
    pub(super) fn interact(
        &mut self,
        keys: &ButtonInput<KeyCode>,
        mouse: &ButtonInput<MouseButton>,
        holder: Entity,
        aim: Transform,
        frame: GripFrame,
        cradle_goal: Transform,
        dt: f32,
        events: &mut MessageWriter<CarryJuiceEvent>,
    ) {
        let grab = keys.just_pressed(KeyCode::KeyF);
        let drop_stack = keys.just_pressed(KeyCode::KeyG);
        let click = mouse.just_pressed(MouseButton::Left);
        let use_key = keys.just_pressed(KeyCode::KeyE);
        let toss = mouse.just_pressed(MouseButton::Right);
        let edge =
            grab || drop_stack || toss || click || use_key || keys.just_pressed(KeyCode::KeyR);
        if !keys.pressed(KeyCode::KeyF) || edge || self.cradle.holder.is_none() {
            self.controls.hold_drop = None;
        }
        if grab && self.cradle.holder.is_some() {
            self.controls.hold_drop = Some(0.);
        }
        if let Some(elapsed) = &mut self.controls.hold_drop {
            *elapsed += dt;
        }
        let target = if edge || self.controls.stream.is_some() {
            self.target(aim.translation, *aim.forward())
        } else {
            Target::Air
        };
        // PreUpdate offered E to the environment unless this grip reserved
        // it. Never take a second action if the player turned on that frame.
        let reserved = self.rack_targeted();
        let use_key = use_key && reserved;
        if use_key {
            self.aim = self.rack_aim(target);
        }
        if edge {
            self.controls.warning = None;
            self.controls.stream = None;
        }
        let source = if let Some(i) = self.held {
            if keys.just_pressed(KeyCode::KeyE) && !reserved {
                self.aim = None;
            }
            self.request(keys, mouse, holder);
            if i >= BOXES || !matches!(self.items[i].state, PropCarryState::Held { .. }) {
                return;
            }
            let lid = &mut self.packages[i].lid;
            if keys.just_pressed(KeyCode::KeyR) || (click && *lid == CrateLidState::Closed) {
                lid.toggle();
                events.write(CarryJuiceEvent::Flaps(
                    self.items[i].entity,
                    matches!(lid, CrateLidState::Opening { .. }),
                ));
                return;
            }
            if self.packages[i].lid != CrateLidState::Open {
                if (use_key && target.scoop().is_some()) || click {
                    self.controls.refuse("OPEN BOX FIRST [LMB/R]");
                }
                return;
            }
            Place::Box(i)
        } else {
            if self.cradle.holder.is_some_and(|h| h != holder) {
                self.release();
                return;
            }
            if self.cradle.holder.is_some() || (grab && target.pluck().is_some()) {
                let cradle_goal =
                    motion::working_pose(cradle_goal, frame, 0., self.controls.recoil, true);
                if self.cradle.holder.is_none() {
                    self.extension = 1.;
                }
                let chest =
                    frame.root.translation + Vec3::Y * CarryProfile::cradle().hold_local_offset.y;
                if let Some(pose) =
                    self.sim
                        .cradle_tuck(chest, cradle_goal, &mut self.extension, dt)
                {
                    self.cradle.pose = pose;
                } else if self.cradle.holder.is_none() {
                    self.controls.refuse("MAKE ROOM FOR HANDS");
                    return;
                } else if self.cradle.pose.translation.distance(chest) > MAX_STRETCH {
                    self.release();
                    return;
                }
            }
            if grab
                && !drop_stack
                && !toss
                && let Some(id) = target.pluck()
            {
                self.cradle_take(holder, id, events);
                return;
            }
            if self.cradle.holder.is_none() {
                if grab && let Target::Box(i, _) = target {
                    self.take(i, holder, self.items[i].prop.profile);
                }
                return;
            }
            if grab && !drop_stack && !toss {
                self.controls
                    .refuse(if self.cradle.contents.free().is_none() {
                        "HANDS FULL (10/10)   [G] DROP STACK"
                    } else {
                        "AIM AT AN ITEM   [HOLD F] OR [G] DROP STACK"
                    });
                return;
            }
            if toss
                || drop_stack
                || self
                    .controls
                    .hold_drop
                    .is_some_and(|t| t + 1e-6 >= HOLD_DROP)
            {
                self.controls = default();
                let kind = if toss { Release::Toss } else { Release::Drop };
                self.release_hands(kind.launch(CarryProfile::cradle(), frame).0);
                events.write(CarryJuiceEvent::ReleaseHands(holder, kind));
                return;
            }
            Place::Hands
        };

        // Latch the verb and destination on press. Aiming past a bay during
        // a burst must never unexpectedly pour the rest on the floor.
        let aimed = match target {
            Target::Bay(j, _) => Stream::Stock(Place::Bay(j)),
            Target::Occupied => {
                if click {
                    self.controls.refuse("BAY HOLDS CRATE");
                }
                self.controls.stream = None;
                return;
            }
            Target::Box(i, _) => Stream::Stock(Place::Box(i)),
            _ => Stream::Pour,
        };
        let start = if use_key && target.scoop().is_some() && source != Place::Hands {
            Some(Stream::Scoop)
        } else if click {
            Some(aimed)
        } else {
            None
        };
        if let Some(stream) = start {
            self.controls.delay = 0.;
            self.controls.stream = Some(stream);
        }
        if let Some(stream) = self.controls.stream {
            let active = if stream == Stream::Scoop {
                keys.pressed(KeyCode::KeyE)
            } else {
                mouse.pressed(MouseButton::Left)
            };
            if !active {
                self.controls.stream = None;
                return;
            }
            if self.controls.delay <= 0. && (stream == Stream::Scoop || stream == aimed) {
                self.controls.delay += CADENCE;
                self.fire(stream, source, target, frame, events);
            }
        }
    }
}
