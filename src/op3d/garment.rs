//! Exam clothing is a visual child of the rigid sockets. Never rescale a collider.
use bevy::prelude::*;
use super::{Room3d, Workspace, camera::Rig, patient::{Kit, Motion, PatientSockets, TreatmentZone}};

const LIFT_HEIGHT: f32 = 0.81; // fraction of torso length gathered at collar
const SPEED: f32 = 2.4;
const PANEL_OFFSET: f32 = 0.006;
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

pub(super) fn mount(commands:&mut Commands, kit:&Kit, sockets:&PatientSockets,
    gown:Handle<StandardMaterial>) {
    let chest=sockets.get(TreatmentZone::Torso);
    let half=sockets.torso.half;
    let shirt=commands.spawn((ChildOf(chest.pivot), Motion, Visibility::Inherited, Transform::default(),
        Shirt {slot:GarmentSlot::UpperTop, driver:LiftDriver::Toggle,
            center:chest.world_pos-chest.local_offset, half})).id();
    let mut piece=|position:Vec3,size:Vec3,material:Handle<StandardMaterial>| {
        commands.spawn((ChildOf(shirt), Mesh3d(kit.cube.clone()), MeshMaterial3d(material),
            Transform::from_translation(position).with_scale(size)));
    };
    piece(Vec3::ZERO,vec3(2.*half.x,0.010,2.*half.z),gown);
    piece(vec3(half.x-0.017,0.006,0.),vec3(0.028,0.003,2.*half.z),kit.linen());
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
            let scale=1.-LIFT_HEIGHT*f;
            let offset=vec3((scale-1.)*h.x,h.y+PANEL_OFFSET+0.009*f,0.);
            let next=Transform::from_translation(offset).with_scale(vec3(scale,1.+1.8*f,1.));
            if pose.set_if_neq(next) || g.bounds.is_none() {
                g.bounds=Some(Aabb3d::new(shirt.center+offset,vec3(h.x*scale,0.006,h.z)+PICK_PAD));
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
