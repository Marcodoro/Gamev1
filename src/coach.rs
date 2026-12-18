//! Guidance is computed from the same contacts and tolerances that award progress.
use crate::{
    pixel::*,
    table::{TRAY, Table, Task},
};
use bevy::math::{Vec2, vec2};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Gesture {
    Take,
    Drag,
    Wait,
    Pinch,
    Release,
    Open,
    Clockwise,
    Counter,
    Push,
}
use Gesture::*;

pub struct Hint {
    pub gesture: Gesture,
    pub action: &'static str,
    pub lines: [&'static str; 2],
    pub aim: Vec2,
}
fn hint(
    gesture: Gesture,
    action: &'static str,
    a: &'static str,
    b: &'static str,
    aim: Vec2,
) -> Hint {
    Hint {
        gesture,
        action,
        lines: [a, b],
        aim,
    }
}

pub fn current(b: &Table) -> Hint {
    let mut i = b.goal();
    if let Some(first) = b.priority
        && b.count() == 0
        && b.near().is_none()
        && !(b.task == Task::Press && b.above_pin(i))
    {
        i = first;
    }
    let site = b.targets[i];
    if b.feeding.is_some() {
        return hint(
            Wait,
            "Einzug läuft",
            "Der Sog zieht das Glas",
            "in die Ablage.",
            TRAY,
        );
    }
    if !b.held() {
        let (tool, help) = match b.task {
            Task::Seal => ("Klammer greifen", "Zwei Ränder zusammenziehen."),
            Task::Inject if b.shadow && i == 0 => {
                ("Spritze greifen", "Zum violetten Nulllicht-Ring.")
            }
            Task::Inject if i == 1 => ("Spritze greifen", "Spitze zum markierten Kreuz."),
            Task::Inject => ("Spritze greifen", "Spitze zum goldenen Ring."),
            Task::Cool if b.needs_ice => ("Kühlpack greifen", "Erst im Eisfach aufladen."),
            Task::Cool if i == 1 => ("Kühlpack greifen", "Blaue Flocke zur 2 ziehen."),
            Task::Cool => ("Kühlpack greifen", "Blaue Flocke zur 1 ziehen."),
            Task::Xray => (
                "Griff nehmen",
                if b.reverse_scan() {
                    "Schlitten nach links ziehen."
                } else {
                    "Schlitten nach rechts ziehen."
                },
            ),
            Task::Probe if b.film => ("Sonde greifen", "Echo-Film misst beide an der 1."),
            Task::Probe if i == 1 => ("Sonde greifen", "Zur 2 ziehen und halten."),
            Task::Probe => ("Sonde greifen", "Der runde Kopf misst an 1 und 2."),
            Task::Extract if b.heavy.is_some() => {
                ("Pinzette greifen", "Gold ist schwer. Langsam ziehen.")
            }
            Task::Extract => ("Pinzette greifen", "Die feine Spitze fasst Glas."),
            Task::Patch => ("Pflaster greifen", "Weißes Polster auf die Wunde."),
            Task::Align => ("Schiene greifen", "Beide Enden passend drehen."),
            Task::Press => ("Presse greifen", "Der rote Kopf drückt die Stifte."),
        };
        return hint(Take, tool, help, "Links auf dem Werkzeug halten.", b.pos());
    }
    match b.task {
        Task::Seal => {
            let (a, z) = b.seam(b.stitches);
            match (b.hooked, b.seam_ready()) {
                (false, false) => hint(
                    Drag,
                    "Zum oberen Ring",
                    "Links halten und die Spitze",
                    "auf den goldenen Ring ziehen.",
                    a,
                ),
                (false, true) => hint(
                    Pinch,
                    "Zupacken",
                    "Rechts oder Leertaste halten.",
                    "Beide Tasten gedrückt lassen.",
                    a,
                ),
                (true, false) => hint(
                    Drag,
                    "Naht spannen",
                    "Mit beiden Tasten nach unten",
                    "in das grüne Schloss ziehen.",
                    z,
                ),
                (true, true) => hint(
                    Open,
                    "Einrasten",
                    "Rechts lösen. Links halten.",
                    "Weiter zum nächsten Ring.",
                    z,
                ),
            }
        }
        Task::Inject if b.wait_release => hint(
            Open,
            "Taste lösen",
            "Spritze voll. Rechts oder",
            "Leertaste lösen. Links halten.",
            site,
        ),
        Task::Inject if b.ready() => hint(
            Pinch,
            if i == 0 {
                if b.shadow {
                    "Nulllicht laden"
                } else {
                    "Serum aufziehen"
                }
            } else {
                "Injizieren"
            },
            "Links halten und dazu rechts",
            "oder Leertaste gedrückt halten.",
            site,
        ),
        Task::Inject => hint(
            Drag,
            if i == 0 && b.shadow {
                "Zu Nulllicht"
            } else if i == 0 {
                "Zum Serum"
            } else {
                "Zum Kreuz"
            },
            if i == 0 {
                if b.shadow {
                    "Zum violetten Ring"
                } else {
                    "Spitze in den goldenen Ring"
                }
            } else {
                "Spitze auf das markierte Kreuz"
            },
            "ziehen und ruhig halten.",
            site,
        ),
        Task::Cool if b.ready() => hint(
            Wait,
            if b.needs_ice { "Aufladen" } else { "Kühlen" },
            "Die Flocke ruhig halten,",
            "bis der Ring voll ist.",
            b.aim(),
        ),
        Task::Cool if b.needs_ice => hint(
            Drag,
            "Zum Eisfach",
            "Kühlpack ist warm. Oben rechts",
            "im Eisfach wieder aufladen.",
            b.aim(),
        ),
        Task::Cool => hint(
            Drag,
            if i == 0 {
                "Zur 1 ziehen"
            } else {
                "Zur 2 ziehen"
            },
            "Die Flocke auf den glühenden",
            "Kreis legen und halten.",
            site,
        ),
        Task::Xray => hint(
            Drag,
            if b.reverse_scan() {
                "Nach links"
            } else {
                "Nach rechts"
            },
            if b.reverse_scan() {
                "Den Griff bis ganz nach links"
            } else {
                "Den Griff bis ganz nach rechts"
            },
            "ziehen. Links weiter halten.",
            b.scan_end(),
        ),
        Task::Probe if b.film => hint(
            if b.probe_in_range() { Wait } else { Drag },
            "Echo-Film",
            "Sonde an Punkt 1 ruhig halten.",
            "Die zweite Spur misst mit.",
            site,
        ),
        Task::Probe if b.quick_probe && i == 0 && b.probe_in_range() => hint(
            Wait,
            "Ruhig halten",
            "Beide Punkte geben Stoßschutz.",
            "Nur Kurzbefund? Rechts halten.",
            site,
        ),
        Task::Probe if b.probe_in_range() => hint(
            Wait,
            "Ruhig halten",
            "Links halten, bis der Ring voll",
            "ist. Haken heißt gemessen.",
            site,
        ),
        Task::Probe => hint(
            Drag,
            if i == 0 {
                "Zur 1 ziehen"
            } else {
                "Zur 2 ziehen"
            },
            "Das Kreuz in den Kreis führen.",
            "Nur der goldene Kreis ist aktiv.",
            site,
        ),
        Task::Extract if b.in_bin() && b.auto_grip => hint(
            Release,
            "Links loslassen",
            if b.chute {
                "Der Sog übernimmt das Glas."
            } else {
                "Der Splitter liegt in der Schale."
            },
            "Jetzt zum Ablegen loslassen.",
            TRAY,
        ),
        Task::Extract if b.in_bin() => hint(
            Open,
            "Griff öffnen",
            "Rechts oder Leertaste lösen.",
            "Das Glas bleibt in der Schale.",
            TRAY,
        ),
        Task::Extract if b.attached.is_some() => hint(
            Drag,
            if b.attached == b.heavy {
                "Schweres Glas"
            } else {
                "Zur Ablage ziehen"
            },
            if b.auto_grip {
                "Links halten. Langsam nach oben"
            } else {
                "Griff geschlossen halten. Oben"
            },
            if b.chute {
                "rechts im Trichter loslassen."
            } else {
                "rechts in die Schale ziehen."
            },
            TRAY,
        ),
        Task::Extract if b.released.is_some() => hint(
            Pinch,
            "Erneut greifen",
            "Rechts drücken oder die Spitze",
            "kurz vom Splitter wegbewegen.",
            b.piece(i),
        ),
        Task::Extract if b.near().is_some() && b.hard => hint(
            Pinch,
            "Zugreifen",
            "Links weiter halten. Dazu rechts",
            "oder die Leertaste halten.",
            b.piece(i),
        ),
        Task::Extract if b.near().is_some() => hint(
            Wait,
            "Kurz stillhalten",
            "Links halten. Die Spitze greift",
            "bei vollem Ring von selbst.",
            b.piece(i),
        ),
        Task::Extract => hint(
            Drag,
            "Spitze auf Glas",
            "Den kleinen Ring über einen",
            "Splitter ziehen. Q / E drehen.",
            b.piece(i),
        ),
        Task::Patch if b.patch_ready() => hint(
            Release,
            "Links loslassen",
            "Das Polster liegt richtig.",
            "Beim Loslassen klebt es fest.",
            site,
        ),
        Task::Patch => hint(
            Drag,
            "Auf die Wunde",
            "Weißes Polster auf einen Kreis",
            "ziehen. Auf den Haken warten.",
            site,
        ),
        Task::Align if b.aligned() => hint(
            Wait,
            "Ruhig halten",
            "Beide Enden sitzen. Links halten,",
            "bis die Schiene einrastet.",
            b.center,
        ),
        Task::Align if !b.centered() => hint(
            Drag,
            "Mittig auflegen",
            "Mitte der Schiene auf das Kreuz",
            "ziehen. Beide Ringe sind die Ziele.",
            b.center,
        ),
        Task::Align => {
            let cw = b.angle_error() > 0.;
            hint(
                if cw { Clockwise } else { Counter },
                if cw { "E zum Drehen" } else { "Q zum Drehen" },
                "Links halten und kurz drehen.",
                "Alternativ am Mausrad drehen.",
                b.center,
            )
        }
        Task::Press if b.above_pin(i) => hint(
            Push,
            "Langsam drücken",
            "Presse gerade nach unten ziehen.",
            "Beim Haken sitzt der Stift.",
            site,
        ),
        Task::Press => {
            let p = b.piece(i);
            let low = b.pos().y >= p.y;
            hint(
                Drag,
                "Oben ansetzen",
                if low {
                    "Von unten geht es nicht. Erst"
                } else {
                    "Den roten Kopf direkt über"
                },
                if low {
                    "hoch, dann über den Stift ziehen."
                } else {
                    "einen gelben Stift ziehen."
                },
                p - vec2(0., 35.),
            )
        }
    }
}

impl Hint {
    pub fn button(&self) -> &'static str {
        match self.gesture {
            Take => "Links greifen",
            Drag => "Links halten",
            Wait => "Stillhalten",
            Pinch => "Rechts halten",
            Release => "Links lösen",
            Open => "Rechts lösen",
            Counter => "Q drehen",
            Clockwise => "E drehen",
            Push => "Abwärts ziehen",
        }
    }
    pub fn label(&self) -> &'static str {
        match self.gesture {
            Take => "Hier greifen",
            Drag => "Ziehen",
            Wait => "Halten",
            Pinch => "Schließen",
            Release => "Loslassen",
            Open => "Öffnen",
            Clockwise => "E drehen",
            Counter => "Q drehen",
            Push => "Drücken",
        }
    }
}

/// A tiny animated mouse with the currently required button, or a rotation key.
pub fn icon(c: &mut Canvas, x: i32, y: i32, gesture: Gesture, t: f32) {
    let hi = if (t * 4.).sin() > 0. { GOLD } else { WHITE };
    c.frame(x, y, 34, 32, INK, SLATE);
    if matches!(gesture, Clockwise | Counter) {
        c.frame(x + 6, y + 5, 22, 22, NIGHT, hi);
        c.center(
            x + 17,
            y + 9,
            if gesture == Clockwise { "E" } else { "Q" },
            INK,
            2,
        );
        return;
    }
    let lift = matches!(gesture, Open | Release);
    let z = if lift {
        ((1. + (t * 5.).sin()) * 1.5) as i32
    } else {
        0
    };
    c.oval(x + 16, y + 20, 8, 7, NIGHT);
    c.oval(x + 16, y + 20, 7, 6, SILVER);
    c.frame(x + 8, y + 7, 17, 15, NIGHT, LIGHT);
    c.r(x + 9, y + 19, 15, 4, SILVER);
    c.r(
        x + 10,
        y + 8,
        6,
        9,
        if matches!(gesture, Release) {
            STEEL
        } else {
            GOLD
        },
    );
    c.r(
        x + 17,
        y + 8,
        7,
        9,
        if gesture == Pinch { GOLD } else { LIGHT },
    );
    c.r(x + 16, y + 8, 1, 10, INK);
    c.r(x + 9, y + 17, 15, 1, INK);
    if lift {
        let a = x + if gesture == Open { 17 } else { 9 };
        c.frame(a, y + 6 - z, 8, 10, NIGHT, MINT);
        c.r(a + 2, y + 2 - z, 4, 2, MINT);
    } else if matches!(gesture, Drag | Push | Take) {
        let v = y + 12 + (t * 5.).sin().round() as i32 * 2;
        c.r(x + 28, v, 1, 8, hi);
        c.line(x + 25, v + 5, x + 28, v + 8, hi);
        c.line(x + 31, v + 5, x + 28, v + 8, hi);
    }
}

// Read only from the board half of the same frame. Keeping this view on the chart
// avoids moving the target under the cursor or hiding a nearby fragment.
pub fn lens(c: &mut Canvas, b: &Table, origin: Vec2, zoom: bool) {
    let point = match b.task {
        Task::Inject => b.tip(),
        Task::Press if b.held() => b.pos() + vec2(0., 7.),
        Task::Extract => b.tip() - Vec2::from_angle(b.rot()) * 6.,
        _ => b.pos(),
    } + origin;
    let x = point.x.round() as i32;
    let y = point.y.round() as i32;
    c.frame(538, 120, 94, 105, NIGHT, STEEL);
    c.frame(541, 124, 88, 97, SILVER, INK);
    let scale = if zoom { 4 } else { 2 };
    let side = 80 / scale;
    for j in 0..side {
        for i in 0..side {
            let at = ((y - side / 2 + j) as usize * W + (x - side / 2 + i) as usize) * 4;
            let col = u32::from_be_bytes([0, c.0[at], c.0[at + 1], c.0[at + 2]]);
            c.r(545 + i * scale, 128 + j * scale, scale, scale, col);
        }
    }
    for i in 0..8 {
        c.r(545 + i * 10, 128, 1, if i % 2 == 0 { 4 } else { 2 }, WHITE);
    }
    c.center(
        585,
        211,
        if zoom { "Lupe  4x" } else { "Lupe  2x" },
        MINT,
        1,
    );
}
