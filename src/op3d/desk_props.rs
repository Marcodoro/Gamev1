//! Initial world-space envelopes for the movable Bureau pieces. Collider roots
//! stay in the cargo pool; their GLB children are recentered around these pivots.
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct DeskProp(pub usize);

#[derive(Clone, Copy)]
pub(super) struct DeskItem {
    pub label: &'static str,
    pub center: Vec3,
    pub half: Vec3,
    pub mass: f32,
}

pub(super) const LAMP: usize = 4;
pub(super) const BULB: Vec3 = Vec3::new(4.316, 1.195, 3.588);
pub(super) const KEYBOARD: usize = 5;
pub(super) const CARAFE: usize = 6;
pub(super) const MUG: usize = 7;
pub(super) const BIN: usize = 8;
pub(super) const FILES: usize = 9;

const fn desktop(label: &'static str, x: f32, z: f32, half: Vec3, mass: f32) -> DeskItem {
    DeskItem {
        label,
        center: Vec3::new(x, 0.802 + half.y, z),
        half,
        mass,
    }
}

const BINDER: Vec3 = Vec3::new(0.086, 0.103, 0.023);
pub(super) const ITEMS: [DeskItem; 10] = [
    desktop("NAVY BINDER", 3.24, 4.955, BINDER, 0.48),
    desktop("BLUE BINDER", 3.24, 4.885, BINDER, 0.48),
    desktop("COBALT BINDER", 3.24, 4.815, BINDER, 0.48),
    desktop("SKY BINDER", 3.24, 4.745, BINDER, 0.48),
    desktop(
        "DESK LAMP",
        4.445,
        3.565,
        Vec3::new(0.229, 0.247, 0.119),
        1.7,
    ),
    desktop(
        "KEYBOARD",
        5.075,
        4.11,
        Vec3::new(0.173, 0.012, 0.178),
        0.65,
    ),
    desktop(
        "COFFEE POT",
        3.17,
        4.08,
        Vec3::new(0.084, 0.075, 0.092),
        0.79,
    ),
    desktop("MUG", 3.399, 4.08, Vec3::new(0.051, 0.040, 0.049), 0.31),
    DeskItem {
        label: "WASTE BIN",
        center: Vec3::new(5.73, 0.129, 5.76),
        half: Vec3::new(0.130, 0.127, 0.138),
        mass: 0.85,
    },
    desktop(
        "PATIENT FILES",
        5.12,
        4.70,
        Vec3::new(0.154, 0.028, 0.205),
        0.83,
    ),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loose_office_pieces_have_support_and_independent_envelopes() {
        for (i, item) in ITEMS.iter().enumerate() {
            let lo = item.center - item.half;
            let hi = item.center + item.half;
            assert!(item.mass > 0. && item.half.cmpgt(Vec3::ZERO).all());
            if i == BIN {
                assert!(lo.x > 5.41 && lo.z > 5.37 && lo.y >= 0.);
            } else {
                assert!((lo.y - 0.8).abs() < 0.003);
                assert!(
                    (lo.x >= 2.974 && hi.x <= 3.555 && lo.z >= 3.335 && hi.z <= 5.73)
                        || (lo.x >= 3.555 && hi.x <= 5.41 && lo.z >= 3.322 && hi.z <= 3.9)
                        || (lo.x >= 4.86 && hi.x <= 5.41 && lo.z >= 3.9 && hi.z <= 5.633),
                    "unsupported {}",
                    item.label
                );
            }
            for other in &ITEMS[..i] {
                assert!(
                    (item.center - other.center)
                        .abs()
                        .cmpgt(item.half + other.half)
                        .any(),
                    "{} overlaps {}",
                    item.label,
                    other.label
                );
            }
        }
        let lamp = ITEMS[LAMP];
        assert!((BULB - lamp.center).abs().cmplt(lamp.half).all());
    }
}
