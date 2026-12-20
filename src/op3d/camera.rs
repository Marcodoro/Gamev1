use bevy::prelude::*;

use super::{Mode, OpCamera, Room3d, Workspace, office, scene::TablePlacement, ui};

pub(super) const PREP: Vec3 = Vec3::new(-1.20, 0., 0.80);
pub(super) const XRAY: Vec3 = Vec3::new(-1.94, 1.72, -1.62);
const GLIDE: f32 = 0.38;
const MONITOR: Vec3 = Vec3::new(1.6925, 1.1465, -0.124);
const MONITOR_DISTANCE: f32 = 1.23;
const STEP_BUMP: f32 = 0.021;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Station {
    #[default]
    Overview,
    PrepTable,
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
            (Self::Office, _) => (Vec3::new(0., 1.74, 5.2), Vec3::Y * 1.04, 25.5_f32),
            (Self::Op, Station::PrepTable) => (PREP + Vec3::new(0.07, 1.90, 0.65), PREP + Vec3::Y * 0.89, 39.),
            (Self::Op, Station::Patient) => (
                table.point(Vec3::new(0., 2.38, 0.86)),
                table.point(Vec3::Y * 0.98),
                54.5,
            ),
            (Self::Op, Station::Diagnostics) => (XRAY + Vec3::Z * 1.38, XRAY, 38.),
            (Self::Op, Station::Monitor) => (
                MONITOR + Quat::from_rotation_y(super::scene::CART_YAW) * Vec3::NEG_Z * MONITOR_DISTANCE,
                MONITOR, 29.,
            ),
            (Self::Op, _) => (Vec3::new(0., 1.95, 6.85), Vec3::Y * 0.97, 22.8_f32),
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
        Transform::from_translation(self.eye).looking_at(self.focus, Dir3::Y)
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
        // Look past the lamp booms when locked over the pads.
        near: 0.82,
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
            bump: 0.,
        }
    }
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

    pub fn go(&mut self, station: Station, table: &TablePlacement) {
        if self.station != station {
            self.start = self.start.glide(self.room.view(self.station, table), self.elapsed);
            self.elapsed = 0.;
            self.hover = None;
            self.station = station;
        }
    }
}

pub(super) fn cursor_ray(window: &Window, lens: &Camera, global: &GlobalTransform) -> Option<Ray3d> {
    let pixel = window.cursor_position()? / window.size().max(Vec2::ONE) * lens.logical_viewport_size()?;
    lens.viewport_to_world(global, pixel).ok()
}

impl Room3d {
    fn pick(self, ray: Ray3d, table: &TablePlacement) -> Option<Station> {
        let cast = RayCast3d::from_ray(ray, 30.);
        let stations: &[_] = match self {
            Self::Office => &office::stations(),
            Self::Op => &[
                (Station::PrepTable, Aabb3d::new(PREP + Vec3::Y * 0.55, Vec3::new(0.50, 0.35, 0.45))),
                (Station::Patient, table.pad_bounds()),
                (Station::Diagnostics, Aabb3d::new(XRAY, Vec3::new(0.54, 0.41, 0.06))),
                (Station::Monitor, Aabb3d::new(MONITOR - Vec3::Y*0.28, Vec3::new(0.44, 0.53, 0.47))),
            ],
        };
        stations.iter()
            .filter_map(|(station, bounds)| cast.aabb_intersection_at(bounds).map(|d| (*station, d)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|hit| hit.0)
    }
}

pub(super) fn navigate(
    mut rig: ResMut<Rig>,
    mode: Res<Mode>,
    mut work: ResMut<Workspace>,
    table: Res<TablePlacement>,
    window: Single<&Window>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    mut camera: Single<(&Camera, &GlobalTransform, &mut Transform, &mut Projection),
        (With<Camera3d>, With<OpCamera>)>,
) {
    let (lens, global, pose, projection) = &mut *camera;
    let cursor = window.cursor_position();
    let button = ui::button_at(cursor, &rig, work.case.done());
    let click = mouse.just_pressed(MouseButton::Left);
    rig.hover = None;
    if !window.focused || !mouse.pressed(MouseButton::Left) {
        work.bench.drop_floor();
    }

    if mode.menu == ui::MenuState::Hidden && !mode.is_changed() && window.focused {
        #[cfg(debug_assertions)]
        for (key, station) in [
            (KeyCode::Digit1, Station::Overview),
            (KeyCode::Digit2, Station::PrepTable),
            (KeyCode::Digit3, Station::Patient),
            (KeyCode::Digit4, Station::Diagnostics),
        ] {
            if rig.room == Room3d::Op && keys.just_pressed(key) {
                work.bench.drop_floor();
                work.bench.release();
                rig.go(station, &table);
                rig.elapsed = GLIDE;
            }
        }

        if rig.room == Room3d::Op && keys.just_pressed(KeyCode::KeyR) {
            work.bench.reset_floor();
        }
        if keys.just_pressed(KeyCode::Escape) || mouse.just_pressed(MouseButton::Right)
            || (click && button == Some(ui::Button::Overview))
        {
            work.bench.drop_floor();
            rig.go(Station::Overview, &table);
        } else if click && button == Some(ui::Button::Office) {
            rig.pending = Some(Station::Office);
        } else if !rig.zoomed() && rig.locked() && (button.is_none() || work.bench.dragging_floor())
            && let Some(ray) = cursor_ray(&window, lens, global)
        {
            let prop = rig.room == Room3d::Op && work.bench.floor_pointer(ray, click);
            if !prop {
                rig.hover = rig.room.pick(ray, &table);
                if click && let Some(station) = rig.hover {
                    if rig.room == Room3d::Office { rig.pending = Some(station); }
                    else { rig.go(station, &table); }
                }
            }
        }
    }

    rig.elapsed = (rig.elapsed + time.delta_secs()).min(GLIDE);
    let view = rig.start.glide(rig.room.view(rig.station, &table), rig.elapsed);
    let mut current = view.pose();
    if rig.bump > 0. {
        rig.bump = (rig.bump - time.delta_secs()).max(0.);
        let t = 0.24 - rig.bump;
        current.translation += current.rotation * Vec3::Y * STEP_BUMP * (-17.*t).exp() * (34.*t).cos();
    }
    pose.set_if_neq(current);
    let fov = view.fov(window.size());
    if let Projection::Perspective(p) = projection.bypass_change_detection() && p.fov != fov {
        p.fov = fov;
        projection.set_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn overview_rays_select_only_work_surfaces() {
        let table = TablePlacement::default();
        let eye = Station::Overview.view(&table).eye;
        let hit = |p| Room3d::Op.pick(Ray3d::new(eye, Dir3::new(p - eye).unwrap()), &table);
        assert_eq!(hit(PREP + Vec3::Y * 0.84), Some(Station::PrepTable));
        assert_eq!(hit(Vec3::Y), Some(Station::Patient));
        assert_eq!(hit(XRAY), Some(Station::Diagnostics));
        assert_eq!(hit(MONITOR), Some(Station::Monitor));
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
