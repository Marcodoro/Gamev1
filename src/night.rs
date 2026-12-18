//! Campaign artwork. Buttons and hit areas stay in view::actions and view::layout.
use crate::{
    game::{Game, Page},
    pixel::*,
    story::{FACTION, REWARD, RISK},
    ward,
};

pub fn title(c: &mut Canvas, t: f32) {
    let dusk = [0x132334, 0x1b3042, 0x253d50, 0x364e60, 0x4c6066, 0x76635d];
    for (i, col) in dusk.into_iter().enumerate() {
        c.r(0, i as i32 * 42, 640, 42, col);
    }
    c.dot(492, 75, 43, 0xecc78d);
    c.dot(482, 67, 40, 0x20374b);
    for j in 0..28 {
        let x = j * 24;
        let y = 116 + (j * 73) % 103;
        c.frame(x, y, 30, 270 - y, NIGHT, INK);
        for k in 0..5 {
            c.r(
                x + 4,
                y + 5 + k * 17,
                6,
                9,
                if (j + k) % 4 == 0 { GOLD } else { STEEL },
            );
        }
    }
    c.r(0, 262, 640, 99, NIGHT);
    // The clinic entrance under a battered neon cross.
    c.frame(334, 142, 309, 128, NIGHT, SLATE);
    c.frame(366, 99, 167, 172, NIGHT, STEEL);
    c.frame(369, 102, 161, 168, INK, 0x405969);
    c.frame(355, 98, 186, 8, NIGHT, SILVER);
    for x in [400, 491] {
        c.frame(x, 61, 6, 37, NIGHT, STEEL);
    }
    c.frame(381, 49, 139, 38, NIGHT, 0x274553);
    c.frame(384, 52, 133, 32, TEAL, INK);
    c.print(395, 61, "ST. KLEMM", MINT, 2);
    c.cross(569, 119, 10, INK);
    c.cross(
        569,
        118,
        9,
        if (t * 3.) as i32 % 17 == 0 {
            RUST
        } else {
            CORAL
        },
    );
    c.cross(569, 117, 6, 0xffb08a);
    for y in [117, 159, 201] {
        for j in 0..5 {
            let x = 378 + j * 30;
            let col = match (j * 7 + y) % 5 {
                0 => GOLD,
                1 => 0x87bbab,
                _ => INK,
            };
            c.frame(x, y, 22, 26, NIGHT, col);
            c.r(x, y + 8, 22, 2, SLATE);
            c.r(x - 1, y + 25, 24, 3, STEEL);
        }
    }
    for j in 0..4 {
        c.frame(539 + j * 27, 166, 19, 46, NIGHT, INK);
        c.r(542 + j * 27, 170, 13, 35, if j == 2 { GOLD } else { STEEL });
    }
    c.frame(385, 209, 127, 62, NIGHT, TEAL);
    c.frame(397, 218, 101, 53, NIGHT, 0x376977);
    for x in [402, 450] {
        c.frame(x, 222, 42, 49, INK, 0x92cabb);
        c.r(x, 244, 42, 3, TEAL);
    }
    c.frame(367, 192, 161, 25, NIGHT, INK);
    c.center(448, 201, "NOTAUFNAHME", PAPER, 1);
    c.r(374, 215, 146, 3, MINT);
    for i in 0..3 {
        c.r(380 - i * 7, 269 + 4 * i, 135 + i * 14, 3, STEEL);
    }
    for i in 0..45 {
        let k = (i * 17) % 47;
        let x = 398 + (i * 61) % 74 + (t * 3. + i as f32).sin() as i32 * 3;
        c.r(
            x,
            286 + k,
            12 + i % 14,
            1,
            if i % 3 == 0 { TEAL } else { SLATE },
        );
        c.r(
            556 + i % 21,
            283 + k,
            7 + i % 9,
            1,
            if i % 3 == 0 { RUST } else { BROWN },
        );
    }
    for i in 0..98 {
        let x = (i * 139 + 640 - (t * 32.) as i32 % 640) % 640;
        let y = (i * 67 + (t * 145.) as i32) % 350;
        c.line(x, y, x - 2, y + 5, if i % 6 == 0 { SILVER } else { STEEL });
    }
    c.r(0, 0, 290, 360, NIGHT);
    for j in 0..12 {
        c.r(290 + 3 * j, 0, 2, 360, if j % 3 == 0 { INK } else { NIGHT });
    }
    c.r(27, 40, 4, 91, CORAL);
    c.text(48, 44, "KLINIK 03    /    22.00 UHR", GOLD);
    c.print(39, 68, "COMPLICATIONS", PAPER, 3);
    c.print(48, 108, "St. Klemm", MINT, 2);
    c.dash(46, 152, 214, STEEL);
    c.text(47, 166, "Drei Fälle. Deine Klinik. Eine Nacht.", SILVER);
    c.text(46, 327, "F1   Einarbeitung", SILVER);
    c.right(260, 327, "Nachtdienst", STEEL);
}

pub fn letter(c: &mut Canvas) {
    c.r(102, 26, 447, 307, NIGHT);
    c.frame(95, 20, 447, 307, BROWN, 0xbb7752);
    c.frame(102, 27, 433, 293, WOOD, PAPER);
    c.r(127, 30, 1, 287, 0xe7bd96);
    c.cross(151, 57, 4, RUST);
    c.print(177, 50, "Persönlich", WOOD, 2);
    c.right(512, 53, "St. Klemm   /   21.58 Uhr", SLATE);
    c.dash(142, 79, 366, RULE);
    for (i, line) in [
        "Du hast die Schlüssel. Jetzt hast du auch die Schulden.",
        "10.000 € stehen noch im Buch. Jede Nacht sind 100 € fällig.",
        "Fehlt nach Miete und Löhnen das Geld, ist hier Schluss.",
        "",
        "Öffne die Akte im Büro. Drei Fälle passen in die Nacht.",
        "Sieh dir Befundkosten und Honorar an. Du hast die Wahl.",
        "Depot und Werkstatt bringen dir neue Fachpatienten.",
        "",
        "Die Jobs am PC sind freiwillig. Zusagen haben Folgen.",
        "Unter 20 Ruf oder bei 100 Verdacht ist Schluss.",
        "",
        "Drei Patienten. Dann kassiere ich.     /     Der Gläubiger",
    ]
    .iter()
    .enumerate()
    {
        c.text(
            142,
            95 + i as i32 * 14,
            line,
            if i == 1 || i == 11 { RUST } else { INK },
        );
    }
    c.dash(142, 266, 366, RULE);
}

pub fn computer(c: &mut Canvas, g: &Game, t: f32) {
    let s = g.c.story.as_ref().unwrap();
    let market = g.page == Page::Market;
    c.r(39, 26, 573, 288, NIGHT);
    c.frame(33, 20, 573, 288, NIGHT, STEEL);
    c.frame(39, 26, 561, 276, INK, 0x0e2833);
    c.r(43, 30, 553, 28, if market { 0x653842 } else { TEAL });
    for i in 0..3 {
        c.dot(56 + i * 11, 44, 3, [CORAL, GOLD, MINT][i as usize]);
    }
    c.text(
        99,
        41,
        if market {
            "Nachtpost   /   Schwarzmarkt"
        } else {
            "St. Klemm   /   Kliniknetz"
        },
        WHITE,
    );
    c.right(
        580,
        41,
        &format!("Nacht {}    Kasse {} €", g.c.day, g.c.cash),
        PAPER,
    );
    if market {
        c.text(
            58,
            70,
            "Freiwillig   /   Erfüllt +15 Ruf    /    Zugesagt und verpasst -5",
            GOLD,
        );
        for i in 0..2 {
            let x = 56 + 270 * i as i32;
            let slot = g.c.target(i);
            let accepted = s.accepted & (1 << i) != 0;
            let done = s.done & (1 << i) != 0;
            let color = if i == 0 { MINT } else { CORAL };
            c.frame(x, 87, 257, 192, if accepted { GOLD } else { STEEL }, INK);
            c.r(x + 2, 89, 253, 23, SLATE);
            c.text(x + 11, 97, FACTION[i], color);
            c.right(x + 246, 97, &format!("Ruf {}", s.standing[i]), WHITE);
            c.frame(x + 10, 121, 55, 89, NIGHT, SILVER);
            ward::patient(c, x + 37, 173, g.identity(slot), t);
            c.text(
                x + 76,
                125,
                &format!("Nr. {}  /  {}", slot + 1, g.name(slot)),
                GOLD,
            );
            c.text(x + 76, 143, g.contract(i), PAPER);
            c.text(
                x + 76,
                160,
                if i == 0 {
                    "Bei der Abrechnung"
                } else {
                    "Im OP vor der Behandlung"
                },
                SILVER,
            );
            c.text(
                x + 76,
                178,
                &format!("+{} €   +{} Verdacht", REWARD[i], g.c.risk(RISK[i])),
                color,
            );
            c.text(
                x + 76,
                196,
                if done {
                    "Abgeschlossen"
                } else if slot < g.c.cases {
                    "Verpasst"
                } else if accepted {
                    "Angenommen"
                } else {
                    "Offen"
                },
                WHITE,
            );
            c.dash(x + 11, 218, 234, SLATE);
        }
    } else {
        c.print(57, 75, "Kontakte", MINT, 2);
        c.right(579, 79, "Polizei   /   100 minus Verdacht", SILVER);
        for i in 0..3 {
            let y = 111 + i as i32 * 31;
            let v = if i == 2 {
                (100 - g.c.heat).clamp(1, 100)
            } else {
                s.standing[i]
            };
            c.text(58, y, ["Krankenkasse", "Mafia-Bosse", "Polizei"][i], PAPER);
            c.bar(
                157,
                y + 1,
                148,
                v as f32 / 100.,
                if v <= 25 { CORAL } else { MINT },
                SLATE,
            );
            c.right(337, y, &v.to_string(), WHITE);
            if i < 2 {
                c.r(186, y - 2, 1, 11, GOLD);
            }
        }
        c.frame(359, 104, 219, 91, STEEL, INK);
        c.text(371, 115, "Restschuld", SILVER);
        c.print(371, 132, &format!("{} €", s.debt), GOLD, 2);
        c.text(371, 156, "Rate 100 € pro Nacht", PAPER);
        c.text(371, 174, &format!("Verdacht   {} / 100", g.c.heat), CORAL);
        c.text(
            58,
            207,
            "Aus bei Ruf unter 20 bei Kasse oder Mafia, bei 100 Verdacht oder unbezahlter Rate.",
            GOLD,
        );
        c.text(
            58,
            226,
            if g.c.levels[4] == 0 {
                "Sekretariat I schaltet die Revision frei. Sie senkt Verdacht um 15."
            } else if s.cover {
                "Revision für diese Nacht erledigt."
            } else {
                "Revision einmal pro Nacht   /   -15 Verdacht, -35 €."
            },
            SILVER,
        );
    }
}
pub fn ending(c: &mut Canvas, g: &Game) {
    let s = g.c.story.as_ref().unwrap();
    let won = s.debt == 0 && !g.c.lost();
    c.frame(107, 62, 426, 222, NIGHT, INK);
    c.center(
        320,
        86,
        if won { "Schuldenfrei" } else { "Game Over" },
        if won { MINT } else { CORAL },
        2,
    );
    c.center(
        320,
        126,
        g.c.ending().unwrap_or("Schicht beendet"),
        PAPER,
        1,
    );
    c.dash(139, 150, 362, SLATE);
    c.center(
        320,
        170,
        &format!(
            "Nacht {}   /   Schulden {} €   /   Kasse {} €",
            g.c.day, s.debt, g.c.cash
        ),
        GOLD,
        1,
    );
    c.center(
        320,
        196,
        &format!(
            "Kasse-Ruf {}   Mafia {}   Verdacht {}",
            s.standing[0], s.standing[1], g.c.heat
        ),
        SILVER,
        1,
    );
}
pub fn confirm(c: &mut Canvas, g: &Game) {
    c.frame(99, 77, 442, 207, NIGHT, INK);
    c.print(125, 99, "Mafia-Auftrag", CORAL, 2);
    c.text(
        125,
        136,
        &format!("Ziel    {}    /    Nulllicht X", g.patient().name),
        GOLD,
    );
    c.text(
        125,
        157,
        "Das violette Fantasiemittel beendet den Fall tödlich.",
        PAPER,
    );
    c.text(
        125,
        176,
        if g.c.heat + g.c.risk(RISK[1]) >= 100 {
            "Warnung! Bei Erfolg beendet die Polizei die Karriere."
        } else {
            "Die reguläre Behandlung entfällt. Es gibt keine Stationsprämie."
        },
        PAPER,
    );
    c.text(
        125,
        202,
        &format!(
            "+190 €    /    +15 Mafia-Ruf    /    +{} Verdacht",
            g.c.risk(RISK[1])
        ),
        CORAL,
    );
}
