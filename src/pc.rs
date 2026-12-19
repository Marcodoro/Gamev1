//! St. Klemm's workstation. Window state is local to this visit.
//! Actions and money live in Game/Career, just like the physical shortcuts.
use crate::{
    career::Career,
    game::{Game, Page},
    pixel::*,
    stock::{CATALOG, NIGHT_RISK},
};
use bevy::math::Vec2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum App {
    Finance,
    Build,
    Orders,
    Night,
    Contacts,
    Mail,
}
use App::*;
const APPS: &[App] = &[Finance, Build, Orders, Night, Contacts, Mail];
impl App {
    fn title(self) -> &'static str {
        match self {
            Finance => "Finanzen",
            Build => "Klinikbau",
            Orders => "Bestellungen",
            Night => "Schwarzmarkt",
            Contacts => "Kontakte",
            Mail => "E-Mail",
        }
    }
}
#[derive(Default)]
pub struct Desktop {
    pub app: Option<App>,
    pub minimized: bool,
    pub selected: usize,
}
impl Desktop {
    fn open(&mut self, app: App) {
        self.app = Some(app);
        self.minimized = false;
        self.selected = 0;
    }
    fn active(&self) -> Option<App> {
        self.app.filter(|_| !self.minimized)
    }
}
pub const CLOSE: usize = 26;
const MIN: usize = 27;
const RESTORE: usize = 28;
const EXIT: usize = 29;
const SELECT: usize = 30;
const BUY: usize = 40;

impl Game {
    pub fn pc_choice(&mut self, n: usize) {
        match n {
            CLOSE => self.pc = Desktop::default(),
            MIN => self.pc.minimized = true,
            RESTORE => self.pc.minimized = false,
            EXIT => {
                self.pc = Desktop::default();
                self.page = Page::Desk;
            }
            20..=25 if self.pc.active().is_none() => {
                if let Some(app) = APPS.get(n - 20) {
                    self.pc.open(*app);
                }
            }
            30..=34 if matches!(self.pc.active(), Some(Contacts | Mail)) => {
                if n - SELECT < labels(self, self.pc.active().unwrap()).len() {
                    self.pc.selected = n - SELECT;
                }
            }
            BUY if matches!(self.pc.active(), Some(Contacts | Mail)) => {
                let note = message(self, self.pc.active().unwrap(), self.pc.selected);
                match note.action {
                    Link::Open(app) => self.pc.open(app),
                    Link::Stock => self.open_storage(),
                    Link::Mia => self.toggle_mia(),
                    Link::Contracts => self.choose(1),
                    Link::Audit => self.choose(3),
                    Link::Files => self.page = Page::Lobby,
                    Link::None => {}
                }
            }
            30..=31 if matches!(self.pc.active(), Some(Orders | Night)) => {
                self.pc.selected = n - SELECT
            }
            41 if matches!(self.pc.active(), Some(Orders | Night)) => self.open_storage(),
            BUY if matches!(self.pc.active(), Some(Orders | Night)) => {
                self.order_pack(CATALOG[self.pc.selected], self.pc.active() == Some(Night))
            }
            30..=35 if self.pc.active() == Some(Build) => self.pc.selected = n - SELECT,
            BUY if self.pc.active() == Some(Build) => self.buy_improvement(self.pc.selected),
            _ => {}
        }
    }
}

#[derive(Clone, Copy)]
struct Rect(i32, i32, i32, i32);
impl Rect {
    fn has(self, p: Vec2) -> bool {
        let Self(x, y, w, h) = self;
        (x as f32..(x + w) as f32).contains(&p.x) && (y as f32..(y + h) as f32).contains(&p.y)
    }
}
fn icon_pos(i: usize) -> Rect {
    Rect(22 + 100 * (i as i32 % 2), 30 + 87 * (i as i32 / 2), 88, 72)
}
fn row(i: usize) -> Rect {
    Rect(66, 88 + i as i32 * 29, 157, 25)
}
const RETURN: Rect = Rect(9, 326, 103, 26);
const TAB: Rect = Rect(122, 326, 143, 26);
const CROSS: Rect = Rect(560, 37, 23, 20);
const HIDE: Rect = Rect(533, 37, 23, 20);
const STORE: Rect = Rect(66, 242, 157, 26);
const CONFIRM: Rect = Rect(365, 242, 199, 26);

pub fn hit(g: &Game, p: Vec2) -> Option<usize> {
    if RETURN.has(p) {
        return Some(EXIT);
    }
    if TAB.has(p) && g.pc.app.is_some() {
        return Some(if g.pc.minimized { RESTORE } else { MIN });
    }
    let Some(app) = g.pc.active() else {
        return (0..APPS.len())
            .find(|&i| icon_pos(i).has(p))
            .map(|i| 20 + i);
    };
    if CROSS.has(p) {
        return Some(CLOSE);
    }
    if HIDE.has(p) {
        return Some(MIN);
    }
    let count = match app {
        Finance => 0,
        Build => 6,
        Orders | Night => 2,
        Contacts | Mail => labels(g, app).len(),
    };
    if let Some(i) = (0..count).find(|&i| row(i).has(p)) {
        return Some(SELECT + i);
    }
    if matches!(app, Orders | Night) && STORE.has(p) {
        return Some(41);
    }
    if app != Finance && CONFIRM.has(p) {
        return Some(BUY);
    }
    None
}

fn button(c: &mut Canvas, r: Rect, label: &str, lit: bool, fill: Ink) {
    let Rect(x, y, w, h) = r;
    let (bg, fg) = if lit { (GOLD, INK) } else { (fill, WHITE) };
    c.frame(x, y, w, h, NIGHT, bg);
    c.r(x + 1, y + 1, w - 2, 1, if lit { PAPER } else { SILVER });
    c.r(x + 1, y + 1, 1, h - 2, if lit { PAPER } else { SILVER });
    c.center(x + w / 2, y + (h - 7) / 2, label, fg, 1);
}

pub fn wallpaper(c: &mut Canvas, t: f32) {
    // Blue-hour skyline with the same lit wards as the main entrance.
    c.r(0, 0, 640, 360, 0x102c41);
    for (i, col) in [0x14384c, 0x174157, 0x205068, 0x275873, 0x306782]
        .into_iter()
        .enumerate()
    {
        c.r(0, 76 + i as i32 * 34, 640, 34, col);
    }
    c.dot(502, 83, 44, 0x26546a);
    c.dot(502, 83, 33, 0xffe6a4);
    c.dot(490, 74, 31, 0x174157);
    for i in 0..50 {
        let (x, y) = (i * 173 % 640, 8 + i * 107 % 119);
        if (x - 502) * (x - 502) + (y - 83) * (y - 83) > 2200 {
            c.r(x, y, 2, 1, SILVER);
        }
    }
    for i in 0..23 {
        let (x, y) = (i * 30, 163 + i * 37 % 55);
        c.r(x, y, 29, 150, 0x18394c);
        for j in 0..5 {
            c.r(x + 4 + (j * 7 % 21), y + 9 + j * 10, 3, 5, 0x477084);
        }
    }
    for (x, y, w) in [(306, 168, 285), (378, 123, 136), (425, 99, 44)] {
        c.frame(x, y, w, 320 - y, NIGHT, SLATE);
        c.r(x + 1, y + 1, w - 2, 4, STEEL);
        c.r(x + 6, y - 3, w - 12, 3, INK);
        for j in 0..(w - 7) / 18 {
            for k in 0..(288 - y) / 22 {
                let u = x + 8 + j * 18;
                let v = y + 12 + k * 22;
                c.frame(
                    u,
                    v,
                    11,
                    15,
                    INK,
                    if (j * 7 + k * 3) % 11 < 4 {
                        0xdba769
                    } else {
                        0x215060
                    },
                );
                c.r(u + 1, v + 4, 9, 2, INK);
            }
        }
    }
    c.frame(409, 127, 75, 47, INK, TEAL);
    c.cross(446, 150, 6, CORAL);
    c.frame(367, 221, 158, 29, INK, NIGHT);
    c.center(446, 229, "ST. KLEMM", MINT, 2);
    for i in 0..43 {
        let y = (i * 41 + (t * 32.) as i32) % 316;
        c.line(i * 193 % 640, y, i * 193 % 640 - 2, y + 7, 0x467483);
    }
}

fn pictogram(c: &mut Canvas, app: App, x: i32, y: i32) {
    c.oval(x, y + 21, 24, 4, NIGHT);
    match app {
        Finance => {
            c.frame(x - 18, y - 18, 34, 39, NIGHT, TEAL);
            c.frame(x - 14, y - 20, 31, 37, INK, PAPER);
            for j in 0..4 {
                c.r(x - 8, y - 13 + j * 6, 18, 2, STEEL);
            }
            c.dot(x + 12, y + 10, 12, WOOD);
            c.dot(x + 12, y + 9, 10, GOLD);
            c.center(x + 12, y + 5, "$", WOOD, 1);
        }
        Contacts => {
            c.frame(x - 17, y - 18, 35, 39, NIGHT, TEAL);
            c.frame(x - 13, y - 14, 27, 31, SLATE, LIGHT);
            c.dot(x, y - 5, 6, TEAL);
            c.oval(x, y + 9, 10, 6, TEAL);
            for j in -2..=2 {
                c.r(x - 21, y + j * 7, 8, 2, GOLD);
            }
            c.r(x + 17, y - 13, 5, 7, CORAL);
            c.r(x + 17, y - 4, 5, 7, GOLD);
        }
        Mail => {
            c.frame(x - 23, y - 13, 46, 31, NIGHT, RULE);
            for j in -1..=0 {
                c.line(x - 21, y - 12 + j, x, y + 4 + j, WOOD);
                c.line(x + 21, y - 12 + j, x, y + 4 + j, WOOD);
            }
            c.dot(x + 18, y - 12, 9, RUST);
            c.cross(x + 18, y - 12, 2, WHITE);
        }
        Night => {
            c.frame(x - 20, y - 12, 40, 31, NIGHT, INK);
            c.frame(x - 22, y - 18, 44, 12, NIGHT, 0x964856);
            c.r(x - 3, y - 17, 6, 36, 0x56293c);
            c.dot(x, y + 5, 10, CORAL);
            c.dot(x + 4, y + 1, 8, INK);
            c.r(x + 10, y - 2, 2, 4, GOLD);
        }
        Orders => {
            c.frame(x - 20, y - 12, 40, 31, NIGHT, 0xb47245);
            c.frame(x - 22, y - 18, 44, 12, WOOD, 0xeca85b);
            c.r(x - 4, y - 17, 8, 34, RULE);
            c.frame(x - 12, y - 4, 24, 17, SLATE, WHITE);
            c.cross(x, y + 4, 3, RUST);
        }
        Build => {
            c.frame(x - 23, y - 17, 46, 34, LIGHT, 0x306289);
            for i in 0..4 {
                c.r(x - 18 + i * 11, y - 13, 1, 25, STEEL);
            }
            c.frame(x - 16, y - 10, 23, 18, LIGHT, 0x306289);
            c.cross(x - 5, y - 1, 3, MINT);
            c.r(x + 15, y - 20, 7, 40, NIGHT);
            c.r(x + 14, y - 20, 6, 40, GOLD);
            for i in 0..7 {
                c.r(x + 14, y - 18 + i * 6, 3, 1, WOOD);
            }
        }
    }
}

fn balance(s: &Career) -> (i32, i32, i32) {
    let mut forecast = s.clone();
    forecast.finish_day();
    let rate = s.story.as_ref().map_or(0, |story| story.debt.min(100));
    (
        rate,
        forecast.fines,
        s.cash - s.bills() - forecast.fines - rate,
    )
}
fn finance(c: &mut Canvas, g: &Game) {
    let s = &g.c;
    let (rate, fine, end) = balance(s);
    let extra = s.market + s.story.as_ref().map_or(0, |v| v.earnings());
    c.print(73, 80, "Schichtkonto", INK, 2);
    c.right(
        558,
        84,
        &format!("Nacht {}    /    {} Fälle abgerechnet", s.day, s.cases),
        TEAL,
    );
    for (j, (name, value)) in [
        ("Fälle und Prämien", s.receipts - extra),
        ("Nebenverdienst", extra),
        ("Untersuchung und Bote", -s.supplies() + s.stock.spent),
        ("Lagerbestellungen", -s.stock.spent),
        ("Reparatur und Kulanz", -s.repairs - s.refunds),
        ("Bau und Projekte", -s.investment),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 113 + 19 * j as i32;
        c.text(75, y, name, INK);
        c.right(
            301,
            y,
            &format!("{value:+} $"),
            if value < 0 { RUST } else { TEAL },
        );
    }
    c.r(323, 107, 1, 152, RULE);
    for (j, (name, value)) in [
        ("Restschuld", s.story.as_ref().map_or(0, |v| v.debt)),
        ("Miete", -s.rent()),
        ("Gehälter", -s.wages()),
        ("Rate", -rate),
        ("Strafe laut Prognose", -fine),
    ]
    .into_iter()
    .enumerate()
    {
        let y = 113 + 19 * j as i32;
        c.text(340, y, name, INK);
        c.right(558, y, &format!("{value} $"), SLATE);
    }
    for (x, label, value) in [(73, "Kasse jetzt", s.cash), (340, "Nach Fixkosten", end)] {
        c.dash(x, 227, 220, STEEL);
        c.text(x, 242, label, INK);
        c.right(
            x + 217,
            242,
            &format!("{value} $"),
            if value < 0 { RUST } else { TEAL },
        );
    }
    c.center(
        320,
        270,
        "Prognose ohne weitere Einnahmen aus Behandlungen",
        SLATE,
        1,
    );
}
fn construction(c: &mut Canvas, g: &Game, p: Vec2) {
    let s = &g.c;
    for i in 0..6 {
        let (label, _, _) = s.offer(i);
        button(
            c,
            row(i),
            &if i == 5 {
                format!("{}   {}/1", label, u8::from(s.rack))
            } else {
                format!("{}   {}/3", label, s.levels[i])
            },
            row(i).has(p),
            if i == g.pc.selected { TEAL } else { SLATE },
        );
    }
    let (name, price, effect) = s.offer(g.pc.selected);
    let mut after = s.clone();
    if price > 0 {
        if let Some(level) = after.levels.get_mut(g.pc.selected) {
            *level += 1;
        }
        after.invest(price);
    }
    c.print(250, 91, name, TEAL, 2);
    for (j, line) in crate::rooms::wrap(effect, 49).iter().enumerate() {
        c.text(250, 123 + j as i32 * 14, line, INK);
    }
    c.dash(250, 159, 309, STEEL);
    c.text(
        250,
        173,
        &format!("Kasse danach    {} $", s.cash - price),
        INK,
    );
    c.text(
        250,
        194,
        &format!("Nach Fixkosten    {} $", balance(&after).2),
        WOOD,
    );
    let available = price > 0 && price <= s.cash;
    let label = if price == 0 {
        "Ausgebaut".into()
    } else if !available {
        format!("Es fehlen {} $", price - s.cash)
    } else {
        format!("Bauen   -{price} $")
    };
    button(
        c,
        CONFIRM,
        &label,
        available && CONFIRM.has(p),
        if available { TEAL } else { STEEL },
    );
}
pub fn draw(c: &mut Canvas, g: &Game, p: Vec2, t: f32) {
    wallpaper(c, t);
    if let Some(app) = g.pc.active() {
        c.r(50, 38, 552, 256, NIGHT);
        c.frame(44, 31, 552, 256, NIGHT, SILVER);
        c.frame(48, 35, 544, 248, WHITE, LIGHT);
        c.r(50, 36, 540, 23, if app == Night { 0x703643 } else { TEAL });
        c.cross(65, 47, 3, WHITE);
        c.text(82, 44, &format!("KlemmOS   /   {}", app.title()), WHITE);
        c.right(518, 44, &format!("{} $", g.c.cash), MINT);
        button(c, HIDE, "-", HIDE.has(p), SLATE);
        button(c, CROSS, "X", CROSS.has(p), RUST);
        match app {
            Finance => finance(c, g),
            Build => construction(c, g, p),
            Orders | Night => orders(c, g, p, app == Night),
            Contacts | Mail => correspondence(c, g, p, app),
        }
    } else {
        c.frame(231, 28, 187, 25, NIGHT, INK);
        c.text(243, 37, "KlemmOS   /   Nachtdienst", MINT);
        c.frame(260, 281, 341, 26, NIGHT, INK);
        let status = if g.c.stock.expired(g.c.day) > 0 {
            "Ware abgelaufen. E-Mail prüfen.".into()
        } else if let Some(lot) = g.c.packed() {
            format!("OP-Tablett   /   {} bereit", lot.kind.label())
        } else {
            format!(
                "Lager   {}/{}   /   OP-Tablett ist leer",
                g.c.stock.count(),
                g.c.capacity()
            )
        };
        c.text(
            277,
            290,
            &status,
            if g.c.stock.expired(g.c.day) > 0 {
                CORAL
            } else {
                MINT
            },
        );
        for (i, &app) in APPS.iter().enumerate() {
            let rect = icon_pos(i);
            let Rect(x, y, w, h) = rect;
            let on = rect.has(p);
            if on {
                c.frame(x, y, w, h, MINT, TEAL);
            }
            pictogram(c, app, x + w / 2, y + 26);
            c.frame(x + 2, y + 51, w - 4, 17, NIGHT, if on { GOLD } else { INK });
            c.center(
                x + w / 2,
                y + 56,
                app.title(),
                if on { INK } else { WHITE },
                1,
            );
        }
    }
    c.r(0, 320, 640, 40, NIGHT);
    c.frame(0, 322, 640, 35, SILVER, SLATE);
    button(c, RETURN, "< Büro", RETURN.has(p), TEAL);
    if let Some(app) = g.pc.app {
        button(
            c,
            TAB,
            app.title(),
            TAB.has(p),
            if g.pc.minimized { SLATE } else { INK },
        );
    }
    c.right(
        618,
        336,
        &format!(
            "Kasse {} $    /    Nacht {:02}    /    {} Plätze",
            g.c.cash,
            g.c.day,
            3 - g.c.cases
        ),
        WHITE,
    );
}

fn orders(c: &mut Canvas, g: &Game, p: Vec2, shady: bool) {
    let s = &g.c;
    let kind = CATALOG[g.pc.selected];
    let (lot, price) = s.offer_pack(kind, shady);
    let legal_price = s.offer_pack(kind, false).1;
    let saved = legal_price - price;
    for (i, k) in CATALOG.iter().enumerate() {
        button(
            c,
            row(i),
            k.label(),
            row(i).has(p),
            if i == g.pc.selected { TEAL } else { SLATE },
        );
    }
    c.text(
        68,
        164,
        &format!("Lager   {}/{} belegt", s.stock.count(), s.capacity()),
        INK,
    );
    c.text(
        68,
        182,
        &format!("Davon abgelaufen   {}", s.stock.expired(s.day)),
        WOOD,
    );
    c.text(68, 205, "Lieferung sofort", TEAL);
    c.text(68, 218, "ins freie Fach", TEAL);
    button(c, STORE, "Zum Lager >", STORE.has(p), SLATE);
    c.print(249, 83, kind.label(), TEAL, 2);
    c.right(
        562,
        88,
        if shady { "Schwarzmarkt" } else { "Legal" },
        if shady { RUST } else { TEAL },
    );
    for (i, line) in crate::rooms::wrap(kind.effect(), 48).iter().enumerate() {
        c.text(249, 109 + 13 * i as i32, line, INK);
    }
    c.dash(249, 138, 314, STEEL);
    let patient =
        (s.cases..6).find(|&slot| (g.available(slot) || slot == s.cases) && g.suits(slot, kind));
    let note = patient.map_or_else(
        || "Kein passender Patient in Sicht.".to_owned(),
        |slot| format!("Für Patient:   {} (passt!)", g.name(slot)),
    );
    c.text(249, 148, &note, if patient.is_some() { TEAL } else { SLATE });
    c.text(
        249,
        165,
        &if shady {
            format!("Sparst {saved} $ (Legal: {legal_price} $) / Nur heute")
        } else {
            format!("Hält bis Nacht {} / Geprüft", lot.until)
        },
        INK,
    );
    c.text(
        249,
        182,
        &format!("Kasse danach:   {} $", s.cash - price),
        INK,
    );
    if shady {
        let risk = s.risk(NIGHT_RISK);
        let after = (s.heat + risk).min(if s.story.is_some() { 100 } else { 200 });
        c.text(
            249,
            199,
            &format!("Verdacht +{risk}  ->  {after} von {}", s.risk_limit()),
            RUST,
        );
        let warn = if after >= s.risk_limit() {
            if s.story.is_some() {
                "Zu riskant. Lieferant lehnt ab."
            } else {
                "Achtung: Ab Limit droht Razzia / Strafe!"
            }
        } else if s.story.is_some() {
            "Ab 100 Verdacht schließt die Klinik!"
        } else {
            "Ab Limit droht Prüfung und Strafe."
        };
        c.text(249, 216, warn, RUST);
    } else {
        c.text(249, 199, "Kein Verdacht (+0)", TEAL);
        c.text(249, 216, "Sicher & länger haltbar im Lager.", SLATE);
    }
    let block = s.order_block(price, shady);
    let label = block
        .map(str::to_owned)
        .unwrap_or_else(|| format!("Bestellen   -{price} $"));
    button(
        c,
        CONFIRM,
        &label,
        block.is_none() && CONFIRM.has(p),
        if block.is_some() {
            STEEL
        } else if shady {
            RUST
        } else {
            TEAL
        },
    );
}
enum Link {
    Open(App),
    Stock,
    Mia,
    Contracts,
    Audit,
    Files,
    None,
}
struct Message {
    title: &'static str,
    body: String,
    button: &'static str,
    action: Link,
}
fn labels(g: &Game, app: App) -> &'static [&'static str] {
    match app {
        Contacts if g.c.story.is_some() => &[
            "Mia",
            "Klinikbedarf",
            "Nachtfalter",
            "Krankenkasse",
            "Revision",
        ],
        Contacts => &["Mia", "Klinikbedarf", "Nachtfalter"],
        Mail => &["Aufnahme", "Lagerbuch", "Buchhaltung"],
        _ => &[],
    }
}
fn message(g: &Game, app: App, i: usize) -> Message {
    let s = &g.c;
    let (title,body,button,action)=match (app,i){
        (Contacts,0)=>{
            let wage=if s.levels[4]>=3 {0}else{42};
            let text=if !s.can_hire(){
                format!("Noch {} Punkte bis zur ersten Beförderung. Danach helfe ich beim Kühlen und sichere den ersten Glasverlust je Fall ab.",2-s.medical.max(s.admin))
            }else{
                format!("Ich halte das zweite Pack kalt und sichere den ersten Glasverlust je Fall ab. Lohn {wage} $ je Nacht. {}",if s.mia_worked && wage>0{"Heute schon fällig."}else{""})
            };
            ("Mia   /   Assistenz",text,if s.assistant{"Dienst beenden"}else if s.can_hire(){"Mia einstellen"}else{"Ab zwei Punkten"},Link::Mia)
        }
        (Contacts,1)=>("Klinikbedarf","Klinikware hält bis morgen, im Kühlregal einen Tag länger. Wir liefern direkt ins Fach. Die Kellermaus hat keinen Schlüssel.".into(),"Bestellungen öffnen",Link::Open(Orders)),
        (Contacts,2)=>("Nachtfalter",format!("Frisch bis zum Morgengrauen. Meine Preise sind klein, meine Akte ist dick. Pro Kauf +{} Verdacht. Aktuell {} von {}.",s.risk(NIGHT_RISK),s.heat,s.risk_limit()),"Nachtangebot prüfen",Link::Open(Night)),
        (Contacts,3)=>{
            let st=s.story.as_ref().unwrap();
            ("Krankenkasse",format!("Kassenruf {}. Mafia-Ruf {}. Unter 20 droht Schließung. Heute auf dem Zettel ist {}. Zusagen sind freiwillig.",st.standing[0],st.standing[1],g.name(s.target(0))),"Aufträge prüfen",Link::Contracts)
        }
        (Contacts,4)=>{
            let blocked=if s.levels[4]==0 {Some("Sekretariat I nötig")}else if s.story.as_ref().unwrap().cover{Some("Schon erledigt")}else if s.heat==0{Some("Akte ist sauber")}else if s.cash<35{Some("Kasse reicht nicht")}else{None};
            ("Revision",format!("Einmal je Nacht können wir Ihre Akten prüfen. Für 35 $ sinkt der Verdacht von {} auf {}. Mit Sekretariat I verfügbar.",s.heat,(s.heat-15).max(0)),blocked.unwrap_or("Revision   -35 $"),if blocked.is_some(){Link::None}else{Link::Audit})
        }
        (Mail,0)=>{
            let follow=(s.cases..6).find(|&slot|g.available(slot)&&g.returning(slot).is_some());
            let text=if let Some(slot)=follow{
                format!("{} meldet sich wieder. {} Die Nachsorge bringt 132 $ Grundhonorar und belegt einen Platz.",g.name(slot),g.returning(slot).unwrap().case().1)
            }else if let Some(name)=g.tomorrow(){
                format!("{} kommt morgen wieder. Die Station hat einen Nachsorgetermin vorgemerkt. Sie entscheiden morgen über die Aufnahme.",name)
            }else {
                let slot=(s.cases..6).find(|&slot|g.available(slot)&&s.packed().is_some_and(|lot|g.suits(slot,lot.kind))).unwrap_or(s.cases);
                let (tool,fee)=g.workup(slot);
                format!("{} wartet. Gerät für die Aufnahme ist {}. Kosten {} $. Grundhonorar {} $. Nachtziel für den Zuschuss von 80 $ ist heute {}.",g.name(slot),tool,fee,g.base_fee(slot)+if g.file(slot)==2{52}else{0},s.objective().0)
            };
            ("Von der Aufnahme",text,"Zur Fallwahl",Link::Files)
        }
        (Mail,1)=>{
            let expired=s.stock.expired(s.day);
            let text=if expired>0 {
                format!("Abgelaufene Packungen im Regal oder auf dem Tablett bleiben gesperrt. Bitte {} rot markierte Packung(en) auswählen und entsorgen.",expired)
            }else if let Some(lot)=s.packed(){
                format!("{} liegt bereit und hält bis Nacht {}. {}",lot.kind.label(),lot.until,lot.kind.effect())
            }else{
                format!("{} von {} Fächern belegt. Für den OP eine Packung auswählen und auf das grüne Tablett legen. Ohne Vorrat bleibt die Standardbehandlung möglich.",s.stock.count(),s.capacity())
            };
            ("Aus dem Keller",text,if s.stock.count()==0{"Nachschub bestellen"}else{"Lager öffnen"},if s.stock.count()==0{Link::Open(Orders)}else{Link::Stock})
        }
        (Mail,2)=>{
            let (rate,fine,end)=balance(s);
            ("Buchhaltung",format!("Wir erwarten {} $ für Miete und Personal, {} $ Tilgung und {} $ Strafe. Ohne neue Fälle bleiben {} $. Der Kaffeeautomat zählt weiter als Personal.",s.bills(),rate,fine,end),"Finanzen öffnen",Link::Open(Finance))
        }
        _=>unreachable!()
    };
    Message {
        title,
        body,
        button,
        action,
    }
}
fn correspondence(c: &mut Canvas, g: &Game, p: Vec2, app: App) {
    for (i, name) in labels(g, app).iter().enumerate() {
        button(
            c,
            row(i),
            name,
            row(i).has(p),
            if i == g.pc.selected { TEAL } else { SLATE },
        );
    }
    let note = message(g, app, g.pc.selected);
    c.frame(237, 75, 336, 155, RULE, PAPER);
    c.print(249, 89, note.title, TEAL, 2);
    c.dash(249, 113, 308, WOOD);
    for (i, line) in crate::rooms::wrap(&note.body, 49).iter().enumerate() {
        c.text(249, 127 + 15 * i as i32, line, INK);
    }
    if app == Mail {
        c.text(68, 204, "Eingang   /   heute", TEAL);
        c.text(68, 219, "Wird live ergänzt", SLATE);
    }
    let disabled = matches!(note.action, Link::None);
    button(
        c,
        CONFIRM,
        note.button,
        !disabled && CONFIRM.has(p),
        if disabled { STEEL } else { TEAL },
    );
}
