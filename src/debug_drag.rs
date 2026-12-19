use crate::pixel::*;
use bevy::math::Vec2;

pub struct Handle {
    pub id: &'static str,
    pub room: &'static str,
    pub base: (i32, i32, i32, i32),
    pub offset: (i32, i32),
}
pub struct DebugDrag {
    pub active: bool,
    pub overlay: bool,
    pub slow_mo: bool,
    pub telemetry: bool,
    pub selected: Option<usize>,
    dragging: Option<(&'static str, Vec2, (i32, i32))>,
    handles: [Handle; 7],
}
impl Default for DebugDrag {
    fn default() -> Self {
        let handles = [
            ("op_lamp", "op_room", (234, -3, 182, 89)),
            ("op_shelves", "op_room", (420, 112, 217, 96)),
            ("op_trolley_left", "op_room", (8, 253, 186, 87)),
            ("op_trolley_right", "op_room", (443, 251, 186, 89)),
            ("op_table", "op_room", (180, 151, 274, 171)),
            ("op_display", "op_room", (12, 14, 169, 147)),
            // Theatre coordinates plus view::SHIFT (109, 10).
            ("op_closeup_table", "op_closeup", (114, 49, 412, 269)),
        ].map(|(id, room, base)| Handle {
            id, room, base, offset: (0, 0),
        });
        Self { active: false, overlay: false, slow_mo: false, telemetry: false, selected: None, dragging: None, handles }
    }
}
impl DebugDrag {
    pub fn toggle_overlay(&mut self) {
        self.overlay = !self.overlay;
        println!("DEBUG overlay={}", self.overlay);
    }
    pub fn toggle_slow_mo(&mut self) {
        self.slow_mo = !self.slow_mo;
        println!("DEBUG slow_mo={}", self.slow_mo);
    }
    pub fn toggle_telemetry(&mut self) {
        self.telemetry = !self.telemetry;
        println!("DEBUG telemetry={}", self.telemetry);
    }
    pub fn toggle(&mut self) {
        if self.dragging.take().is_some() { self.print_selected(); }
        self.active = !self.active;
    }
    pub fn offset(&self, id: &str) -> (i32, i32) {
        self.handles.iter().find(|h| h.id == id).map_or((0, 0), |h| h.offset)
    }
    pub fn dragging(&self) -> bool { self.dragging.is_some() }
    pub fn update(&mut self, view: &'static str, mouse: Vec2, clicked: bool, down: bool) -> bool {
        if !self.active { return false; }
        let was_dragging = self.dragging.is_some();
        if let Some((room, start, offset)) = self.dragging {
            if room == view && mouse.x >= 0. && mouse.y >= 0. {
                if let Some(i) = self.selected {
                    let delta = (mouse - start).round();
                    self.handles[i].offset = (offset.0 + delta.x as i32, offset.1 + delta.y as i32);
                }
            }
            if room != view || !down {
                self.print_selected();
                self.dragging = None;
            }
        }
        if self.selected.is_some_and(|i| self.handles[i].room != view) {
            self.selected = None;
        }
        let hit = self.handles.iter().rposition(|h| {
            let (x, y, w, height) = h.base;
            let (dx, dy) = h.offset;
            h.room == view && mouse.x >= (x + dx) as f32 && mouse.y >= (y + dy) as f32
                && mouse.x < (x + dx + w) as f32 && mouse.y < (y + dy + height) as f32
        });
        if clicked && !was_dragging {
            self.selected = hit;
            if let Some(i) = hit { self.dragging = Some((view, mouse, self.handles[i].offset)); }
        }
        was_dragging || self.dragging.is_some() || hit.is_some()
    }
    fn print_handle(h: &Handle) {
        let (dx, dy) = h.offset;
        let (x, y, w, height) = h.base;
        println!("LAYOUT \"{}\" offset=({}, {}) rect=({}, {}, {}, {})", h.id, dx, dy, x + dx, y + dy, w, height);
    }
    fn print_selected(&self) {
        if let Some(i) = self.selected { Self::print_handle(&self.handles[i]); }
    }
    pub fn nudge(&mut self, dx: i32, dy: i32) {
        if let Some(i) = self.selected {
            self.dragging = None;
            self.handles[i].offset.0 += dx;
            self.handles[i].offset.1 += dy;
            self.print_selected();
        }
    }
    pub fn print_all(&self) { for h in &self.handles { Self::print_handle(h); } }
    pub fn reset(&mut self) {
        self.dragging = None;
        for h in &mut self.handles { h.offset = (0, 0); }
    }
    pub fn draw(&self, view: &str, c: &mut Canvas) {
        if !self.active { return; }
        for (i, h) in self.handles.iter().enumerate().filter(|(_, h)| h.room == view) {
            let (x, y, w, height) = h.base;
            let (dx, dy) = h.offset;
            let (x, y) = (x + dx, y + dy);
            let ink = if self.selected == Some(i) { GOLD } else { MINT };
            c.line(x, y, x + w - 1, y, ink);
            c.line(x, y, x, y + height - 1, ink);
            c.line(x + w - 1, y, x + w - 1, y + height - 1, ink);
            c.line(x, y + height - 1, x + w - 1, y + height - 1, ink);
            c.text(x.max(0), y.max(14), &format!("{} ({},{})", h.id, dx, dy), ink);
        }
        c.r(2, 2, 222, 11, NIGHT);
        c.text(4, 4, "DEBUG [F9] P=print BS=reset", GOLD);
    }
}
