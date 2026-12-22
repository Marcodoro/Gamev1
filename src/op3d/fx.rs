//! Rigid surface attachments. Positions are local metres on a socket pivot.
use bevy::prelude::*;
use super::{Room3d, Workspace, exam::Kind, patient::{PatientRoot, PatientSockets, TreatmentZone}, tools::ToolId};

const MAX_MARKS_PER_PATIENT: usize = 12;

#[derive(Resource, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum GoreLevel { #[default] Minimal, Mild }

impl GoreLevel {
    pub fn toggle(&mut self) {
        *self = if *self == Self::Minimal { Self::Mild } else { Self::Minimal };
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum SurfaceMarkKind {
    TapeStrip, GluePatch, SutureLine, SplintBand, SurfaceScuff, FluidSpot, GauzeStain,
}
use SurfaceMarkKind::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct SurfaceMark {
    pub kind: SurfaceMarkKind,
    pub zone: TreatmentZone,
    pub offset: Vec3,
}

struct Spec {
    size: Vec3,
    color: u32,
    round: bool,
    mild: bool,
}

// Fixed dimensions preserve the mark across body proportions.
const MARKS: [Spec; 7] = [
    Spec { size: Vec3::new(0.152,0.005,0.043), color: 0xd4c9a9, round: false, mild: false },
    Spec { size: Vec3::new(0.132,0.006,0.037), color: 0xb69b77, round: true, mild: false },
    Spec { size: Vec3::new(0.148,0.003,0.008), color: 0x384343, round: false, mild: false },
    Spec { size: Vec3::new(0.052,0.006,0.092), color: 0x9ca1a3, round: false, mild: false },
    Spec { size: Vec3::new(0.062,0.003,0.026), color: 0x80786c, round: true, mild: false },
    Spec { size: Vec3::new(0.028,0.002,0.016), color: 0x814537, round: true, mild: true },
    Spec { size: Vec3::new(0.032,0.002,0.018), color: 0x935746, round: true, mild: true },
];

#[derive(Resource)]
pub(super) struct Kit {
    cube: Handle<Mesh>,
    disc: Handle<Mesh>,
    colors: [Handle<StandardMaterial>; MARKS.len()],
    ring: Handle<Mesh>,
    rail: Handle<StandardMaterial>,
    liner: Handle<StandardMaterial>,
}

impl Kit {
    pub fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
        let mut matte = |rgb: u32| materials.add(StandardMaterial {
            base_color: Color::srgb_u8((rgb>>16) as u8,(rgb>>8) as u8,rgb as u8),
            perceptual_roughness: 0.96, ..default()
        });
        Self {
            cube: meshes.add(Cuboid::default()),
            disc: meshes.add(Cylinder::new(0.5,1.).mesh().resolution(10)),
            colors: MARKS.map(|spec| matte(spec.color)),
            ring: meshes.add(Torus::new(0.021,0.025).mesh().major_resolution(16).minor_resolution(4)),
            rail: matte(0xc5c5b8), liner: matte(0x6a8984),
        }
    }
}

#[derive(Component)]
struct SurfaceDecalSlot;

#[derive(Component)]
pub(super) struct Layer {
    slots: [Entity; MAX_MARKS_PER_PATIENT],
    marks: std::collections::VecDeque<SurfaceMark>,
    persistent: usize,
    plan: Option<(Kind,TreatmentZone,u8,GoreLevel,bool)>,
    plate: Entity,
    fittings: [Entity; 4],
}

impl Layer {
    // Persistent marks stay at the front. Recycle the oldest dynamic slot.
    pub fn push(&mut self, mark: SurfaceMark) {
        if self.marks.len() == MAX_MARKS_PER_PATIENT {
            if self.persistent == MAX_MARKS_PER_PATIENT { return; }
            self.marks.remove(self.persistent);
        }
        self.marks.push_back(mark);
    }
}

pub(super) fn mount(commands: &mut Commands, kit: &Kit, sockets: &PatientSockets, initial: &[SurfaceMark]) {
    let owner = sockets.get(TreatmentZone::Forearm).pivot;
    let slots = std::array::from_fn(|_| commands.spawn((ChildOf(owner), SurfaceDecalSlot,
        Transform::default(), Visibility::Hidden)).id());
    let plate = commands.spawn((ChildOf(owner), Transform::default(), Visibility::Hidden)).id();
    let fittings = std::array::from_fn(|_| commands.spawn((ChildOf(plate), Transform::default(), Visibility::Hidden)).id());
    let mut piece = |parent, p, size, material: &Handle<StandardMaterial>, round| {
        let mesh = if round { &kit.disc } else { &kit.cube };
        commands.spawn((ChildOf(parent), Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()),
            Transform::from_translation(p).with_scale(size)));
    };
    // Each fitting meets the socket face at y=0. The moving ink lies just
    // above it and the empty area between the fittings stays transparent.
    let [align,seam,scan,thermal] = fittings;
    for side in [-1.,1.] {
        piece(align,vec3(side*0.047,0.0015,0.),vec3(0.024,0.003,0.048),&kit.liner,false);
        piece(align,vec3(side*0.047,0.004,0.),vec3(0.012,0.004,0.012),&kit.rail,true);
        piece(seam,vec3(0.,0.0015,side*0.014),vec3(0.18,0.003,0.006),&kit.rail,false);
        piece(seam,vec3(side*0.088,0.002,0.),vec3(0.008,0.004,0.034),&kit.liner,false);
    }
    piece(seam,vec3(0.,0.001,0.),vec3(0.18,0.002,0.018),&kit.liner,false);
    piece(thermal,vec3(0.,0.001,0.),vec3(0.060,0.002,0.060),&kit.rail,true);
    piece(thermal,vec3(0.,0.0025,0.),vec3(0.052,0.001,0.052),&kit.liner,true);
    commands.spawn((ChildOf(scan),Mesh3d(kit.ring.clone()),MeshMaterial3d(kit.rail.clone()),
        Transform::from_xyz(0.,0.002,0.)));
    let mut layer = Layer { slots, marks: std::collections::VecDeque::with_capacity(MAX_MARKS_PER_PATIENT),
        persistent: 0, plan: None, plate, fittings };
    for mark in initial.iter().take(MAX_MARKS_PER_PATIENT) { layer.push(*mark); }
    layer.persistent = layer.marks.len();
    commands.entity(owner).insert(layer);
}

pub(super) fn sync(mut commands: Commands, level: Res<GoreLevel>, kit: Res<Kit>, work: Res<Workspace>,
    patients: Query<(&PatientRoot,&PatientSockets)>, mut layers: Query<&mut Layer>) {
    let Some((_,sockets)) = patients.iter().find(|(root,_)| root.0==Room3d::Op) else { return };
    let Ok(mut layer) = layers.single_mut() else { return };
    let case = &work.case;
    let zone = case.zone();
    let action = case.action();
    let key = (action,zone,case.record.steps_done,*level,case.placebo());
    if layer.plan != Some(key) {
        let persistent = layer.persistent;
        layer.marks.truncate(persistent);
        for (i,(tool,_)) in case.record.tools_used.iter().enumerate() {
            let zone = case.treated_zone(i);
            let kind = match tool {
                ToolId::Strip => TapeStrip, ToolId::Glue => GluePatch,
                ToolId::Clamp | ToolId::Pliers => SplintBand, _ => SurfaceScuff,
            };
            layer.push(SurfaceMark { kind, zone, offset: vec3(0.,0.005,0.) });
            if kind==TapeStrip || kind==GluePatch {
                layer.push(SurfaceMark { kind: SutureLine, zone, offset: vec3(0.,0.010,0.) });
                layer.push(SurfaceMark { kind: GauzeStain, zone, offset: vec3(0.038,0.013,0.) });
            }
        }
        if !case.done() && action==Kind::Seam {
            layer.push(SurfaceMark { kind: FluidSpot, zone, offset: vec3(0.066,0.012,-0.016) });
        }
        let site = sockets.get(zone);
        commands.entity(layer.plate).insert((ChildOf(site.pivot), Transform::from_translation(site.local_offset),
            if case.done() { Visibility::Hidden } else { Visibility::Inherited }));
        for (i, &fitting) in layer.fittings.iter().enumerate() {
            commands.entity(fitting).insert(if i==action as usize { Visibility::Inherited } else { Visibility::Hidden });
        }
        layer.plan = Some(key);
    } else if !layer.is_changed() { return; }

    for (i,&entity) in layer.slots.iter().enumerate() {
        let Some(mark) = layer.marks.get(i).filter(|m| !MARKS[m.kind as usize].mild || *level==GoreLevel::Mild)
            else { commands.entity(entity).insert(Visibility::Hidden); continue };
        let spec = &MARKS[mark.kind as usize];
        let socket = sockets.get(mark.zone);
        let mesh = if spec.round { &kit.disc } else { &kit.cube };
        commands.entity(entity).insert((ChildOf(socket.pivot), Visibility::Inherited,
            Transform::from_translation(socket.local_offset+mark.offset).with_scale(spec.size),
            Mesh3d(mesh.clone()), MeshMaterial3d(kit.colors[mark.kind as usize].clone())));
    }
}
