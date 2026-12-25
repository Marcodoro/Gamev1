//! Exam clothing is a visual child of the rigid sockets. Never rescale a collider.
use bevy::prelude::*;
use super::{Room3d, Workspace, camera::Rig, patient::{Kit, Motion, PatientSockets, TreatmentZone}};

// Keep a folded top over the upper torso even at full lift. The abdominal
// socket is clear at EXPOSED. Allow for the breathing surface rising 7 mm.
const LIFT_HEIGHT: f32 = 0.59;
const SPEED: f32 = 2.4;
const PANEL_OFFSET: f32 = 0.016;
const PANEL_PAD: Vec3 = Vec3::new(0.002, 0.004, 0.008);
const PICK_PAD: Vec3 = Vec3::new(0.008,0.024,0.);
pub const EXPOSED: f32 = 0.7;

#[expect(dead_code, reason="Reserved attachment points for separate garment pieces")]
pub(super) enum GarmentSlot { UpperTop, SleeveLeft, SleeveRight, LowerCover }
#[expect(dead_code, reason="Alternate drivers share the same socket and exposure contract")]
pub(super) enum LiftDriver { Toggle, DragVertical, MorphTarget }

#[derive(Clone,Copy,Debug,PartialEq,Default)]
pub(super) enum GarmentState { #[default] Covered, Lifted(f32), Removed }
impl GarmentState {
    pub fn exposed(self) -> bool {
        matches!(self, Self::Removed) || matches!(self, Self::Lifted(t) if t>=EXPOSED)
    }
}

#[derive(Default)]
pub(super) struct Garment {
    pub state: GarmentState,
    pub raising: bool,
    bounds: Option<Aabb3d>,
}
impl Garment {
    pub fn toggle(&mut self) { self.raising = !self.raising; }
    pub fn hit(&self, ray: Ray3d) -> bool {
        self.bounds.as_ref().is_some_and(|b| RayCast3d::from_ray(ray,6.).aabb_intersection_at(b).is_some())
    }
    fn advance(&mut self, dt: f32) -> f32 {
        let start = match self.state {
            GarmentState::Covered => 0.,
            GarmentState::Lifted(v) => v,
            GarmentState::Removed => 1.,
        };
        let t=(start+if self.raising {dt*SPEED} else {-dt*SPEED}).clamp(0.,1.);
        self.state=if t==0. { GarmentState::Covered } else if t==1. { GarmentState::Removed }
            else { GarmentState::Lifted(t) };
        t*t*(3.-2.*t)
    }
}

#[derive(Component)]
pub(super) struct Shirt {
    slot: GarmentSlot,
    driver: LiftDriver,
    center: Vec3,
    half: Vec3,
}
#[derive(Component)]
pub(super) struct Finding;

pub(super) fn mount(
    commands: &mut Commands,
    kit: &Kit,
    sockets: &PatientSockets,
    gown: Handle<StandardMaterial>,
) {
    let chest = sockets.get(TreatmentZone::Torso);
    let half = sockets.torso.half;
    let shirt = commands
        .spawn((
            ChildOf(chest.pivot),
            Motion,
            Visibility::Inherited,
            panel_pose(half, 0.),
            Shirt {
                slot: GarmentSlot::UpperTop,
                driver: LiftDriver::Toggle,
                center: chest.world_pos - chest.local_offset,
                half,
            },
        ))
        .id();
    commands.spawn((
        ChildOf(shirt),
        Mesh3d(kit.forms.exam_gown.clone()),
        MeshMaterial3d(gown),
        Transform::from_translation(-Vec3::Y * half.y).with_scale(half + PANEL_PAD),
    ));
    // Both collar planes and the rolled hem follow the normalized lift.
    for side in [-1., 1.] {
        commands.spawn((
            ChildOf(shirt),
            Mesh3d(kit.forms.cuff.clone()),
            MeshMaterial3d(kit.linen()),
            bevy::light::NotShadowCaster,
            Transform::from_xyz(-0.67 * half.x, 0.009, side * 0.14 * half.z)
                .with_rotation(Quat::from_rotation_y(side * 0.58))
                .with_scale(vec3(0.135 * half.x, 0.006, 0.05 * half.z)),
        ));
    }
    commands.spawn((
        ChildOf(shirt),
        Mesh3d(kit.forms.cuff.clone()),
        MeshMaterial3d(kit.linen()),
        bevy::light::NotShadowCaster,
        Transform::from_xyz(0.95 * half.x, 0.009, 0.)
            .with_scale(vec3(0.034 * half.x, 0.007, 0.67 * half.z)),
    ));
}

// Extend the short sleeve with four fitted panels. The opening is a real gap
// around the seat, independent of the animated torso panel.
pub(super) fn opening(
    commands: &mut Commands,
    kit: &Kit,
    sockets: &PatientSockets,
    site: &super::patient::Socket,
    anchor: super::seam::SiteAnchor,
    gown: Handle<StandardMaterial>,
) -> Transform {
    let mut frame = anchor.local(site, 0.0001);
    let super::seam::Opening::Sleeve(half) = anchor.profile.opening else { return frame };
    let arm = site.half;
    let gap = (half + Vec2::splat(0.002)).min(vec2(arm.x * 0.32, arm.z * 0.68));
    // Narrow Exam arms need less lateral clearance than the surgical drape.
    let limit = (arm.z - gap.y - 0.004).max(0.);
    frame.translation.z = frame.translation.z.clamp(-limit, limit);
    let centre = frame.translation;
    // Identical lower wraps and cuffs. Only the affected top panel is split.
    for sleeve in sockets.arms {
        commands.spawn((
            ChildOf(sleeve.pivot),
            Mesh3d(kit.forms.cuff.clone()),
            MeshMaterial3d(gown.clone()),
            Transform::from_xyz(arm.x * 0.25, -0.045 * arm.y, 0.).with_scale(vec3(
                arm.x * 0.50,
                arm.y * 0.91,
                arm.z + 0.003,
            )),
        ));
        if sleeve.pivot != site.pivot {
            commands.spawn((
                ChildOf(sleeve.pivot),
                Mesh3d(kit.forms.cuff.clone()),
                MeshMaterial3d(gown.clone()),
                Transform::from_xyz(arm.x * 0.25, arm.y - 0.010, 0.).with_scale(vec3(
                    arm.x * 0.50,
                    0.012,
                    arm.z,
                )),
            ));
        }
    }
    let mut panel = |x: f32, z: f32, w: f32, d: f32, trim: bool| {
        if w <= 0. || d <= 0. {
            return;
        }
        commands.spawn((
            ChildOf(site.pivot),
            Mesh3d(kit.forms.cuff.clone()),
            MeshMaterial3d(if trim { kit.ink() } else { gown.clone() }),
            bevy::light::NotShadowCaster,
            Transform::from_xyz(x, arm.y + if trim { 0.003 } else { -0.010 }, z).with_scale(vec3(
                w * 0.5,
                if trim { 0.0016 } else { 0.012 },
                d * 0.5,
            )),
        ));
    };
    for side in [-1., 1.] {
        let end = if side < 0. { -arm.x * 0.24 } else { arm.x * 0.75 };
        let edge = centre.x + gap.x * side;
        panel((end + edge) * 0.5, 0., (end - edge).abs(), 2. * arm.z, false);
        let edge = centre.z + gap.y * side;
        let outer = side * arm.z;
        panel(centre.x, (edge + outer) * 0.5, 2. * gap.x, (outer - edge).abs(), false);
        panel(centre.x + side * (gap.x + 0.002), centre.z, 0.005, 2. * gap.y, true);
        panel(centre.x, edge + side * 0.002, 2. * gap.x, 0.005, true);
    }
    frame
}

pub(super) fn panel_pose(half: Vec3, lift: f32) -> Transform {
    let gathered = 1. - (1. - lift).powi(2);
    let scale = 1. - LIFT_HEIGHT * gathered;
    Transform::from_xyz((scale - 1.) * half.x, half.y + PANEL_OFFSET + 0.009 * lift, 0.)
        .with_scale(vec3(scale, 1., 1.))
}

pub(super) fn animate(time:Res<Time>, rig:Res<Rig>, mut work:ResMut<Workspace>,
    mut shirts:Query<(&Shirt,&mut Transform)>, mut finds:Query<&mut Visibility,With<Finding>>) {
    if rig.room!=Room3d::Exam {return;}
    let c=&mut work.case;
    for (shirt,mut pose) in &mut shirts {
        if let (GarmentSlot::UpperTop,LiftDriver::Toggle)=(&shirt.slot,&shirt.driver) {
            let g=&mut c.garment;
            let f=g.advance(time.delta_secs());
            let h=shirt.half;
            let next = panel_pose(h, f);
            if pose.set_if_neq(next) || g.bounds.is_none() {
                g.bounds=Some(Aabb3d::new(shirt.center+next.translation,vec3(h.x*next.scale.x,0.006,h.z)+PICK_PAD));
            }
        }
    }
    for mut vis in &mut finds {
        vis.set_if_neq(if c.visible() && !c.done() {Visibility::Inherited} else {Visibility::Hidden});
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn folded_gown_clears_the_breathing_crest_without_covering_the_site() {
        use super::super::mannequin::Form;
        for half in [vec3(0.216, 0.084, 0.108), vec3(0.422, 0.165, 0.211)] {
            for i in 0..=20 {
                let top = panel_pose(half, i as f32 / 20.);
                let center = top.translation - Vec3::Y * half.y;
                let size = (half + PANEL_PAD) * top.scale;
                assert!(center.x + size.x > -0.2 * half.x);
                for j in -8..=10 {
                    let p = vec2(center.x + size.x * (j as f32 * 0.099), 0.);
                    let cloth = Form::ExamGown.support(center, size, p);
                    for form in [Form::Torso, Form::Pear] {
                        let skin = form.support(Vec3::Y * 0.007, half, p);
                        assert!(cloth - skin > 0.01);
                    }
                }
            }
        }
    }

    #[test]
    fn reversible_lift_clamps_at_both_ends() {
        let mut g=Garment::default();
        g.toggle();
        g.advance(0.2);
        assert!(!g.state.exposed());
        g.advance(0.1);
        assert!(g.state.exposed());
        g.advance(1.);
        assert_eq!(g.state,GarmentState::Removed);
        g.toggle();
        g.advance(1.);
        assert_eq!(g.state,GarmentState::Covered);
    }
}
