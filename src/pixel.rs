//! Small raster primitives and the clinic's hand-lettered 5x7 type.
//! Screen and interaction coordinates share the same 640 x 360 grid.
pub const W: usize = 640;
pub const H: usize = 360;
pub type Ink = u32;
pub const NIGHT: Ink = 0x101c29;
pub const INK: Ink = 0x192f3c;
pub const SLATE: Ink = 0x345260;
pub const STEEL: Ink = 0x668594;
pub const SILVER: Ink = 0xabc4bd;
pub const LIGHT: Ink = 0xe6eee0;
pub const PAPER: Ink = 0xffefc9;
pub const RULE: Ink = 0xd4bf98;
pub const MINT: Ink = 0x8fe6bd;
pub const TEAL: Ink = 0x25736e;
pub const SEA: Ink = 0x469b8d;
pub const GOLD: Ink = 0xffc15b;
pub const RUST: Ink = 0xa84436;
pub const CORAL: Ink = 0xff795c;
pub const WOOD: Ink = 0x844938;
pub const BROWN: Ink = 0x502f2c;
pub const WHITE: Ink = 0xfff9df;

pub struct Canvas<'a>(pub &'a mut [u8], i32, i32, bool);
impl<'a> Canvas<'a> {
    pub fn new(pixels: &'a mut [u8]) -> Self {
        Self(pixels, 0, 0, false)
    }
    pub fn euros(&mut self, active: bool) {
        self.3 = active;
    }
    pub fn offset(&mut self, dx: i32, dy: i32) -> Canvas<'_> {
        Canvas(self.0, self.1 + dx, self.2 + dy, self.3)
    }
}

fn rgba(c: Ink) -> [u8; 4] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
}

impl Canvas<'_> {
    pub fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink) {
        let (x, y) = (x + self.1, y + self.2);
        let start = x.max(0) as usize;
        let end = (x + w).clamp(0, W as i32) as usize;
        if start >= end {
            return;
        }
        let color = rgba(c);
        let (pixels, _) = self.0.as_chunks_mut::<4>();
        for row in y.max(0)..(y + h).min(H as i32) {
            let at = row as usize * W;
            pixels[at + start..at + end].fill(color);
        }
    }
    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, edge: Ink, c: Ink) {
        self.r(x, y, w, h, edge);
        self.r(x + 1, y + 1, w - 2, h - 2, c);
    }
    pub fn line(&mut self, mut x: i32, mut y: i32, x1: i32, y1: i32, c: Ink) {
        let dx = (x1 - x).abs();
        let dy = -(y1 - y).abs();
        let sx = if x < x1 { 1 } else { -1 };
        let sy = if y < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.r(x, y, 1, 1, c);
            if x == x1 && y == y1 {
                break;
            }
            let e = 2 * err;
            if e >= dy {
                err += dy;
                x += sx;
            }
            if e <= dx {
                err += dx;
                y += sy;
            }
        }
    }
    pub fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, c: Ink) {
        for dy in -h..=h {
            let a = (((h * h - dy * dy) as f32).sqrt() * w as f32 / h.max(1) as f32).round() as i32;
            self.r(x - a, y + dy, 2 * a + 1, 1, c);
        }
    }
    pub fn dot(&mut self, x: i32, y: i32, r: i32, c: Ink) {
        self.oval(x, y, r, r, c);
    }
    pub fn ring(&mut self, x: i32, y: i32, r: i32, c: Ink) {
        for i in -r..=r {
            let d = (((r * r - i * i) as f32).sqrt()).round() as i32;
            for (dx, dy) in [(i, d), (i, -d), (d, i), (-d, i)] {
                self.r(x + dx, y + dy, 1, 1, c);
            }
        }
    }
    pub fn cross(&mut self, x: i32, y: i32, s: i32, c: Ink) {
        self.r(x - s, y - 3 * s, 2 * s, 6 * s, c);
        self.r(x - 3 * s, y - s, 6 * s, 2 * s, c);
    }
    pub fn text(&mut self, x: i32, y: i32, label: &str, c: Ink) {
        self.print(x, y, label, c, 1);
    }
    pub fn center(&mut self, x: i32, y: i32, label: &str, c: Ink, s: i32) {
        self.print(x - width(label) * s / 2, y, label, c, s);
    }
    pub fn right(&mut self, x: i32, y: i32, label: &str, c: Ink) {
        self.text(x - width(label), y, label, c);
    }
    pub fn print(&mut self, mut x: i32, y: i32, label: &str, c: Ink, s: i32) {
        for ch in label.chars() {
            let rows = glyph(if self.3 && ch == '$' { '€' } else { ch });
            for (dy, mut row) in rows.into_iter().enumerate() {
                while row != 0 {
                    self.r(
                        x + (4 - row.trailing_zeros() as i32) * s,
                        y + dy as i32 * s,
                        s,
                        s,
                        c,
                    );
                    row &= row - 1;
                }
            }
            x += advance(ch) * s;
        }
    }
    pub fn dash(&mut self, x: i32, y: i32, w: i32, c: Ink) {
        for i in (0..w).step_by(5) {
            self.r(x + i, y, 3, 1, c);
        }
    }
    pub fn bar(&mut self, x: i32, y: i32, w: i32, amount: f32, c: Ink, back: Ink) {
        self.r(x, y, w, 5, back);
        self.r(x, y, (amount.clamp(0., 1.) * w as f32).round() as i32, 5, c);
    }
}
pub fn width(label: &str) -> i32 {
    (label.chars().map(advance).sum::<i32>() - 1).max(0)
}
fn advance(ch: char) -> i32 {
    match ch {
        ' ' | '.' | ',' | '!' | ':' | ';' | '\'' => 3,
        'i' | 'I' | '(' | ')' | '[' | ']' => 4,
        _ => 6,
    }
}
fn glyph(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [15, 16, 16, 16, 16, 16, 15],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [15, 16, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [28, 8, 8, 8, 8, 8, 28],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        '€' => [7, 8, 30, 8, 30, 8, 7],
        '$' => [4, 15, 20, 14, 5, 30, 4],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 25, 21, 19, 19, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 27, 17],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        'Ä' | 'ä' => [10, 0, 14, 17, 31, 17, 17],
        'Ö' | 'ö' => [10, 0, 14, 17, 17, 17, 14],
        'Ü' | 'ü' => [10, 0, 17, 17, 17, 17, 14],
        'ß' => [12, 18, 18, 20, 18, 18, 20],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        '+' => [0, 4, 4, 31, 4, 4, 0],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        '%' => [25, 25, 2, 4, 8, 19, 19],
        ':' => [0, 16, 16, 0, 16, 16, 0],
        '.' => [0, 0, 0, 0, 0, 24, 24],
        ',' => [0, 0, 0, 0, 8, 8, 16],
        '!' => [16, 16, 16, 16, 16, 0, 16],
        '?' => [14, 17, 1, 2, 4, 0, 4],
        '(' => [4, 8, 16, 16, 16, 8, 4],
        ')' => [16, 8, 4, 4, 4, 8, 16],
        '>' => [0, 16, 8, 4, 8, 16, 0],
        '<' => [0, 1, 2, 4, 2, 1, 0],
        '=' => [0, 0, 31, 0, 31, 0, 0],
        '\'' => [16, 16, 0, 0, 0, 0, 0],
        '"' => [10, 10, 0, 0, 0, 0, 0],
        '#' => [10, 10, 31, 10, 31, 10, 10],
        '|' => [4, 4, 4, 4, 4, 4, 4],
        _ => [0; 7],
    }
}
