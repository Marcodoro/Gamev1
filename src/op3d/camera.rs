use bevy::{input::mouse::{AccumulatedMouseScroll, MouseScrollUnit}, prelude::*};
use super::patient::{PatientRoot, PatientSockets, TreatmentZone};

use super::{Mode, OpCamera, Room3d, Workspace, office, scene::TablePlacement, ui};

use super::layout::{self,PREP};
#[cfg(test)]
use super::layout::{XRAY,monitor};
const GLIDE: f32 = 0.38;
const CLOSE_DISTANCE: f32 = 0.54;
const CLOSE_FOV: f32 = 31.;
const PATIENT_NEAR: f32 = 0.035;
const FULL: f32 = 0.;
const CLOSE: f32 = 1.;
const WHEEL_STEP: f32 = 0.16;
const ZOOM_RESPONSE: f32 = 13.;
const PAN_LIMIT: f32 = 0.042;
const STEP_BUMP: f32 = 0.021;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Station {
    #[default]
    Overview,
    PrepTable,
    Tray,
    Clipboard,
    ExamDoor,
    Patient,
    Diagnostics,
    Monitor,
    Office,
    OpDoor,
    Pc,
    Storage,
}

impl Station {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Overview => "OVERVIEW",
            Self::PrepTable => "PREP TABLE",
            Self::Tray => "TRAY",
            Self::Clipboard => "CLIPBOARD",
            Self::ExamDoor => "EXAM ROOM",
            Self::Patient => "PATIENT",
            Self::Diagnostics => "X-RAY",
            Self::Monitor => "MONITOR",
            Self::Office => "OFFICE",
            Self::OpDoor => "OP ROOM",
            Self::Pc => "PC",
            Self::Storage => "STORAGE",
        }
    }

    fn view(self, table: &TablePlacement) -> View {
        Room3d::Op.view(self, table)
    }
}

impl Room3d {
    fn view(self, station: Station, table: &TablePlacement) -> View {
        let (eye, focus, degrees) = match (self, station) {
            (Self::ClinicHub, _) => (vec3(5.4,12.8,15.4),Vec3::Y*0.42,30.),
            (Self::Exam, _) => super::exam::view(station),
            (Self::Office, _) => (Vec3::new(0., 1.74, 5.2), Vec3::Y * 1.04, 25.5_f32),
            (Self::Op, Station::PrepTable) => (PREP.top + layout::PREP_EYE,PREP.top + layout::PREP_TARGET,layout::PREP_FOV),
            (Self::Op, Station::Patient) => {
                let (eye,focus,fov)=layout::PATIENT;
                (table.point(eye),table.point(focus),fov)
            }
            (Self::Op, Station::Diagnostics) => layout::FILM_VIEW,
            (Self::Op, Station::Monitor) => layout::monitor_view(),
            (Self::Op, _) => layout::OVERVIEW,
        };
        View { eye, focus, half_height: eye.distance(focus) * (degrees.to_radians() * 0.5).tan() }
    }
}

#[derive(Clone, Copy)]
struct View {
    eye: Vec3,
    focus: Vec3,
    half_height: f32,
}

impl View {
    fn pose(self) -> Transform {
        // Straight overhead text stations keep the far edge at screen top.
        let up = if self.eye.xz() == self.focus.xz() { Dir3::NEG_Z } else { Dir3::Y };
        Transform::from_translation(self.eye).looking_at(self.focus, up)
    }

    fn fov(self, window: Vec2) -> f32 {
        // Keep all three stations reachable even on windows narrower than 16:10.
        let narrow = (1.60 * window.y / window.x.max(1.)).max(1.);
        2. * (self.half_height * narrow / self.eye.distance(self.focus)).atan()
    }

    fn glide(self, end: Self, elapsed: f32) -> Self {
        if elapsed >= GLIDE {
            return end;
        }
        let t = ease(elapsed);
        // Follow the work surface. Interpolating camera pitch and FOV directly
        // would dip towards the floor and widen the view halfway through a zoom.
        Self {
            eye: self.eye.lerp(end.eye, t),
            focus: self.focus.lerp(end.focus, t),
            half_height: self.half_height + (end.half_height - self.half_height) * t,
        }
    }
}

fn ease(elapsed: f32) -> f32 {
    1. - (1. - elapsed / GLIDE).powi(3)
}

pub(super) fn overview(window: Vec2) -> (Transform, Projection) {
    let view = Station::Overview.view(&TablePlacement::default());
    (view.pose(), Projection::Perspective(PerspectiveProjection {
        fov: view.fov(window),
        near: PATIENT_NEAR,
        far: 30.,
        ..default()
    }))
}

#[derive(Resource)]
pub(super) struct Rig {
    pub room: Room3d,
    pub pending: Option<Station>,
    pub station: Station,
    start: View,
    elapsed: f32,
    pub hover: Option<Station>,
    pub bump: f32,
    pub zoom: f32,
    pub expanded: bool,
    goal: f32,
    anchor: TreatmentZone,
    bias: Vec3,
    close_view: Option<View>,
    closure: bool,
}

impl Default for Rig {
    fn default() -> Self {
        Self {
            room: Room3d::Op,
            pending: None,
            station: Station::Overview,
            start: Station::Overview.view(&TablePlacement::default()),
            elapsed: GLIDE,
            hover: None,
            bump: 0., zoom: 0., expanded: false, goal: 0., anchor: TreatmentZone::Forearm,
            bias: Vec3::ZERO, close_view: None, closure:false,
        }
    }
}

fn zoom_goal(current: f32, wheel: f32, snap: bool) -> f32 {
    if snap { if current > 0.5 { FULL } else { CLOSE } }
    else { (current + wheel * WHEEL_STEP).clamp(FULL,CLOSE) }
}

impl Rig {
    pub fn enter(&mut self, room: Room3d) {
        *self = Self { room, ..default() };
    }

    pub fn zoomed(&self) -> bool {
        self.station != Station::Overview
    }

    pub fn locked(&self) -> bool {
        self.elapsed >= GLIDE
    }

    pub fn progress(&self) -> f32 {
        ease(self.elapsed)
    }

    #[expect(clippy::too_many_arguments, reason = "Keep the independent pointer and camera inputs explicit")]
    fn inspect(&mut self, full: View, sockets: &PatientSockets, target: TreatmentZone,
        ray: Option<Ray3d>, wheel: f32, snap: bool, holding: bool, dt: f32) -> View {
        let adjusting = snap || wheel != 0.;
        if self.room == Room3d::Op {
            self.anchor = target;
        } else if adjusting && let Some(ray) = ray {
            // Each socket has a different height, especially on the barrel torso.
            if let Some((zone,d)) = sockets.iter().filter_map(|s| {
                let p = super::plane(ray, s.world_pos.y)?;
                Some((s.zone,p.distance(s.world_pos)))
            }).min_by(|a,b| a.1.total_cmp(&b.1))
                && (self.zoom < 0.1 || d < 0.10) {
                self.anchor = zone;
            }
        }
        let site = sockets.get(self.anchor).world_pos;
        self.goal = zoom_goal(self.goal, wheel, snap);
        let ease = 1.-(-ZOOM_RESPONSE*dt).exp();
        self.zoom += (self.goal-self.zoom)*ease;
        if (self.goal-self.zoom).abs() < 0.0005 { self.zoom = self.goal; }
        if self.zoom == 0. {
            self.close_view = None;
            self.bias = Vec3::ZERO;
            return full;
        }
        if (adjusting || holding && self.room==Room3d::Exam) && let Some(p) = ray.and_then(|r| super::plane(r,site.y)) {
            let bias = (p-site).clamp_length_max(PAN_LIMIT);
            self.bias = self.bias.lerp(bias, if adjusting { 0.5 } else { ease*0.35 });
            if self.bias.distance_squared(bias)<0.0000001 { self.bias = bias; }
        }
        let z = self.zoom;
        // Reach the working zone before the last part of the dolly.
        // The action strip lives above the field. Leave room for extraction to the right.
        let framing = if self.room==Room3d::Op { Vec3::X*0.018*z } else { Vec3::ZERO };
        let mut focus = full.focus.lerp(site+self.bias+framing, 1.-(1.-z).powi(2));
        if let Some(prev) = self.close_view {
            // Ease across sockets on the transition to a follow-up step.
            if focus.distance_squared(prev.focus)>0.0000001 { focus = prev.focus.lerp(focus,ease); }
        }
        let direction = (full.eye-full.focus).normalize().lerp(Vec3::Y,0.38*z).normalize();
        let distance = full.eye.distance(full.focus)*(1.-z) + CLOSE_DISTANCE*z;
        let angle = full.half_height/full.eye.distance(full.focus);
        let half_height = distance*(angle*(1.-z)+(CLOSE_FOV.to_radians()*0.5).tan()*z);
        let view = View { eye: focus+direction*distance, focus, half_height };
        self.close_view = Some(view);
        view
    }

    fn frame_closure(&mut self,table:&TablePlacement,focus:Vec3,eye:Vec3,fov:f32)->View {
        if !self.closure {
            self.start=self.close_view.unwrap_or_else(||self.start.glide(self.room.view(self.station,table),self.elapsed));
            self.closure=true;
            self.elapsed=0.;
            self.bump=0.;
        }
        let target=View{eye:focus+eye,focus,half_height:eye.length()*(0.5*fov.to_radians()).tan()};
        let view=self.start.glide(target,self.elapsed);
        self.close_view=Some(view);
        view
    }

    pub fn after_access(&mut self) {
        if let Some(view)=self.close_view.take() { self.start=view; }
        self.closure=false;
        self.elapsed=0.;
        self.bias=Vec3::ZERO;
        self.goal=CLOSE;
        self.zoom=CLOSE;
    }

    pub fn go(&mut self, station: Station, table: &TablePlacement) {
        if self.station != station {
            self.start = self.close_view.take().unwrap_or_else(||
                self.start.glide(self.room.view(self.station, table), self.elapsed));
            self.closure=false;
            self.zoom = 0.;
            self.goal = 0.;
            self.expanded = false;
            self.bias = Vec3::ZERO;
            self.elapsed = 0.;
            self.hover = None;
            self.station = station;
        }
    }
}

pub(super) fn pointer_pixel(window: Vec2, cursor: Vec2, target: Vec2) -> Option<Vec2> {
    let bounds = super::viewport(window);
    bounds.contains(cursor).then(|| (cursor - bounds.min) / bounds.size() * target)
}

pub(super) fn cursor_ray(room:Room3d,window: &Window, lens: &Camera, global: &GlobalTransform) -> Option<Ray3d> {
    let pixel = pointer_pixel(window.size(), window.cursor_position()?, lens.logical_viewport_size()?)?;
    lens.viewport_to_world(global, pixel).ok().map(|ray|room.local_ray(ray))
}

impl Room3d {
    pub(super) fn pick(self, ray: Ray3d, table: &TablePlacement) -> Option<Station> {
        use std::sync::LazyLock;
        static OFFICE: LazyLock<[(Station, Aabb3d); 4]> = LazyLock::new(office::stations);
        static EXAM: LazyLock<[(Station, Aabb3d); 4]> = LazyLock::new(super::exam::stations);
        let cast = RayCast3d::from_ray(ray, 30.);
        let stations: &[_] = match self {
            Self::ClinicHub => return None,
            Self::Office => OFFICE.as_slice(),
            Self::Exam => EXAM.as_slice(),
            Self::Op => table.stations.get_or_init(||layout::station_bounds(table.pad_bounds())),
        };
        stations.iter()
            .filter_map(|(station, bounds)| cast.aabb_intersection_at(bounds).map(|d| (*station, d)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|hit| hit.0)
    }
}

#[expect(clippy::too_many_arguments, clippy::type_complexity, reason = "Bevy injects system parameters and uses query filters for disjoint access")]
pub(super) fn navigate(
    mut rig: ResMut<Rig>,
    mode: Res<Mode>,
    mut work: ResMut<Workspace>,
    table: Res<TablePlacement>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    scroll: Option<Res<AccumulatedMouseScroll>>,
    panel: Option<Res<super::dev::Panel>>,
    view_state: Option<Res<super::clinic_fps::LocalView>>,
    sockets: Query<(&PatientRoot, &PatientSockets)>,
    seam: Query<&GlobalTransform, With<super::fx::SeamRoot>>,
    mut camera: Single<(&Camera, &GlobalTransform, &mut Transform, &mut Projection),
        (With<Camera3d>, With<OpCamera>)>,
) {
    if rig.room==Room3d::ClinicHub { return; }
    // Reframe even on the consumed F9 jump edge, without replaying its click.
    let input=window.focused && !panel.is_some_and(|p|p.blocking()) && !view_state.is_some_and(|v|v.gliding());
    let (lens, global, pose, projection) = &mut *camera;
    let button = ui::button_at(&window, &rig, &work.case);
    let click = mouse.just_pressed(MouseButton::Left);
    rig.hover = None;
    let done = work.case.done();
    let bench = work.bench_mut(rig.room);
    if !window.focused || !mouse.pressed(MouseButton::Left) {
        bench.drop_floor();
    }

    if mode.menu == ui::MenuState::Hidden && !mode.is_changed() && input {
        #[cfg(debug_assertions)]
        for (key, station) in [
            (KeyCode::Digit1, Station::Overview),
            (KeyCode::Digit2, Station::PrepTable),
            (KeyCode::Digit3, Station::Patient),
            (KeyCode::Digit4, Station::Diagnostics),
        ] {
            if rig.room == Room3d::Op && keys.just_pressed(key) {
                bench.drop_floor();
                bench.release();
                rig.go(station, &table);
                rig.elapsed = GLIDE;
            }
        }

        if rig.room != Room3d::Office && keys.just_pressed(KeyCode::KeyR) {
            bench.reset_floor();
        }
        if wants_overview(rig.room, keys.just_pressed(KeyCode::Escape), mouse.just_pressed(MouseButton::Right),
            click && button == Some(ui::Button::Overview))
        {
            bench.drop_floor();
            rig.go(Station::Overview, &table);
        } else if click && button == Some(ui::Button::Chart) {
            rig.expanded = !rig.expanded;
        } else if click && button == Some(ui::Button::Office) {
            rig.pending = Some(Station::Office);
        } else if click && button == Some(ui::Button::Exam) {
            rig.pending = Some(Station::ExamDoor);
        } else if !done && !rig.zoomed() && rig.locked() && (button.is_none() || bench.dragging_floor())
            && let Some(ray) = cursor_ray(rig.room,&window, lens, global)
        {
            let prop = rig.room != Room3d::Office && bench.floor_pointer(ray, click);
            if !prop {
                rig.hover = rig.room.pick(ray, &table);
                if click && let Some(station) = rig.hover {
                    match (rig.room, station) {
                        (Room3d::Office, _) | (_, Station::Office) => rig.pending = Some(station),
                        (Room3d::Exam, Station::OpDoor) => rig.go(Station::Clipboard, &table),
                        _ => rig.go(station, &table),
                    }
                }
            }
        }
    }

    rig.elapsed = (rig.elapsed + time.delta_secs()).min(GLIDE);
    let mut view = rig.start.glide(rig.room.view(rig.station, &table), rig.elapsed);
    let held = input && bench.held().is_some();
    if rig.room==Room3d::Op && rig.station==Station::Patient && work.case.plan.focused()
        && let Some((_,sites))=sockets.iter().find(|(root,_)|root.0==rig.room) {
        let s=sites.get(work.case.zone());
        let anchor=work.case.plan.closure.site;
        let rotation=s.frame;
        let focus=seam.single().map_or_else(
            |_| s.world_pos+rotation*anchor.tangent().translation+Vec3::Y*super::fx::FIELD_HEIGHT,
            GlobalTransform::translation);
        view=rig.frame_closure(&table,focus,rotation*anchor.profile.eye,anchor.profile.fov);
    } else if rig.station == Station::Patient && (rig.locked() || rig.zoom==CLOSE)
        && let Some((_, sites)) = sockets.iter().find(|(root,_)| root.0 == rig.room)
    {
        let wheel = scroll.filter(|_| input).map_or(0., |s| match s.unit {
            MouseScrollUnit::Line => s.delta.y, MouseScrollUnit::Pixel => s.delta.y / 100.,
        });
        let snap = input && keys.just_pressed(KeyCode::KeyZ);
        let ray = if held || snap || wheel != 0. { cursor_ray(rig.room,&window, lens, global) } else { None };
        let full=rig.room.view(Station::Patient,&table);
        let locked=rig.locked();
        let target=rig.inspect(full,sites,work.case.zone(),ray,if locked{wheel}else{0.},locked && snap,held,time.delta_secs());
        view=rig.start.glide(target,rig.elapsed);
        if !rig.locked(){rig.close_view=Some(view);}
    }
    if rig.room==Room3d::Op && rig.station==Station::Monitor && rig.expanded {
        view.half_height/=super::ui::MONITOR_ZOOM;
    }
    let mut current = view.pose();
    if rig.bump > 0. {
        rig.bump = (rig.bump - time.delta_secs()).max(0.);
        let t = 0.24 - rig.bump;
        current.translation += current.rotation * Vec3::Y * STEP_BUMP * (-17.*t).exp() * (34.*t).cos();
    }
    current.translation+=rig.room.offset();
    pose.set_if_neq(current);
    let fov = view.fov(super::viewport(window.size()).size());
    let near = if matches!(rig.room,Room3d::Op|Room3d::Exam) || rig.station == Station::Patient || view.eye.distance(view.focus)<1.12 {
        PATIENT_NEAR
    } else { 0.82 };
    if let Projection::Perspective(p) = projection.bypass_change_detection()
        && (p.fov != fov || p.near != near) {
        p.fov = fov;
        p.near = near;
        projection.set_changed();
    }
}

fn wants_overview(room: Room3d, escape: bool, right: bool, overview: bool) -> bool {
    escape || overview || (room != Room3d::Op && right)
}

#[test]
fn operating_room_reserves_right_mouse_for_the_jaws() {
    assert!(!wants_overview(Room3d::Op,false,true,false));
    assert!(wants_overview(Room3d::Op,true,false,false));
    assert!(wants_overview(Room3d::Op,false,false,true));
    assert!(wants_overview(Room3d::Exam,false,true,false));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closure_cancel_mid_glide_and_complete_return_to_overview() {
        let table=TablePlacement::default();
        let mut r=Rig::default();
        for elapsed in [GLIDE*0.45,GLIDE] {
            r.go(Station::Patient,&table);
            let p=super::super::seam::STANDARD;
            r.frame_closure(&table,Vec3::ZERO,p.eye,p.fov);
            assert!(r.closure && !r.locked());
            r.elapsed=elapsed;
            let v=r.frame_closure(&table,Vec3::ZERO,p.eye,p.fov);
            assert!(v.eye.distance(v.focus)>PATIENT_NEAR);
            r.go(Station::Overview,&table);
            assert_eq!(r.start.eye,v.eye);
            assert!(!r.closure && !r.zoomed() && r.close_view.is_none());
        }
    }

    #[test]
    fn finishing_access_glides_out_and_clinic_resets_all_focus() {
        let table=TablePlacement::default();
        let p=super::super::seam::STANDARD;
        let mut r=Rig::default();
        r.go(Station::Patient,&table);
        r.frame_closure(&table,Vec3::ZERO,p.eye,p.fov);
        r.elapsed=GLIDE;
        let end=r.frame_closure(&table,Vec3::ZERO,p.eye,p.fov);
        r.after_access();
        assert_eq!(r.start.eye,end.eye);
        assert!(r.zoomed() && !r.closure && !r.locked() && r.close_view.is_none());
        r.enter(Room3d::ClinicHub);
        assert_eq!(r.zoom,FULL);
        assert!(r.locked() && !r.zoomed() && !r.closure);
    }

    #[test]
    fn zoom_clamps_snaps_and_resets_on_exit() {
        assert_eq!(zoom_goal(0.1,-40.,false), FULL);
        assert_eq!(zoom_goal(0.9,40.,false), CLOSE);
        assert_eq!(zoom_goal(0.,1.,false), WHEEL_STEP);
        assert_eq!(zoom_goal(0.4,0.,true), CLOSE);
        assert_eq!(zoom_goal(1.,0.,true), FULL);
        let mut rig = Rig { station: Station::Patient, zoom: CLOSE, goal: CLOSE, ..default() };
        rig.go(Station::Overview, &TablePlacement::default());
        assert_eq!((rig.goal,rig.zoom),(FULL,FULL));
    }

    #[test]
    fn office_door_returns_to_op_and_escape_only_leaves_the_station() {
        let table = TablePlacement::default();
        let mut rig = Rig::default();
        rig.enter(Room3d::Office);
        assert_eq!((rig.room, rig.station), (Room3d::Office, Station::Overview));
        let eye = rig.room.view(rig.station, &table).eye;
        let door = Ray3d::new(eye, Dir3::new(Vec3::new(-1.6, 1., -1.) - eye).unwrap());
        assert_eq!(rig.room.pick(door, &table), Some(Station::OpDoor));
        rig.enter(Room3d::Op);
        assert!(rig.locked() && !rig.zoomed());
        rig.go(Station::PrepTable, &table);
        rig.elapsed = GLIDE;

        let mut app = App::new();
        app.insert_resource(rig).insert_resource(table)
            .init_resource::<Workspace>().init_resource::<Mode>().init_resource::<Time>()
            .init_resource::<ButtonInput<KeyCode>>().init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, navigate);
        app.world_mut().spawn(Window { focused: true, ..default() });
        app.world_mut().spawn((Camera3d::default(), OpCamera, overview(Vec2::new(1280., 720.))));
        app.update();
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Escape);
        app.update();
        let rig = app.world().resource::<Rig>();
        assert_eq!((rig.room, rig.station, rig.pending), (Room3d::Op, Station::Overview, None));
    }

    #[test]
    fn lens_sweeps_stay_below_boom_and_clear_each_fixture() {
        let table=TablePlacement::default();
        for station in [Station::PrepTable,Station::Monitor,Station::Patient,Station::Diagnostics] {
            let from=Station::Overview.view(&table);
            let to=station.view(&table);
            for k in 0..=48 {
                let v=from.glide(to,GLIDE*k as f32/48.);
                assert!(v.eye.x>layout::LEFT && v.eye.x<layout::RIGHT && v.eye.z>layout::BACK);
                assert!(v.eye.y<layout::CEILING && v.eye.y>layout::PAD_TOP);
                for head in layout::HEADS {
                    assert!(head.distance(v.eye)>0.22);
                }
            }
        }
        let eye=Station::Overview.view(&table).eye;
        for p in [layout::TRAY.top,PREP.top,layout::monitor(),layout::XRAY] {
            let expected=if p==layout::XRAY {Station::Diagnostics}
                else if p==layout::monitor(){Station::Monitor}else{Station::PrepTable};
            assert_eq!(Room3d::Op.pick(Ray3d::new(eye,Dir3::new(p-eye).unwrap()),&table),Some(expected));
        }
    }

    #[test]
    fn overview_rays_select_only_work_surfaces() {
        let table = TablePlacement::default();
        let eye = Station::Overview.view(&table).eye;
        let hit = |p| Room3d::Op.pick(Ray3d::new(eye, Dir3::new(p - eye).unwrap()), &table);
        assert_eq!(hit(PREP.top), Some(Station::PrepTable));
        assert_eq!(hit(Vec3::Y), Some(Station::Patient));
        assert_eq!(hit(XRAY), Some(Station::Diagnostics));
        assert_eq!(hit(monitor()), Some(Station::Monitor));
        assert_eq!(hit(Vec3::new(0., 2.2, 0.)), None);
    }

    #[test]
    fn reverse_mid_glide_starts_here_and_locks_at_overview() {
        let table = TablePlacement::default();
        let mut rig = Rig::default();
        rig.go(Station::Patient, &table);
        rig.elapsed = GLIDE / 3.;
        let mid = rig.start.glide(Station::Patient.view(&table), rig.elapsed);
        rig.go(Station::Overview, &table);
        assert_eq!(rig.start.pose(), mid.pose());
        let end = Station::Overview.view(&table);
        assert_eq!(rig.start.glide(end, GLIDE).pose(), end.pose());
    }
}
