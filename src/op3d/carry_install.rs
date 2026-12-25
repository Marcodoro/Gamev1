//! One-shot installation. Only the walker can postpone a purchased rack.
//! Read live poses instead of the broad phase, which lags same-tick moves.
use super::super::clinic_fps::RADIUS;
use super::*;

const FRONT_MARGIN: f32 = 0.08;
const SPACE: f32 = 0.016;

impl CarryState {
    fn cargo_bounds(&self) -> impl Iterator<Item = (RigidBodyHandle, Vec3, Vec3)> + '_ {
        self.items
            .iter()
            .map(|p| (p.body, p.prop.half))
            .chain(
                self.units
                    .iter()
                    .filter(|u| u.place == Place::Loose)
                    .map(|u| (u.body, VIAL_HALF)),
            )
            .filter_map(|(h, half)| {
                let b = self.sim.body(h);
                b.is_enabled().then(|| {
                    (
                        h,
                        b.translation(),
                        Mat3::from_quat(*b.rotation()).abs() * half,
                    )
                })
            })
    }

    pub(super) fn make_room_for_rack(&mut self, player: Vec3) -> bool {
        let rack = world::SECRET_RACK;
        let front = rack.min - Vec3::Z * FRONT_MARGIN;
        let foot = player.xz();
        if foot.distance(foot.clamp(front.xz(), rack.max.xz()))
            < RADIUS + super::super::movement::TUNE.gap
        {
            return false;
        }
        // Large footprints get first pick. A successful move immediately
        // reserves its destination for every remaining parcel and vial.
        for i in 0..CAP + UNITS {
            let (h, half) = if i < CAP {
                let item = self.items[i];
                if item.state != PropCarryState::FreeDynamic {
                    continue;
                }
                (item.body, item.prop.half)
            } else {
                let unit = &self.units[i - CAP];
                if unit.place != Place::Loose {
                    continue;
                }
                (unit.body, VIAL_HALF)
            };
            let b = self.sim.body(h);
            if !b.is_enabled() {
                continue;
            }
            let pos = b.translation();
            let extent = Mat3::from_quat(*b.rotation()).abs() * half;
            if (pos + extent).cmplt(front).any() || (pos - extent).cmpgt(rack.max).any() {
                continue;
            }
            let dest = self.install_spot(h, pos.x, half, foot, front.z);
            self.sim.place(h, dest);
        }
        true
    }

    fn install_spot(
        &self,
        h: RigidBodyHandle,
        original_x: f32,
        half: Vec3,
        player: Vec2,
        front: f32,
    ) -> Vec3 {
        // Unfurnished annex slab only, leaving the sliding doorway clear.
        let lo = world::STORAGE.min.x + half.x + SPACE;
        let hi = world::STORAGE.max.x - half.x - SPACE;
        let floor = half.y + 0.006;
        let mut best = Vec3::splat(f32::INFINITY);
        let mut z = front - half.z - SPACE;
        while z > world::STORAGE.min.z + 0.42 + half.z {
            let mut column = 0;
            let mut x = original_x.clamp(lo, hi);
            while x <= hi {
                let center = vec2(x, z);
                let d = player.distance(player.clamp(center - half.xz(), center + half.xz()));
                if d > RADIUS + SPACE {
                    let mut y = floor;
                    for (other, p, extent) in self.cargo_bounds() {
                        if h != other
                            && (p.xz() - center)
                                .abs()
                                .cmplt(half.xz() + extent.xz() + Vec2::splat(SPACE))
                                .all()
                        {
                            y = y.max(p.y + extent.y + half.y + SPACE);
                        }
                    }
                    // If the entire floor is covered choose the lowest clear
                    // point over the pile and let gravity settle the parcel.
                    if y < best.y {
                        best = vec3(x, y, z);
                    }
                    if y == floor {
                        return best;
                    }
                }
                x = lo + column as f32 * (2. * half.x + SPACE);
                column += 1;
            }
            z -= 2. * half.z + SPACE;
        }
        best
    }
}
