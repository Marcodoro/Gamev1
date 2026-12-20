use bevy::prelude::*;

use super::{Mode, OpCamera, scene::TablePlacement, ui};

pub(super) const PREP: Vec3 = Vec3::new(-1.20, 0., 0.80);
pub(super) const XRAY: Vec3 = Vec3::new(-1.94, 1.72, -1.62);
const GLIDE: f32 = 0.38;

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(super) enum Station {
    #[default]
    Overview,
    PrepTable,
    Patient,
    Diagnostics,
}

impl Station {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Overview => "OVERVIEW",
            Self::PrepTable => "PREP TABLE",
            Self::Patient => "PATIENT",
            Self::Diagnostics => "X-RAY",
        }
    }

    fn view(self, table: &TablePlacement) -> View {
        let (eye, focus, degrees) = match self {
            Self::Overview => (Vec3::new(0., 1.95, 6.85), Vec3::Y * 0.97, 22.8_f32),
            Self::PrepTable => (PREP + Vec3::new(0.07, 1.90, 0.65), PREP + Vec3::Y * 0.89, 39.),
            Self::Patient => (
                table.point(Vec3::new(0., 2.38, 0.86)),
                table.point(Vec3::Y * 0.98),
                54.5,
            ),
            Self::Diagnostics => (XRAY + Vec3::Z * 1.38, XRAY, 38.),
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
    pub station: Station,
    start: View,
    elapsed: f32,
    pub hover: Option<Station>,
}

impl Default for Rig {
    fn default() -> Self {
        Self {
            station: Station::Overview,
            start: Station::Overview.view(&TablePlacement::default()),
            elapsed: GLIDE,
            hover: None,
        }
    }
}

impl Rig {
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
            self.start = self.start.glide(self.station.view(table), self.elapsed);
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

fn pick(ray: Ray3d, table: &TablePlacement) -> Option<Station> {
    // Limit the patient hit volume to the pads and rails, not the air below them.
    let cast = RayCast3d::from_ray(ray, 30.);
    [
        (Station::PrepTable, Aabb3d::new(PREP + Vec3::Y * 0.55, Vec3::new(0.50, 0.35, 0.45))),
        (Station::Patient, table.pad_bounds()),
        (Station::Diagnostics, Aabb3d::new(XRAY, Vec3::new(0.54, 0.41, 0.06))),
    ].into_iter()
        .filter_map(|(station, bounds)| cast.aabb_intersection_at(&bounds).map(|d| (station, d)))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|hit| hit.0)
}

pub(super) fn navigate(
    mut rig: ResMut<Rig>,
    mode: Res<Mode>,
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
    let button = ui::button_at(cursor, rig.zoomed());
    let click = mouse.just_pressed(MouseButton::Left);
    rig.hover = None;

    if !mode.is_changed() && window.focused {
        #[cfg(debug_assertions)]
        for (key, station) in [
            (KeyCode::Digit1, Station::Overview),
            (KeyCode::Digit2, Station::PrepTable),
            (KeyCode::Digit3, Station::Patient),
            (KeyCode::Digit4, Station::Diagnostics),
        ] {
            if keys.just_pressed(key) {
                rig.go(station, &table);
                rig.elapsed = GLIDE;
            }
        }

        if keys.just_pressed(KeyCode::Escape) || mouse.just_pressed(MouseButton::Right)
            || (click && button == Some(ui::Button::Overview))
        {
            rig.go(Station::Overview, &table);
        } else if !rig.zoomed() && rig.locked() && button.is_none()
            && let Some(ray) = cursor_ray(&window, lens, global)
        {
            rig.hover = pick(ray, &table);
            if click && let Some(station) = rig.hover {
                rig.go(station, &table);
            }
        }
    }

    rig.elapsed = (rig.elapsed + time.delta_secs()).min(GLIDE);
    let view = rig.start.glide(rig.station.view(&table), rig.elapsed);
    pose.set_if_neq(view.pose());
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
    fn overview_rays_select_only_work_surfaces() {
        let table = TablePlacement::default();
        let eye = Station::Overview.view(&table).eye;
        let hit = |p| pick(Ray3d::new(eye, Dir3::new(p - eye).unwrap()), &table);
        assert_eq!(hit(PREP + Vec3::Y * 0.84), Some(Station::PrepTable));
        assert_eq!(hit(Vec3::Y), Some(Station::Patient));
        assert_eq!(hit(XRAY), Some(Station::Diagnostics));
        assert_eq!(hit(Vec3::new(1.7, 1., 0.)), None);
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
