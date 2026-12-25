//! Close-up contact is solved in millimetres on the moving SeamRoot tangent.
//! The camera removes the site's curvature on input and fx adds it back on output.
use super::{
    cases::{HazardId, SurgicalHazardSpec},
    tools::ToolSpec,
};
use bevy::math::{Vec2, Vec3, Vec3Swizzles};
use bevy_rapier3d::rapier::{parry::query, prelude::*};

const MM: f32 = 1000.;
const NEEDLE_MM: f32 = 1.4;
const RECKLESS_SPEED: f32 = 0.35;
const EXTRA_REACH: f32 = 0.003;
const DRIVE_LIMIT: f32 = 6.;
const MAX_GRIP_NEWTONS: f32 = 18.;
const TIP_KG: f32 = 0.024;

fn at(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y) * MM
}

pub(super) struct StrokeHit {
    pub end: Vec2,
    pub contact: Option<(HazardId, Vec2)>,
}

// Bound the query to the indexed pair. The eye sensor includes a small pick
// allowance for the low-resolution world, independent of the HUD scale.
pub(super) fn eye_contact(tip: Vec2, eye: Vec2, pitch: f32) -> bool {
    let radius = (pitch * MM * 0.47 - NEEDLE_MM).max(0.1);
    query::intersection_test(
        &Pose::from_translation(at(tip, 0.)),
        &Ball::new(NEEDLE_MM),
        &Pose::from_translation(at(eye, 0.)),
        &Ball::new(radius),
    )
    .is_ok_and(|result| result.intersecting)
}

pub(super) struct Field {
    world: PhysicsWorld,
    tip: RigidBodyHandle,
    sensors: Vec<(HazardId, ColliderHandle)>,
}

impl Field {
    pub fn new(hazards: &[SurgicalHazardSpec]) -> Box<Self> {
        // Separate solver so the whole desk is never advanced twice for one input.
        let mut world = PhysicsWorld {
            gravity: Vec3::ZERO,
            ..Default::default()
        };
        // Rapier scales velocity limits as well as tolerances by this value.
        // Leaving it at one clips a quick lateral stroke to 0.4 m/s.
        world.integration_parameters.length_unit = MM;
        let tip = world
            .insert(
                RigidBodyBuilder::dynamic()
                    .lock_rotations()
                    .can_sleep(false),
                ColliderBuilder::ball(NEEDLE_MM).mass(TIP_KG).sensor(true),
            )
            .0;
        let sensors = hazards
            .iter()
            .map(|s| {
                let handle = world.insert_collider(
                    ColliderBuilder::capsule_x(s.half_length * MM, s.radius * MM)
                        .translation(s.center * MM)
                        .sensor(true),
                    None,
                );
                (s.id, handle)
            })
            .collect();
        // Build mass properties and prime the solver's buffers on admission.
        world.step();
        Box::new(Self {
            world,
            tip,
            sensors,
        })
    }

    // A force-limited grip. Drive the tip body, then read the result of the
    // step for both rendering and contact. A fresh press starts a new stroke.
    fn drive(&mut self, from: Vec3, goal: Vec3, dt: f32, speed: f32) -> Vec3 {
        let dt = dt.clamp(1. / 240., 0.05);
        self.world.integration_parameters.dt = dt;
        let tip = &mut self.world.bodies[self.tip];
        // A lift or change of working depth re-seats the tip. During a pass
        // the grip must brake the existing body before reversing direction.
        if tip.translation().distance_squared(from) > 1e-6 {
            tip.set_translation(from, true);
            tip.set_linvel(Vec3::ZERO, true);
        }
        let velocity = ((goal - from) / dt).clamp_length_max(speed * MM);
        let impulse = (velocity - tip.linvel()) * tip.mass();
        tip.apply_impulse(impulse.clamp_length_max(MAX_GRIP_NEWTONS * MM * dt), true);
        self.world.step();
        self.world.bodies[self.tip].translation()
    }

    pub fn needle(&mut self, previous: Option<Vec2>, at_point: Vec2, dt: f32) -> Vec2 {
        let start = previous.unwrap_or(at_point);
        self.drive(at(start, 0.), at(at_point, 0.), dt, DRIVE_LIMIT)
            .xz()
            / MM
    }

    pub fn sweep(&mut self, spec: ToolSpec, start: Vec2, goal: Vec2, dt: f32) -> Option<StrokeHit> {
        if start.distance_squared(goal) < 1e-10 {
            return None;
        }
        let velocity = start.distance(goal) / dt.max(1. / 240.);
        let load = ((velocity * spec.cut_speed - RECKLESS_SPEED) / RECKLESS_SPEED).clamp(0., 1.);
        let depth = spec.cut_depth + EXTRA_REACH * load;
        let from = at(start, -depth);
        let to = self.drive(from, at(goal, -depth), dt, DRIVE_LIMIT * spec.cut_speed);
        let mut hit = StrokeHit {
            end: to.xz() / MM,
            contact: None,
        };
        let mut nearest = 1.;
        let mut struck = None;
        for (i, &(id, handle)) in self.sensors.iter().enumerate() {
            let vessel = &self.world.colliders[handle];
            let cast = query::cast_shapes(
                &Pose::from_translation(from),
                to - from,
                &Ball::new(spec.cut_width * 0.5 * MM),
                vessel.position(),
                Vec3::ZERO,
                vessel.shape(),
                query::ShapeCastOptions {
                    max_time_of_impact: 1.,
                    ..Default::default()
                },
            );
            if let Ok(Some(contact)) = cast
                && contact.time_of_impact <= nearest
            {
                nearest = contact.time_of_impact.max(0.);
                let p = from.lerp(to, nearest);
                let surface = vessel
                    .shape()
                    .project_point(vessel.position(), p, false)
                    .point;
                hit.end = p.xz() / MM;
                hit.contact = Some((id, surface.xz() / MM));
                struck = Some(i);
            }
        }
        // Only this sensor is protected by the repair. Others remain live.
        if let Some(index) = struck {
            self.sensors.swap_remove(index);
        }
        Some(hit)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        cases::AORTA,
        tools::{CHEAP, PRECISION},
    };
    use super::*;
    use bevy::math::vec2;

    #[test]
    fn tip_reaches_opposite_eye_and_handles_a_full_sweep() {
        let mut field = Field::new(&[AORTA]);
        let eye = vec2(0.014, 0.013);
        let tip = field.needle(Some(-eye), eye, 0.01);
        let goal = vec2(0.038, 0.);
        let hit = field.sweep(PRECISION, -goal, goal, 0.016).unwrap();
        assert!(
            tip.distance(eye) < 0.0001 && goal.distance(hit.end) < 0.0001,
            "tip {tip:?} eye {eye:?} end {:?} goal {goal:?}",
            hit.end
        );
        assert!(hit.contact.is_none());
        assert!(field.sweep(CHEAP, eye, eye, 0.016).is_none());
    }

    #[test]
    fn same_lane_is_safe_for_slow_precision_but_not_utility_or_fast_pressure() {
        let start = vec2(-0.02, AORTA.center.z);
        let goal = vec2(0.02, AORTA.center.z);
        for spec in [PRECISION, CHEAP] {
            let mut field = Field::new(&[AORTA]);
            let hit = field.sweep(spec, start, goal, 0.05).unwrap();
            assert!(hit.contact.is_some(), "swept to {:?}", hit.end);
            assert!(hit.end.x < 0.);
        }
        let mut field = Field::new(&[AORTA]);
        for n in 0..10 {
            let from = start.lerp(goal, n as f32 / 10.);
            let to = start.lerp(goal, (n + 1) as f32 / 10.);
            assert!(
                field
                    .sweep(PRECISION, from, to, 0.02)
                    .unwrap()
                    .contact
                    .is_none()
            );
        }
    }
}
