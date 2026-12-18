use crate::table::*;
use crate::{
    career::Career,
    game::{Game, Page},
    pixel::*,
    view,
};
use bevy::math::{Vec2, vec2};

struct Operator {
    table: Table,
    hand: Hand,
    hits: usize,
    done: bool,
}

impl Operator {
    fn new(task: Task, n: usize, hard: bool) -> Self {
        let table = Table::new(task, n, hard);
        let mut hand = Hand {
            cursor: table.pos(),
            down: true,
            clicked: true,
            ..Default::default()
        };
        let mut s = Self {
            table,
            hand,
            hits: 0,
            done: false,
        };
        s.tick();
        hand.clicked = false;
        s.hand = hand;
        s
    }
    fn tick(&mut self) {
        match self.table.step(self.hand) {
            Event::Done => self.done = true,
            Event::Hit => self.hits += 1,
            _ => (),
        }
        assert!(self.table.pos().is_finite());
    }
    fn drag(&mut self, to: Vec2, speed: f32, wait: usize) {
        let from = self.hand.cursor;
        let steps = (from.distance(to) / (DT * speed)).ceil() as usize;
        for i in 1..=steps {
            self.hand.cursor = from.lerp(to, i as f32 / steps as f32);
            self.tick();
        }
        for _ in 0..wait {
            self.tick();
        }
    }
}

#[test]
fn steady_probe_and_loaded_press() {
    for hard in [false, true] {
        let mut s = Operator::new(Task::Probe, 1, hard);
        for p in s.table.targets {
            s.drag(p, 180., 150);
        }
        assert!(s.done && s.hits == 0);
        for variant in 0..4 {
            let mut s = Operator::new(Task::Press, variant, hard);
            for p in s.table.targets {
                s.drag(vec2(s.hand.cursor.x, 85.), 150., 20);
                s.drag(vec2(p.x, 85.), 150., 20);
                s.drag(p - Vec2::Y * 8., 68., 75);
            }
            assert!(
                s.done,
                "pins {:?} at {:?}, {:?}",
                s.table.completed,
                s.table.piece(0),
                s.table.piece(1)
            );
            assert_eq!(s.hits, 0);
        }
    }
}

#[test]
fn align_with_torque() {
    for variant in 0..4 {
        let mut s = Operator::new(Task::Align, variant, true);
        s.drag(CENTER, 160., 60);
        let angle = s.table.angle;
        s.hand.turn = angle.signum();
        for _ in 0..(angle.abs() / 1.65 / DT).round() as usize {
            s.tick();
        }
        s.hand.turn = 0.;
        s.drag(CENTER, 140., 130);
        assert!(s.done, "target {} actual {}", angle, s.table.rot());
    }
}

#[test]
fn lift_both_fragments_with_the_jaws() {
    for hard in [false, true] {
        let mut s = Operator::new(Task::Extract, 2, hard);
        let tip = Vec2::from_angle(-0.5) * 35.;
        for i in 0..2 {
            s.drag(s.table.targets[i] - tip, 140., 65);
            s.hand.pinch = true;
            s.drag(TRAY - tip, 100., 90);
            assert!(
                Table::in_tray(s.table.piece(i)),
                "piece {i} at {:?}, tool {:?}, tip {:?}, attached {:?}",
                s.table.piece(i),
                s.table.pos(),
                s.table.tip(),
                s.table.attached
            );
            s.hand.pinch = false;
            s.tick();
        }
        assert!(s.done);
    }
}

#[test]
fn rail_stops_drag_and_fast_hits_cost_health() {
    let mut s = Operator::new(Task::Probe, 0, false);
    s.drag(vec2(140., 218.), 180., 60);
    s.drag(vec2(140., 80.), 950., 24);
    assert!(s.hits > 0);
    assert!(s.table.impact.is_some());
    assert!(s.table.pos().y > 135.);
    s.hand.down = false;
    s.tick();
    assert!(!s.table.held());
}

fn choices(g: &mut Game, actions: &[usize]) {
    for &n in actions {
        g.choose(n);
    }
}

#[test]
fn office_and_audit_persist_without_double_settlement() {
    let path = std::env::temp_dir().join(format!("klemm-{}.sav", std::process::id()));
    let mut g = Game::new(Some(path.clone()));
    g.checkpoint = None;
    choices(&mut g, &[1, 2, 2, 1]);
    let after = g.c.cash;
    g.choose(1);
    assert_eq!(g.c.cash, after);
    let mut g = Game::new(Some(path.clone()));
    g.choose(3);
    assert_eq!(g.page, Page::Desk);
    assert!(g.c.deal);
    assert_eq!(g.c.cash, after);
    for n in [2, 3, 1] {
        g.choose(1);
        g.choose(if g.is_film(g.c.cases) { 3 } else { 1 });
        assert_eq!(g.page, Page::Work);
        g.page = Page::Bill;
        g.table = None;
        g.choose(n);
    }
    assert_eq!(g.page, Page::Report);
    assert!(g.c.fines > 0 && g.c.heat == 22);
    assert_eq!(
        g.c.cash,
        165 + g.c.receipts - g.c.expenses - g.c.bills() - g.c.fines
    );
    let mut restored = Game::new(Some(path.clone()));
    restored.choose(3);
    assert_eq!(restored.page, Page::Report);
    assert_eq!(restored.c, g.c);
    restored.choose(1);
    assert!(!restored.c.deal);
    assert!(restored.c.embargo);
    assert_eq!(Career::load(&path), Some(restored.c.clone()));
    let locked = restored.c.clone();
    restored.c.trade();
    assert_eq!(restored.c, locked);
    assert_eq!(restored.c.day, 2);
    assert_eq!(restored.c.cash, g.c.cash);
    std::fs::write(&path, "KLEMM-1 0 1 bad data").unwrap();
    assert!(Career::load(&path).is_none());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn diagnosis_pause_and_referral() {
    let mut g = Game::new(None);
    choices(&mut g, &[2, 1, 1, 2, 2]);
    assert!(g.wrong && g.hp == 62);
    assert_eq!(g.table.as_ref().unwrap().task, Task::Extract);
    g.escape();
    assert!(g.parked == Some(Page::Work) && !g.paused);
    g.escape();
    g.tick(0.1, Hand::default());
    assert_eq!(g.seconds, 0.);
    g.choose(2);
    assert!(g.failed && g.fee() == 0);
    g.choose(1);
    assert_eq!(g.c.cases, 1);
    assert_eq!(g.c.rep, 49);
    assert!(g.c.heat > 0);
}

// Drive a complete shift through the same fixed-step accumulator as the Bevy app.
fn move_hand(g: &mut Game, h: &mut Hand, to: Vec2, wait: usize) {
    let from = h.cursor;
    let n = (from.distance(to) / (DT * 117.)).ceil() as usize;
    for j in 1..=n + wait {
        h.cursor = from.lerp(to, (j as f32 / n.max(1) as f32).min(1.));
        g.tick(DT, *h);
        h.clicked = false;
    }
}

fn treat(g: &mut Game) {
    let b = g.table.as_ref().unwrap();
    let mut h = Hand {
        cursor: b.pos(),
        clicked: true,
        down: true,
        ..Default::default()
    };
    let (targets, task, angle) = (b.targets, b.task, b.angle);
    let double_pack = b.double_pack;
    let center = b.center;
    g.tick(DT, h);
    h.clicked = false;
    match task {
        Task::Seal => {
            for i in 0..3 {
                let (a, z) = g.table.as_ref().unwrap().seam(i);
                move_hand(g, &mut h, a, 40);
                h.pinch = true;
                g.tick(DT, h);
                assert!(g.table.as_ref().unwrap().hooked);
                move_hand(g, &mut h, z, 46);
                h.pinch = false;
                g.tick(DT, h);
            }
        }
        Task::Inject => {
            for p in targets {
                let center = p - vec2(41., 0.);
                move_hand(g, &mut h, center, 26);
                assert!(g.table.as_ref().unwrap().ready());
                h.pinch = true;
                move_hand(g, &mut h, center, 130);
                h.pinch = false;
                g.tick(DT, h);
            }
        }
        Task::Cool => {
            for p in [targets[0], Table::ICE, targets[1]]
                .into_iter()
                .filter(|p| !double_pack || *p != Table::ICE)
            {
                move_hand(g, &mut h, p, 167);
            }
        }
        Task::Xray => move_hand(g, &mut h, g.table.as_ref().unwrap().scan_end(), 150),
        Task::Probe => {
            for p in targets {
                move_hand(g, &mut h, p, 140);
            }
        }
        Task::Extract => {
            let tip = Vec2::from_angle(-0.5) * 35.;
            for p in targets {
                move_hand(g, &mut h, p - tip, 55);
                h.pinch = true;
                move_hand(g, &mut h, TRAY - tip, 80);
                h.pinch = false;
                g.tick(DT, h);
            }
        }
        Task::Patch => {
            for (i, p) in targets.into_iter().enumerate() {
                if i > 0 {
                    h = Hand {
                        cursor: g.table.as_ref().unwrap().pos(),
                        clicked: true,
                        down: true,
                        ..Default::default()
                    };
                    g.tick(DT, h);
                    h.clicked = false;
                }
                move_hand(g, &mut h, p, 42);
                assert!(g.table.as_ref().unwrap().patch_ready());
                h.down = false;
                g.tick(DT, h);
            }
        }
        Task::Align => {
            move_hand(g, &mut h, center, 60);
            h.turn = angle.signum();
            for _ in 0..(angle.abs() / 1.65 / DT).round() as usize {
                g.tick(DT, h);
            }
            h.turn = 0.;
            move_hand(g, &mut h, center, 130);
            assert_eq!(g.table.as_ref().unwrap().task, Task::Press);
            treat(g);
        }
        Task::Press => {
            for p in targets {
                let above = vec2(h.cursor.x, 85.);
                move_hand(g, &mut h, above, 20);
                move_hand(g, &mut h, vec2(p.x, 85.), 20);
                move_hand(g, &mut h, p - Vec2::Y * 8., 80);
            }
        }
    }
}

#[test]
fn play_shift_with_real_mouse_trajectories() {
    for mode in [1, 2] {
        let mut g = Game::new(None);
        choices(&mut g, &[mode, 1]);
        for i in 0..3 {
            assert_eq!(g.page, Page::Desk);
            assert_eq!(g.vip(), i == 2);
            choices(&mut g, &[1, 1]);
            treat(&mut g);
            assert_eq!(g.page, Page::Diagnosis);
            g.choose(if g.patient().shard { 1 } else { 2 });
            treat(&mut g);
            if g.patient().shard {
                treat(&mut g);
            }
            serve(&mut g);
            assert!(g.hp >= 70 && g.seconds < 55.);
            g.choose(1);
            if i == 1 {
                assert!(g.c.can_hire());
                choices(&mut g, &[2, 3, 4]);
                assert!(g.c.assistant);
            }
        }
        assert_eq!(g.page, Page::Report);
        assert_eq!(g.c.medical, 3);
        assert_eq!(g.c.successes, 3);
        assert!(!g.c.lost());
        assert_eq!(g.c.expenses, 3 * g.scan_cost());
        assert_eq!(g.c.wages(), 167);
    }
}

#[test]
fn render_and_check_click_targets() {
    use bevy::{
        asset::RenderAssetUsages,
        prelude::Image,
        render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    };
    let mut g = Game::new(None);
    let render = |name: &str, g: &Game| {
        let mut pixels = vec![0; W * H * 4];
        view::draw(&mut Canvas::new(&mut pixels), g, Vec2::ZERO, 0.65, false);
        assert!(pixels.chunks_exact(4).all(|p| p[3] == 255));
        let img = Image::new(
            Extent3d {
                width: W as u32,
                height: H as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::MAIN_WORLD,
        );
        let out = std::path::Path::new("target").join("screens");
        std::fs::create_dir_all(&out).unwrap();
        img.try_into_dynamic()
            .unwrap()
            .save(out.join(format!("{name}.png")))
            .unwrap();
    };
    render("start", &g);
    {
        let mut h = Game::new(None);
        choices(&mut h, &[6, 1, 1]);
        h.c.seed = 42;
        render("desk-door", &h);
        choices(&mut h, &[5, 20]);
        render("finances", &h);
        choices(&mut h, &[26, 21, 35]);
        render("rack-plan", &h);
        choices(&mut h, &[26, 22, 31]);
        render("supply-order", &h);
        choices(&mut h, &[40, 41]);
        render("store", &h);
        let film = grab_prop(&mut h, crate::room::Kind::Dressing);
        h.tick(
            DT,
            Hand {
                down: false,
                ..film
            },
        );
        h.choose(21);
        render("packed", &h);
        choices(&mut h, &[4, 5, 21, 35, 40, 29, 20]);
        h.notice_secs = 0.;
        render("improved", &h);
        choices(&mut h, &[23, 11, 1]);
        render("linked", &h);
    }
    {
        let mut clinic = Game::new(None);
        choices(&mut clinic, &[6, 1, 1]);
        clinic.c.seed = 42;
        clinic.c.levels[1..3].fill(1);
        clinic.choose(3);
        render("referrals", &clinic);
        choices(&mut clinic, &[16, 3]);
        treat(&mut clinic);
        clinic.choose(1);
        clinic.notice_secs = 0.;
        render("chute", &clinic);
        treat(&mut clinic);
        treat(&mut clinic);
        serve(&mut clinic);
        render("followup", &clinic);
    }
    {
        let mut night = Game::launch(None);
        render("title", &night);
        assert_eq!(view::hit(&night, vec2(88., 217.)), Some(1));
        night.choose(1);
        assert_eq!(view::hit(&night, vec2(460., 212.)), Some(6));
        night.choose(6);
        render("letter", &night);
        choices(&mut night, &[1, 1, 5]);
        render("pc", &night);
        night.choose(23);
        render("night-supplies", &night);
        choices(&mut night, &[26, 25]);
        render("mail", &night);
        choices(&mut night, &[26, 24]);
        render("contacts", &night);
        choices(&mut night, &[33, 40]);
        render("market", &night);
        choices(&mut night, &[1, 2, 3, 2]);
        night.notice_secs = 0.;
        render("career", &night);
        night.choose(3);
        render("admissions", &night);
        night.choose(2);
        night.choose(6);
        render("projects", &night);
        night.escape();
        choices(&mut night, &[1, 1]);
        treat(&mut night);
        render("signal", &night);
        night.choose(1);
        night.notice_secs = 0.;
        render("seam", &night);
        night.page = Page::Desk;
        night.table = None;
        night.c.cases = night.c.target(crate::story::MOB);
        night.choose(1);
        night.c.progress.installed = 7;
        night.c.progress.stars = 5;
        render("target", &night);
        assert_eq!(view::hit(&night, vec2(293., 306.)), Some(5));
        night.choose(5);
        render("confirm", &night);
        night.choose(1);
        render("nulllicht", &night);
        night.c.cases = night.c.target(crate::story::FUNDS);
        night.page = Page::Bill;
        night.table = None;
        night.shadow = false;
        render("contract", &night);
        assert_eq!(view::hit(&night, vec2(442., 278.)), Some(4));
        night.c.cash = 900;
        night.c.cases = 3;
        night.c.finish_day();
        night.page = Page::Report;
        render("night-report", &night);
        night.c.progress.history = [0, 80, -30, 195, -150, 65];
        night.page = Page::Projects;
        render("projects-full", &night);
        night.c.heat = 100;
        night.page = Page::Ending;
        render("ending", &night);
        night.choose(1);
        render("continue", &night);
    }
    {
        let mut data = vec![0; W * H * 4];
        view::loading(&mut Canvas::new(&mut data), 0.4, 2, 0);
        Image::new(
            Extent3d {
                width: W as u32,
                height: H as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::MAIN_WORLD,
        )
        .try_into_dynamic()
        .unwrap()
        .save("target/screens/loading.png")
        .unwrap();
    }
    g.choose(9);
    render("settings", &g);
    g.choose(9);
    g.choose(5);
    render("syringe", &g);
    let at = g.table.as_ref().unwrap().targets;
    let mut h = Hand {
        clicked: true,
        down: true,
        cursor: g.table.as_ref().unwrap().pos(),
        ..Default::default()
    };
    g.tick(DT, h);
    h.clicked = false;
    move_hand(&mut g, &mut h, at[0] - vec2(41., 0.), 30);
    h.pinch = true;
    move_hand(&mut g, &mut h, at[0] - vec2(41., 0.), 98);
    h.pinch = false;
    move_hand(&mut g, &mut h, at[1] - vec2(41., 0.), 26);
    render("syringe-ready", &g);
    h.pinch = true;
    move_hand(&mut g, &mut h, at[1] - vec2(41., 0.), 35);
    render("injecting", &g);
    g.choose(10);
    g.demo_time = 4.8;
    render("guide", &g);
    g.choose(10);
    g.tutorial();
    g.tutorial();
    g.choose(6);
    let mut h = Hand {
        clicked: true,
        down: true,
        cursor: g.table.as_ref().unwrap().pos(),
        ..Default::default()
    };
    g.tick(DT, h);
    h.clicked = false;
    move_hand(&mut g, &mut h, vec2(297., 175.), 32);
    render("xray", &g);
    g.tutorial();
    g.tutorial();
    g.choose(7);
    render("cool", &g);
    g.tutorial();
    assert_eq!(view::hit(&g, vec2(460., 261.)), Some(1));
    g.tutorial();
    render("tutorial", &g);
    g.tutorial();
    g.choose(1);
    render("duty", &g);
    g.choose(1);
    render("desk", &g);
    g.choose(4);
    render("ledger", &g);
    g.choose(5);
    render("build", &g);
    g.escape();
    g.choose(4);
    let mut stock = Game::new(None);
    choices(&mut stock, &[1, 2]);
    stock.page = Page::Station;
    stock.choose(8);
    render("stock", &stock);
    serve(&mut stock);
    stock.c.heat = 100;
    stock.c.deal = true;
    stock.c.cases = 2;
    stock.choose(1);
    render("inspection", &stock);
    let mut tour = Game::new(None);
    tour.tutorial();
    tour.choose(1);
    render("training-duty", &tour);
    let mut second = Game::new(None);
    choices(&mut second, &[2, 2]);
    second.c.cases = 1;
    second.choose(1);
    render("leg-intake", &second);
    second.choose(1);
    render("leg-probe", &second);
    g.choose(3);
    render("lobby", &g);
    g.choose(2);
    let at = g.scene().unwrap().pos(crate::room::Kind::Phone).unwrap();
    g.tick(
        DT,
        Hand {
            cursor: at,
            clicked: true,
            ..Default::default()
        },
    );
    render("phone", &g);
    g.choose(4);
    for (name, k) in [
        ("kit", crate::room::Kind::Kit),
        ("badge", crate::room::Kind::Badge),
    ] {
        let h = grab_prop(&mut g, k);
        g.tick(DT, Hand { down: false, ..h });
        render(name, &g);
        g.choose(4);
    }
    g.choose(2);
    render("office", &g);
    choices(&mut g, &[4, 1]);
    render("intake", &g);
    let mut order = Game::new(None);
    choices(&mut order, &[1, 1]);
    order.c.seed = (1..100)
        .find(|seed| matches!(crate::shift::queue(*seed, 1)[0], 6 | 7))
        .unwrap();
    order.choose(1);
    render("appointment", &order);
    g.choose(1);
    render("probe", &g);
    g.choose(7);
    render("overview", &g);
    g.choose(7);
    treat(&mut g);
    render("diagnosis", &g);
    g.choose(1);
    render("extract", &g);
    g.escape();
    g.escape();
    render("pause", &g);
    g.escape();
    g.choose(1);
    treat(&mut g);
    render("patch", &g);
    let b = g.table.as_ref().unwrap();
    let mut h = Hand {
        cursor: b.pos(),
        clicked: true,
        down: true,
        ..Default::default()
    };
    let goal = b.targets[0];
    g.tick(DT, h);
    h.clicked = false;
    move_hand(&mut g, &mut h, goal, 60);
    render("patch-ready", &g);
    h.down = false;
    g.tick(DT, h);
    render("patch-success", &g);
    let b = g.table.as_ref().unwrap();
    let goal = b.targets[1];
    h.cursor = b.pos();
    h.down = true;
    h.clicked = true;
    g.tick(DT, h);
    h.clicked = false;
    move_hand(&mut g, &mut h, goal, 60);
    h.down = false;
    g.tick(DT, h);
    render("care", &g);
    let time = g.counter.as_ref().unwrap().scene.time;
    g.choose(view::hit(&g, vec2(34., 306.)).unwrap());
    assert!(g.help);
    g.tick(4.9, Hand::default());
    render("care-help", &g);
    assert_eq!(g.counter.as_ref().unwrap().scene.time, time);
    g.choose(10);
    serve(&mut g);
    render("bill", &g);
    choices(&mut g, &[1, 1, 2, 2]);
    render("align", &g);
    g.table = Some(Table::new(Task::Press, 1, false));
    render("press", &g);
    g.page = Page::Report;
    g.table = None;
    g.c.cases = 3;
    g.c.finish_day();
    render("report", &g);
}
#[test]
fn guided_shift_corrects_diagnoses_and_returns_to_live_case() {
    let mut g = Game::new(None);
    choices(&mut g, &[2, 2, 1, 1]);
    let cash = g.c.clone();
    let checkpoint = g.checkpoint.clone();
    let pos = g.table.as_ref().unwrap().pos();
    let mut h = Hand {
        cursor: pos,
        down: true,
        clicked: true,
        ..Default::default()
    };
    g.tick(DT, h);
    h.clicked = false;
    move_hand(&mut g, &mut h, vec2(165., 184.), 122);
    let elapsed = g.seconds;
    assert_eq!(g.table.as_ref().unwrap().count(), 1);
    g.tutorial();
    assert!(g.training() && g.path.is_none());
    choices(&mut g, &[1, 1, 1, 1]);
    assert!(g.table.as_ref().unwrap().hard);
    treat(&mut g);
    g.choose(2);
    assert_eq!(g.page, Page::Diagnosis);
    assert_eq!(g.hp, 100);
    g.choose(1);
    treat(&mut g);
    treat(&mut g);
    serve(&mut g);
    choices(&mut g, &[1, 1, 2]);
    assert!(!g.c.care);
    treat(&mut g);
    assert_eq!(g.seconds, 0.);
    serve(&mut g);
    g.choose(1);
    assert_eq!(g.page, Page::Ledger);
    g.choose(4);
    assert_eq!(g.page, Page::Ledger);
    choices(&mut g, &[2, 4]);
    assert!(g.c.levels[1] > 0 && g.page == Page::Report && !g.c.lost());
    g.choose(1);
    assert_eq!(g.page, Page::Graduated);
    g.choose(1);
    assert!(!g.paused && !g.training() && g.page == Page::Work);
    assert_eq!(g.seconds, elapsed);
    assert_eq!(g.c, cash);
    assert_eq!(g.checkpoint, checkpoint);
    assert_eq!(g.table.as_ref().unwrap().count(), 1);
}

#[test]
fn patch_miss_recovery_and_training_skip() {
    let mut g = Game::new(None);
    choices(&mut g, &[4, 4]);
    let start = g.table.as_ref().unwrap().pos();
    let mut h = Hand {
        cursor: start,
        down: true,
        clicked: true,
        ..Default::default()
    };
    g.tick(DT, h);
    h.clicked = false;
    move_hand(&mut g, &mut h, vec2(106., 207.), 24);
    h.down = false;
    g.tick(DT, h);
    assert_eq!(g.table.as_ref().unwrap().count(), 0);
    assert!(g.notice.contains("Haken"));
    g.recover_tool();
    treat(&mut g);
    assert_eq!(g.page, Page::Graduated);
    g.choose(2);
    g.choose(3);
    assert_eq!(g.table.as_ref().unwrap().task, Task::Align);
    g.tutorial();
    assert_eq!(g.page, Page::Start);
    assert!(g.checkpoint.is_none());
}

#[test]
fn arcade_one_button_extraction() {
    let mut s = Operator::new(Task::Extract, 0, false);
    let tip = Vec2::from_angle(-0.5) * 35.;
    s.drag(s.table.targets[0] - tip, 120., 100);
    assert_eq!(s.table.attached, Some(0));
    assert!(s.table.auto_grip);
    s.drag(TRAY - tip, 150., 75);
    assert!(s.table.in_bin());
    s.hand.down = false;
    s.tick();
    assert_eq!(s.table.count(), 1);
}
#[test]
fn preview_matches_posting_and_accrued_wages() {
    let mut g = Game::new(None);
    choices(&mut g, &[1, 1]);
    g.c.medical = 2;
    choices(&mut g, &[2, 3, 4]);
    g.page = Page::Bill;
    let promised = g.invoice(1);
    g.choose(1);
    assert_eq!(g.c, promised);
    choices(&mut g, &[2, 3, 4]);
    assert!(!g.c.assistant && g.c.mia_worked);
    assert_eq!(g.c.wages(), 167);
    g.c.cases = 2;
    g.c.heat = 59;
    g.page = Page::Bill;
    let mut estimate = g.invoice(3);
    assert!(estimate.heat >= estimate.risk_limit());
    estimate.finish_day();
    g.choose(3);
    assert_eq!(g.page, Page::Report);
    assert_eq!(g.c, estimate);
    g.choose(1);
    assert_eq!(g.c.wages(), 125);
}
#[test]
fn furniture_supports_every_loose_object() {
    use crate::room::{Room, Scene};
    for (r, n) in [(Room::Study, 13), (Room::Lobby, 10), (Room::Op, 12)] {
        let mut scene = Scene::new(r);
        let before: Vec<_> = scene.objects().collect();
        assert_eq!(before.len(), n);
        for _ in 0..180 {
            assert!(scene.update(DT, Hand::default()).broken.is_none());
        }
        for (i, k, p, _) in scene.objects() {
            assert!(p.distance(before[i].2) < 3., "{k:?} moved to {p:?}");
            assert_eq!(scene.hover(p), Some(i));
        }
    }
}

fn grab_prop(g: &mut Game, k: crate::room::Kind) -> Hand {
    let cursor = g.scene().unwrap().pos(k).unwrap();
    assert_eq!(view::hit(g, cursor), None);
    let mut h = Hand {
        cursor,
        clicked: true,
        down: true,
        ..Default::default()
    };
    g.tick(DT, h);
    h.clicked = false;
    h
}

#[test]
fn shelf_grip_stops_a_sideways_placement() {
    use crate::room::{Kind, Room, Scene};
    let mut scene = Scene::new(Room::Study);
    let start = scene.pos(Kind::Phone).unwrap();
    let mut h = Hand {
        cursor: start,
        clicked: true,
        down: true,
        ..Default::default()
    };
    scene.update(DT, h);
    h.clicked = false;
    for _ in 0..38 {
        h.cursor.x += 150. * DT;
        scene.update(DT, h);
    }
    let release = scene.pos(Kind::Phone).unwrap();
    assert!(release.x > start.x + 25.);
    for _ in 0..90 {
        scene.update(DT, Hand::default());
    }
    let rest = scene.pos(Kind::Phone).unwrap();
    assert!((rest.x - release.x).abs() < 2., "{release:?} -> {rest:?}");
}

#[test]
fn office_phone_responds_to_click_placement_and_impact() {
    use crate::room::Kind;
    let mut g = Game::new(None);
    choices(&mut g, &[1, 1]);
    let mut h = grab_prop(&mut g, Kind::Phone);
    h.down = false;
    g.tick(DT, h);
    assert_eq!((g.page, g.office_choice), (Page::Office, 1));
    g.choose(4);
    let cash = g.c.cash;
    let mut h = grab_prop(&mut g, Kind::Phone);
    move_hand(&mut g, &mut h, vec2(411., 195.), 30);
    h.down = false;
    for _ in 0..115 {
        g.tick(DT, h);
    }
    let actual = g.scene().unwrap().pos(Kind::Phone).unwrap();
    assert!(
        actual.distance(vec2(411., 228.)) < 4.,
        "phone at {actual:?}"
    );
    assert_eq!(cash, g.c.cash);
    let mut h = grab_prop(&mut g, Kind::Phone);
    for _ in 0..13 {
        h.cursor.y -= 10.;
        g.tick(DT, h);
    }
    h.down = false;
    for _ in 0..84 {
        g.tick(DT, h);
    }
    let scene = g.scene().unwrap();
    assert!(
        scene.pos(Kind::Phone).is_none(),
        "phone survived at {:?}",
        scene.pos(Kind::Phone)
    );
    assert_eq!(scene.debris().count(), 7);
    assert_eq!(g.c.cash, cash - 3);
    assert_eq!(g.checkpoint.as_ref().unwrap().cash, g.c.cash);
    assert!(g.effects.contains(&(Kind::Phone.sound(true), 1.)));
    g.recover_tool();
    assert!(!g.scene().unwrap().damaged());
    assert_eq!(g.c.cash, cash - 3);
}

#[test]
fn probe_from_lobby_to_arm_and_back_to_overview() {
    use crate::room::{ARM, Kind};
    let mut g = Game::new(None);
    choices(&mut g, &[1, 1, 3]);
    assert_eq!(g.page, Page::Lobby);
    let patient = vec2(51., 186.);
    g.choose(view::hit(&g, patient).unwrap());
    assert_eq!(g.page, Page::Admission);
    let before = g.c.cash;
    let mut h = grab_prop(&mut g, Kind::Scanner);
    move_hand(&mut g, &mut h, ARM, 40);
    h.down = false;
    g.tick(DT, h);
    assert_eq!(g.page, Page::Work);
    assert_eq!(g.c.cash, before - g.scan_cost());
    let tool = g.table.as_ref().unwrap().pos();
    assert_eq!(view::world_cursor(&g, tool + vec2(109., 10.)), tool);
    g.choose(7);
    assert!(g.free_room());
    let mut h = grab_prop(&mut g, Kind::Scanner);
    h.down = false;
    g.tick(DT, h);
    assert!(!g.free_room());
    assert_eq!(g.table.as_ref().unwrap().pos(), tool);
}

#[test]
fn thrown_table_probe_needs_replacement_after_wall_impact() {
    let mut g = Game::new(None);
    choices(&mut g, &[1, 1, 1, 1]);
    let mut h = Hand {
        cursor: g.table.as_ref().unwrap().pos(),
        clicked: true,
        down: true,
        ..Default::default()
    };
    g.tick(DT, h);
    h.clicked = false;
    for _ in 0..11 {
        h.cursor.y -= 9.;
        g.tick(DT, h);
    }
    h.down = false;
    for _ in 0..72 {
        g.tick(DT, h);
    }
    assert!(g.table.as_ref().unwrap().broken);
    g.choose(7);
    assert!(g.scene().unwrap().pos(crate::room::Kind::Scanner).is_none());
    g.choose(7);
    assert!(g.table.as_ref().unwrap().broken);
    g.choose(view::hit(&g, vec2(585., 302.)).unwrap());
    assert!(!g.table.as_ref().unwrap().broken);
    treat(&mut g);
    assert_eq!(g.page, Page::Diagnosis);
}
#[test]
fn exercises_and_syringe_require_a_second_press() {
    let mut g = Game::new(None);
    g.choose(5);
    let b = g.table.as_ref().unwrap();
    let mut h = Hand {
        clicked: true,
        down: true,
        cursor: b.pos(),
        ..Default::default()
    };
    let [one, two] = b.targets.map(|x| x - vec2(41., 0.));
    g.tick(DT, h);
    h.clicked = false;
    move_hand(&mut g, &mut h, two, 30);
    h.pinch = true;
    move_hand(&mut g, &mut h, two, 125);
    assert_eq!(g.table.as_ref().unwrap().progress, 0.);
    h.pinch = false;
    move_hand(&mut g, &mut h, one, 36);
    h.pinch = true;
    move_hand(&mut g, &mut h, one, 127);
    assert!(g.table.as_ref().unwrap().wait_release);
    move_hand(&mut g, &mut h, two, 150);
    assert_eq!(g.table.as_ref().unwrap().count(), 1);
    h.pinch = false;
    g.tick(DT, h);
    h.pinch = true;
    move_hand(&mut g, &mut h, two, 28);
    let partial = g.table.as_ref().unwrap().progress;
    assert!((0.2..0.8).contains(&partial));
    g.choose(9);
    g.tick(0.1, h);
    assert_eq!(g.table.as_ref().unwrap().progress, partial);
    g.choose(9);
    move_hand(&mut g, &mut h, two, 120);
    assert_eq!(g.page, Page::Graduated);
    for lesson in [5, 6, 7] {
        g.choose(2);
        g.choose(lesson);
        treat(&mut g);
        assert_eq!(g.page, Page::Graduated);
    }
}
#[test]
fn seeded_case_variation_stays_inside_safe_bounds() {
    for seed in 1..=144 {
        let q = crate::shift::queue(seed, 1);
        assert!(q.iter().any(|i| matches!(i, 6 | 7)));
        assert!(q.iter().any(|i| *i < 6));
        assert!(q[0] != q[1] && q[0] != q[2] && q[1] != q[2]);
        let b = Table::new(
            Task::Extract,
            crate::shift::draw(seed, 1, 41) % 60000 + 12,
            false,
        );
        for p in b.targets {
            assert!(p.x > 138. && p.x < 290. && p.y > 140. && p.y < 200.);
            assert!(b.stop_sites.iter().all(|q| q.distance(p) > 35.));
        }
        assert!(b.targets[0].distance(b.targets[1]) > 54.);
    }
}
#[test]
fn randomized_full_shift_with_xray() {
    let mut g = Game::new(None);
    choices(&mut g, &[2, 1]);
    g.c.seed = (1..100)
        .find(|seed| crate::shift::queue(*seed, 1).iter().any(|i| *i >= 8))
        .unwrap();
    for _ in 0..3 {
        g.choose(1);
        if g.order().is_some() {
            g.choose(1);
            treat(&mut g);
        } else {
            let film = g.is_film(g.c.cases);
            g.choose(if film { 3 } else { 1 });
            treat(&mut g);
            assert!(g.xray == film && g.scanned && g.page == Page::Diagnosis);
            g.choose(match g.special() {
                Some(Task::Inject) => 2,
                Some(_) => 1,
                None if g.patient().shard => 1,
                _ => 2,
            });
            treat(&mut g);
            if g.page == Page::Work {
                treat(&mut g);
            }
        }
        serve(&mut g);
        g.choose(1);
    }
    assert_eq!(g.page, Page::Report);
    assert_eq!(g.c.successes, 3);
}
#[test]
fn old_save_migrates_and_settings_do_not_touch_career() {
    let path = std::env::temp_dir().join(format!("klemm-v4-{}.sav", std::process::id()));
    std::fs::write(&path, "KLEMM-1 0 1 0 165 65 0 1 0 0 0 0 0 0 0 0 0 0 1\n").unwrap();
    let mut g = Game::new(Some(path.clone()));
    let old = g.checkpoint.clone().unwrap();
    assert_eq!(old.seed, 0);
    choices(&mut g, &[3, 9, 1, 3, 4, 9]);
    assert_eq!(Career::load(&path), Some(old));
    let menu = Game::new(Some(path.clone()));
    assert_eq!(menu.prefs, g.prefs);
    assert!(g.prefs.zoom && !g.prefs.guides);
    g.page = Page::Report;
    g.choose(1);
    assert_ne!(g.c.seed, 0);
    let mut reload = Game::new(Some(path.clone()));
    reload.choose(3);
    assert_eq!(g.c, reload.c);
    assert_eq!(g.variant(), reload.variant());
    assert_eq!(g.queue_id(0), reload.queue_id(0));
    std::fs::write(
        &path,
        "KLEMM-2 555 1 4 2 216 55 31 1 3 2 2 1 0 0 170 0 0 2 1\n",
    )
    .unwrap();
    let mut migrated = Career::load(&path).unwrap();
    assert_eq!(
        (migrated.seed, migrated.cash, migrated.cases),
        (555, 216, 2)
    );
    assert!(migrated.mia_worked && migrated.rack && !migrated.built());
    migrated.repair(3);
    migrated.save(&path).unwrap();
    assert_eq!(Career::load(&path), Some(migrated));
    std::fs::remove_file(path.with_extension("cfg")).unwrap();
    std::fs::remove_file(path).unwrap();
}
#[test]
fn shelf_tools_reach_patient_on_direct_drag() {
    use crate::room::{ARM, Kind};
    for (kind, task) in [
        (Kind::Syringe, Task::Inject),
        (Kind::Ice, Task::Cool),
        (Kind::Xray, Task::Xray),
    ] {
        let mut g = Game::new(None);
        choices(&mut g, &[1, 1]);
        g.c.seed = (1..100)
            .find(|seed| match (kind, crate::shift::queue(*seed, 1)[0]) {
                (Kind::Syringe, 6 | 7) | (Kind::Ice, 8 | 9) | (Kind::Xray, 1 | 3 | 4 | 5) => true,
                _ => false,
            })
            .unwrap();
        g.choose(1);
        let mut h = grab_prop(&mut g, kind);
        move_hand(&mut g, &mut h, ARM, 40);
        h.down = false;
        g.tick(DT, h);
        assert_eq!(
            g.table.as_ref().map(|b| b.task),
            Some(task),
            "{kind:?} {:?}",
            g.notice
        );
        assert!(!g.scene().unwrap().damaged(), "{kind:?} broke a neighbour");
    }
}
#[test]
fn deliberate_release_does_not_regrab_and_rest_recovers_loose_glass() {
    let mut op = Operator::new(Task::Extract, 2, false);
    let at = op.table.targets[0] - Vec2::from_angle(-0.5) * 35.;
    op.hand.pinch = true;
    op.drag(at, 115., 48);
    assert_eq!(op.table.attached, Some(0));
    let drop = at + vec2(29., -8.);
    op.drag(drop, 90., 55);
    assert!(op.table.loose[0]);
    op.hand.pinch = false;
    op.drag(drop, 90., 52);
    assert!(op.table.attached.is_none());
    assert!(op.table.held());
    op.hand.pinch = true;
    op.tick();
    assert_eq!(op.table.attached, Some(0));
    op.table.rest();
    assert!(op.table.piece(0).distance(op.table.targets[0]) < 0.01);
}

#[test]
fn first_piece_bonus_is_optional_and_layout_persists() {
    for want_right in [false, true] {
        let mut g = Game::new(None);
        choices(&mut g, &[2, 1]);
        g.c.seed = (1..1000)
            .find(|seed| {
                g.c.seed = *seed;
                g.order().is_none()
                    && !g.is_film(0)
                    && g.special().is_none()
                    && g.patient().shard
                    && g.priority(Task::Extract) == Some(want_right)
            })
            .unwrap();
        choices(&mut g, &[1, 2, 1]);
        let b = g.table.as_ref().unwrap();
        let initial = b.targets;
        let i = b.priority.unwrap();
        assert_eq!(initial[i].x > initial[1 - i].x, want_right);
        let starts_right = initial[0].x > initial[1].x;
        treat(&mut g);
        assert_eq!(g.table.as_ref().unwrap().targets, initial);
        treat(&mut g);
        assert_eq!(g.page, Page::Station);
        g.choose(2);
        assert!(g.page == Page::Bill && !g.served);
        assert_eq!(g.bonus(), if starts_right == want_right { 12 } else { 0 });
    }
}
#[test]
fn all_swapped_shelves_hold_at_rest() {
    use crate::room::{Room, Scene};
    for r in [Room::Lobby, Room::Study, Room::Op] {
        let mut s = Scene::decorated(r, u32::MAX);
        let before: Vec<_> = s.objects().collect();
        for _ in 0..90 {
            s.update(DT, Hand::default());
        }
        assert!(!s.damaged());
        for (i, k, p, _) in s.objects() {
            assert!(before[i].2.distance(p) < 3., "{k:?}");
        }
    }
}

fn carry(g: &mut Game, k: crate::room::Kind, x: f32) {
    let cursor = g.counter.as_ref().unwrap().scene.pos(k).unwrap();
    let mut h = Hand {
        cursor,
        clicked: true,
        down: true,
        ..Default::default()
    };
    g.tick(DT, h);
    assert!(g.counter.as_ref().unwrap().scene.held().is_none());
    h.clicked = false;
    h.pinch = true;
    g.tick(DT, h);
    assert!(g.counter.as_ref().unwrap().scene.held().is_some());
    move_hand(g, &mut h, vec2(cursor.x, 132.), 20);
    move_hand(g, &mut h, vec2(x, 132.), 20);
    move_hand(g, &mut h, vec2(x, 202.), 35);
    assert!(!g.counter.as_ref().unwrap().ready());
    h.pinch = false;
    for _ in 0..130 {
        g.tick(DT, h);
    }
    assert!(g.counter.as_ref().unwrap().scene.held().is_none());
}

fn serve(g: &mut Game) {
    assert_eq!(g.page, Page::Station);
    let s = g.counter.as_ref().unwrap();
    let mut items = s.wishes.clone();
    if items.is_empty() {
        let mut left = s.target;
        let mut stock: Vec<_> = s.scene.objects().map(|(_, k, _, _)| k).collect();
        stock.sort_by_key(|k| -k.units());
        for k in stock {
            if left >= k.units() {
                left -= k.units();
                items.push(k);
            }
        }
        assert_eq!(left, 0);
    }
    for (i, k) in items.into_iter().enumerate() {
        carry(g, k, 410. + 80. * i as f32);
    }
    assert!(g.counter.as_ref().unwrap().ready());
    let pos = if g.training() {
        vec2(260., 306.)
    } else {
        vec2(174., 308.)
    };
    g.choose(view::hit(g, pos).unwrap());
    assert!(g.served && g.counter.is_none());
    assert_eq!(g.page, Page::Bill);
}

#[test]
fn station_retry_and_alternative_orders() {
    use crate::room::Kind::*;
    let mut g = Game::new(None);
    choices(&mut g, &[1, 2]);
    g.page = Page::Station;
    g.counter = Some(Box::new(crate::station::Counter::new(
        false, 1, false, true,
    )));
    carry(&mut g, Case, 415.);
    carry(&mut g, Ice, 505.);
    assert_eq!(g.counter.as_ref().unwrap().value, 6);
    g.choose(1);
    assert_eq!(g.page, Page::Station);
    carry(&mut g, Ice, 208.);
    carry(&mut g, Dressing, 505.);
    assert!(g.counter.as_ref().unwrap().ready());
    g.choose(1);
    assert_eq!(g.service_pay(), 16);
    g.choose(1);
    for seed in 0..128 {
        let mut totals = [0; 16];
        totals[0] = 1;
        let station = crate::station::Counter::new(false, seed, true, false);
        for (_, k, _, _) in station.scene.objects() {
            let w = k.units() as usize;
            for i in (w..=15).rev() {
                totals[i] += totals[i - w];
            }
        }
        assert!(totals[station.target as usize] >= 2);
    }
}

#[test]
fn complaints_buildings_and_costs_survive_reload() {
    let path = std::env::temp_dir().join(format!("station-{}.sav", std::process::id()));
    let mut g = Game::new(Some(path.clone()));
    g.checkpoint = None;
    choices(&mut g, &[1, 1]);
    g.c.repair(6);
    g.page = Page::Bill;
    g.hp = 62;
    g.choose(1);
    assert_eq!(g.c.complaints, 1);
    let scan = g.scan_cost();
    choices(&mut g, &[4, 3, 2, 1]);
    assert!(g.c.levels[1] > 0 && g.c.levels[0] > 0);
    assert_eq!(g.scan_cost(), scan - 6);
    assert_eq!(g.c.investment, 90 + 110);
    assert_eq!(g.c.complaints, 0);
    assert_eq!(g.c.repairs, 6);
    assert_eq!(g.c.supplies(), 0);
    assert_eq!(g.c.cash, 165 + g.c.receipts - 6 - 90 - 110 - Career::REFUND);
    assert_eq!(Career::load(&path).unwrap(), g.c);
    let mut c = g.c.clone();
    c.complaints = 2;
    let cash = c.cash;
    c.finish_day();
    assert_eq!(c.fines, 50);
    assert_eq!(c.cash, cash - 50 - c.bills());
    c.next_day();
    assert!(
        c.levels[1] > 0
            && c.levels[0] > 0
            && c.expenses == 0
            && c.complaints == 0
            && c.repairs == 0
    );
    std::fs::remove_file(path).unwrap();
}
#[test]
fn station_wrong_item_reset_and_pause() {
    let mut g = Game::new(None);
    choices(&mut g, &[1, 1]);
    g.page = Page::Station;
    g.choose(8);
    let s = g.counter.as_ref().unwrap();
    let wishes = s.wishes.clone();
    let wrong = s
        .scene
        .objects()
        .map(|(_, k, _, _)| k)
        .find(|k| !wishes.contains(k))
        .unwrap();
    carry(&mut g, wrong, 450.);
    assert!(g.counter.as_ref().unwrap().extra);
    g.choose(8);
    let s = g.counter.as_ref().unwrap();
    assert_eq!(s.wishes, wishes);
    let cursor = s.scene.pos(wishes[0]).unwrap();
    let h = Hand {
        cursor,
        down: true,
        pinch: true,
        ..Default::default()
    };
    g.tick(1. / 30., h);
    assert!(g.counter.as_ref().unwrap().scene.held().is_some());
    g.escape();
    g.tick(0.1, h);
    assert!(g.counter.as_ref().unwrap().scene.held().is_none());
    g.choose(1);
    serve(&mut g);
}

#[test]
fn seeded_heavy_glass_can_be_delivered() {
    for mode in [1, 2] {
        let mut g = Game::new(None);
        choices(&mut g, &[mode, 2]);
        g.c.seed = (1..128)
            .find(|seed| {
                g.c.seed = *seed;
                g.order().is_none()
                    && !g.is_film(0)
                    && g.special().is_none()
                    && g.patient().shard
                    && Table::new(Task::Extract, g.variant(), true).heavy.is_some()
            })
            .unwrap();
        choices(&mut g, &[1, 2, 1]);
        assert!(g.table.as_ref().unwrap().heavy.is_some());
        treat(&mut g);
        assert_eq!(g.table.as_ref().unwrap().task, Task::Patch);
        treat(&mut g);
        serve(&mut g);
        let before = g.c.cash;
        g.choose(1);
        assert_eq!(g.c.admin, 1);
        assert!(g.c.cash > before + 16);
    }
}
#[test]
fn escape_is_one_level_and_only_pauses_at_desk() {
    let mut g = Game::new(None);
    choices(&mut g, &[1, 2, 4, 5, 9]);
    for page in [Page::Build, Page::Ledger, Page::Desk] {
        g.escape();
        assert_eq!(g.page, page);
        assert!(!g.paused && !g.settings);
    }
    g.escape();
    assert!(g.paused);
    g.choose(9);
    g.escape();
    assert!(g.paused);
    g.escape();
    assert!(!g.paused);
    choices(&mut g, &[3, 1]);
    g.escape();
    assert_eq!(g.page, Page::Lobby);
    g.escape();
    choices(&mut g, &[1, 1, 10]);
    g.escape();
    assert_eq!(g.page, Page::Work);
    g.escape();
    assert_eq!(g.page, Page::Desk);
    let budget = g.c.cash;
    g.choose(1);
    treat(&mut g);
    assert_eq!(g.page, Page::Diagnosis);
    assert_eq!(g.c.cash, budget);
}
#[test]
fn upgrade_ladder_and_career_migration() {
    let path = std::env::temp_dir().join(format!("klemm-6-{}.sav", std::process::id()));
    std::fs::write(
        &path,
        "KLEMM-3 999 0 1 0 5000 65 0 1 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 1 1 0 0 0\n",
    )
    .unwrap();
    let mut g = Game::new(Some(path.clone()));
    choices(&mut g, &[3, 4, 5]);
    assert_eq!(g.c.levels, [1, 1, 0, 0, 0]);
    for n in 1..=5 {
        for _ in 0..3 {
            g.choose(n);
        }
    }
    assert_eq!(g.c.levels, [3; 5]);
    assert_eq!(g.c.cash + g.c.investment, 5000);
    assert_eq!(Career::load(&path), Some(g.c.clone()));
    assert_eq!(g.xray_cost(), 0);
    g.c.assistant = true;
    assert_eq!(g.c.wages(), 125);
    std::fs::remove_file(path).unwrap();
}
#[test]
fn target_and_station_post_once_before_billing() {
    let mut g = Game::new(None);
    choices(&mut g, &[1, 1, 1, 2, 1]);
    let start = g.c.cash;
    treat(&mut g);
    treat(&mut g);
    assert_eq!(g.c.cash, start + 12);
    let before = g.c.cash;
    serve(&mut g);
    assert_eq!(g.c.cash, before + 6);
    assert_eq!(g.checkpoint.as_ref().unwrap().paid, 3);
    let next = g.invoice(1);
    assert_eq!(next.cash, g.c.cash + g.fee());
    assert_eq!(next.paid, 0);
    g.escape();
    g.escape();
    g.choose(3);
    g.choose(3);
    assert_eq!(g.page, Page::Desk);
    choices(&mut g, &[1, 2, 1]);
    treat(&mut g);
    treat(&mut g);
    assert_eq!(g.page, Page::Bill);
    assert_eq!(g.c.cash, before + 6);
    g.choose(1);
    assert_eq!(g.c.cash, next.cash);
}
#[test]
fn xray_sweeps_both_directions_without_jumps() {
    for hard in [true, false] {
        let mut seen = [false; 2];
        for variant in 12..50 {
            let mut s = Operator::new(Task::Xray, variant, hard);
            let dir = s.table.reverse_scan() as usize;
            if seen[dir] {
                continue;
            }
            seen[dir] = true;
            s.drag(s.table.scan_end(), 300., 130);
            assert!(s.done && s.hits == 0);
            if seen == [true, true] {
                break;
            }
        }
        assert!(seen == [true, true]);
    }
}
#[test]
fn three_case_campaign_and_contracts() {
    use crate::story::{FUNDS, MOB};
    let mut g = Game::launch(None);
    g.choose(2);
    assert!(g.settings);
    g.escape();
    assert_eq!(g.page, Page::Title);
    choices(&mut g, &[1, 6]);
    assert_eq!(g.page, Page::Letter);
    assert!(g.c.story.is_none());
    choices(&mut g, &[1, 1, 5, 1]);
    assert_eq!(g.page, Page::Market);
    g.c.seed = (1..128)
        .find(|seed| {
            g.c.seed = *seed;
            g.c.target(MOB) == 2
        })
        .unwrap();
    assert_ne!(g.c.target(FUNDS), 2);
    choices(&mut g, &[1, 2]);
    g.escape();
    assert_eq!(g.page, Page::Computer);
    g.escape();
    assert_eq!(g.page, Page::Desk);
    assert!(g.instruction().is_some());
    for slot in 0..3 {
        g.choose(1);
        assert_eq!(g.page, Page::Admission);
        if slot == 2 {
            choices(&mut g, &[5, 1]);
            assert!(g.shadow);
            treat(&mut g);
        } else {
            let start: Vec<_> = g.scene().unwrap().objects().collect();
            g.choose(if slot == 0 { 1 } else { 3 });
            treat(&mut g);
            assert_eq!(g.page, Page::Diagnosis);
            assert_eq!(start, g.scene().unwrap().objects().collect::<Vec<_>>());
            g.choose(slot + 1);
            treat(&mut g);
            if g.page == Page::Work {
                treat(&mut g);
            }
            assert!(g.rooms[crate::room::Room::Op as usize].is_none());
            serve(&mut g);
            g.choose(if g.c.active(FUNDS) { 4 } else { 1 });
        }
        assert_eq!(g.c.cases, slot as i32 + 1);
    }
    assert_eq!(g.page, Page::Report);
    let s = g.c.story.as_ref().unwrap();
    assert_eq!(
        (s.debt, s.standing, s.done, s.installment),
        (9900, [65, 65], 3, 100)
    );
    let path = std::env::temp_dir().join(format!("klemm-night-{}.sav", std::process::id()));
    g.c.save(&path).unwrap();
    let mut loaded = Game::new(Some(path.clone()));
    loaded.choose(3);
    assert_eq!(loaded.c.story, g.c.story);
    assert_eq!(loaded.page, Page::Report);
    std::fs::remove_file(path).unwrap();
    let booked = loaded.tomorrow().unwrap();
    loaded.choose(1);
    assert_eq!(loaded.page, Page::Lobby);
    assert_eq!(loaded.name(3), booked);
    loaded.choose(14);
    assert_eq!(loaded.page, Page::Admission);
    assert_eq!(loaded.patient().name, booked);
    assert_eq!(loaded.c.story.unwrap().accepted, 0);
}
#[test]
fn debt_reputation_and_heat_limits() {
    let mut g = Game::launch(None);
    choices(&mut g, &[1, 6, 1, 1]);
    let c = &mut g.c;
    c.cash = c.bills() + 99;
    c.finish_day();
    assert!(c.ending().is_some());
    assert_eq!(c.story.as_ref().unwrap().debt, 10000);
    c.story = Some(Default::default());
    c.cash = 5000;
    c.story.as_mut().unwrap().standing = [25, 30];
    c.finish_day();
    assert!(c.ending().is_none());
    assert_eq!(c.story.as_ref().unwrap().standing, [25, 30]);
    c.story.as_mut().unwrap().accepted = 1;
    c.finish_day();
    c.finish_day();
    assert!(c.lost());
    c.story = Some(Default::default());
    c.heat = 100;
    assert!(c.lost());
    c.heat = 0;
    c.story.as_mut().unwrap().debt = 100;
    c.finish_day();
    assert!(c.ending().is_some() && !c.lost());
}
#[test]
fn special_scan_routes_and_police_stop() {
    for (id, task, choice) in [(12, Task::Cool, 1), (13, Task::Inject, 2)] {
        let mut g = Game::new(None);
        choices(&mut g, &[1, 2]);
        g.c.seed = (1..500)
            .find(|s| crate::shift::queue(*s, 1)[0] == id)
            .unwrap();
        g.choose(1);
        g.choose(3);
        assert_eq!(g.page, Page::Admission);
        g.choose(1);
        treat(&mut g);
        g.choose(3 - choice);
        assert_eq!(g.page, Page::Diagnosis);
        g.choose(choice);
        assert_eq!(g.table.as_ref().unwrap().task, task);
        treat(&mut g);
        assert_eq!(g.page, Page::Station);
    }
    let mut g = Game::launch(None);
    choices(&mut g, &[1, 6, 1, 1]);
    g.c.heat = 99;
    choices(&mut g, &[2, 1]);
    assert_eq!(g.page, Page::Ending);
    assert_eq!(g.c.heat, 100);
    assert_eq!(g.checkpoint.as_ref().unwrap().heat, 100);
}
#[test]
fn new_career_goals_projects_and_early_payoff() {
    let mut g = Game::launch(None);
    choices(&mut g, &[1, 6, 1, 1]);
    assert_eq!(g.c.heat, 0);
    g.choose(6);
    assert_eq!(g.page, Page::Projects);
    let initial = g.c.cash;
    g.choose(1);
    assert_eq!(g.c.cash, initial);
    g.escape();
    for i in 1..=2 {
        g.choose(1);
        g.page = Page::Bill;
        g.served = true;
        let preview = g.invoice(1);
        assert_eq!(preview.progress.hits, i);
        assert_eq!(
            preview.cash,
            g.c.cash + g.fee() + if i == 2 { 80 } else { 0 }
        );
        assert_eq!(g.c.progress.hits, i - 1);
        g.choose(1);
        assert_eq!(g.c, preview);
    }
    assert_eq!(g.c.progress.stars, 1);
    let cash = g.c.cash;
    choices(&mut g, &[6, 1, 1]);
    assert!(g.c.progress.has(0));
    assert_eq!(g.c.cash, cash - 150);
    g.escape();
    g.choose(1);
    g.page = Page::Bill;
    g.served = true;
    g.choose(1);
    assert_eq!(g.page, Page::Report);
    assert_eq!(g.c.progress.stars, 1);
    g.c.cash = 750;
    let old = g.c.net();
    g.choose(4);
    assert_eq!(g.c.cash, 250);
    assert_eq!(g.c.story.as_ref().unwrap().debt, 9400);
    assert_eq!(g.c.net(), old - 500);
    let path = std::env::temp_dir().join(format!("klemm-progress-{}.sav", std::process::id()));
    g.c.save(&path).unwrap();
    assert_eq!(Career::load(&path), Some(g.c.clone()));
    std::fs::remove_file(path).unwrap();
    g.choose(2);
    assert_eq!(g.page, Page::Desk);
    assert!(g.c.care);
    assert_eq!(g.c.progress.history[5], old - 500);
    assert_eq!(g.c.progress.hits, 0);
    assert_eq!(g.c.progress.extra, 0);
    assert!(g.c.progress.has(0));
}
#[test]
fn alternative_treatment_is_optional_and_charged_once() {
    let mut g = Game::launch(None);
    choices(&mut g, &[1, 6, 1, 1]);
    g.c.seed = 42;
    g.c.cash = 1500;
    g.c.progress.stars = 4;
    choices(&mut g, &[6, 1, 2, 3, 4, 1]);
    assert_eq!(g.c.progress.installed, 7);
    assert_eq!(g.c.cash, 730);
    let cost = g.express_cost();
    choices(&mut g, &[7, 6]);
    assert_eq!(g.page, Page::Diagnosis);
    assert!(g.scanned && g.exam && g.express);
    assert_eq!(g.c.cash, 730 - cost);
    g.choose(1);
    treat(&mut g);
    assert_eq!(g.page, Page::Station);
    assert!(g.exam_won());
    let fee = g.fee();
    g.seconds = 46.;
    assert_eq!(g.fee(), fee - 65);
    g.choose(3);
    assert!(g.served && g.delegated);
    assert_eq!(g.c.paid & 2, 0);
    assert_eq!(g.bonus(), 12);
    let cash = 730 - cost + 12 - 18;
    assert_eq!(g.c.cash, cash);
    let fee = g.fee();
    g.choose(1);
    assert_eq!(g.c.cash, cash + fee);
}
#[test]
fn volume_meter_uses_real_click_targets() {
    let mut g = Game::launch(None);
    g.choose(2);
    for j in 0..6 {
        let at = vec2(417. + j as f32 * 20., 103.);
        g.choose(view::hit(&g, at).unwrap());
        assert_eq!(g.prefs.volume, j);
    }
    g.choose(view::hit(&g, vec2(444., 281.)).unwrap());
    assert!(!g.settings);
}
#[test]
fn legacy_story_keeps_police_and_can_finish_with_a_final_payment() {
    let mut g = Game::launch(None);
    choices(&mut g, &[1, 6, 1, 1]);
    let path = std::env::temp_dir().join(format!("klemm-legacy-night-{}.sav", std::process::id()));
    g.c.heat = 37;
    g.c.save(&path).unwrap();
    // Version 5 had the same campaign payload immediately after the base fields.
    let text = std::fs::read_to_string(&path).unwrap();
    let mut fields: Vec<_> = text.split_whitespace().collect();
    fields[0] = "KLEMM-5";
    fields.drain(36..60);
    std::fs::write(&path, fields.join(" ")).unwrap();
    let old = Career::load(&path).unwrap();
    assert_eq!(old, g.c);
    std::fs::remove_file(path).unwrap();
    g.c.cases = 3;
    g.c.cash = 550;
    g.c.story.as_mut().unwrap().debt = 400;
    g.page = Page::Report;
    g.choose(4);
    assert_eq!(g.page, Page::Ending);
    assert_eq!(g.c.cash, 150);
    assert!(!g.c.lost());
    assert_eq!(g.checkpoint.unwrap().story.unwrap().debt, 0);
}
#[test]
fn office_shelf_items_open_their_actual_destinations() {
    use crate::room::Kind;
    let mut g = Game::new(None);
    choices(&mut g, &[1, 1]);
    for (item, page) in [
        (Kind::PenCup, Page::Office),
        (Kind::Clock, Page::Ledger),
        (Kind::Globe, Page::Projects),
    ] {
        let mut h = grab_prop(&mut g, item);
        h.down = false;
        g.tick(DT, h);
        assert_eq!(g.page, page);
        g.escape();
        assert_eq!(g.page, Page::Desk);
    }
}

#[test]
fn medical_roster_tracks_the_person_and_survives_reload() {
    let path = std::env::temp_dir().join(format!(
        "complications-admission-{}.sav",
        std::process::id()
    ));
    let mut g = Game::new(None);
    g.path = Some(path.clone());
    choices(&mut g, &[6, 1, 1]);
    let target = g.c.target(crate::story::FUNDS);
    let patient = g.name(target);
    let regular = g.name(0);
    g.choose(3);
    assert_eq!(view::hit(&g, vec2(350., 70.)), Some(14));
    g.choose(16);
    assert_eq!(g.page, Page::Lobby);
    g.choose(14);
    assert_eq!(g.page, Page::Admission);
    assert_eq!(g.file(0), 3);
    assert_eq!(g.name(1), regular);
    assert_eq!(g.name(g.c.target(crate::story::FUNDS)), patient);
    assert_ne!(g.name(0), regular);
    let mut reloaded = Game::new(Some(path.clone()));
    reloaded.choose(3);
    assert_eq!(reloaded.c, g.c);
    assert_eq!(reloaded.variant(), g.variant());
    assert_eq!(reloaded.patient().name, g.patient().name);
    reloaded.c.paid = 1;
    choices(&mut reloaded, &[3, 12]);
    assert_eq!(reloaded.page, Page::Lobby);
    assert_eq!(reloaded.c.roster, g.c.roster);
    let orig = std::fs::read_to_string(&path).unwrap();
    let mut fields: Vec<_> = orig.split_whitespace().collect();
    fields[47] = fields[46];
    std::fs::write(&path, fields.join(" ")).unwrap();
    assert!(Career::load(&path).is_none());
    fields.drain(46..60);
    fields[0] = "KLEMM-6";
    std::fs::write(&path, fields.join(" ")).unwrap();
    assert_eq!(Career::load(&path).unwrap().roster, crate::clinic::ROSTER);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn unaccepted_jobs_do_not_end_a_medical_career() {
    let mut c = Career::new(false);
    c.story = Some(Default::default());
    c.heat = 0;
    for _ in 0..10 {
        c.cash += 460;
        c.finish_day();
        assert!(c.ending().is_none());
        c.next_day();
    }
    let s = c.story.unwrap();
    assert_eq!(s.standing, [50, 50]);
    assert_eq!(s.debt, 9000);
}

#[test]
fn echo_clinic_links_the_exam_ward_and_next_shift() {
    for quick in [false, true] {
        let mut g = Game::new(None);
        choices(&mut g, &[6, 1, 1]);
        g.c.seed = 42;
        choices(&mut g, &[4, 2, 4, 3, 15, 1]);
        let b = g.table.as_ref().unwrap();
        assert_eq!(b.task, Task::Probe);
        assert!(b.echo.is_some());
        if quick {
            let at = b.targets[0];
            let mut h = Hand {
                cursor: b.pos(),
                clicked: true,
                down: true,
                pinch: true,
                ..Default::default()
            };
            g.tick(DT, h);
            h.clicked = false;
            move_hand(&mut g, &mut h, at, 40);
        } else {
            treat(&mut g);
        }
        assert_eq!(g.page, Page::Diagnosis);
        assert_eq!(g.shield, u8::from(!quick));
        assert_eq!(g.survey.is_some(), !quick);
        g.choose(1);
        let b = g.table.as_ref().unwrap();
        assert_eq!(b.double_pack, !quick);
        if let Some(sites) = g.survey {
            assert_eq!(b.targets, sites);
        }
        treat(&mut g);
        serve(&mut g);
        let patient = g.patient().name;
        assert!(g.books_return(1));
        assert!(!g.books_return(2));
        assert!(g.invoice(1).tomorrow.is_some());
        assert_eq!(g.tomorrow(), None);
        g.choose(1);
        assert_eq!(g.tomorrow(), Some(patient));
        // Bring the VIP forward, then finish the original wound case.
        choices(&mut g, &[3, 14, 1]);
        assert!(g.vip());
        treat(&mut g);
        serve(&mut g);
        assert!(!g.books_return(1));
        choices(&mut g, &[1, 1, 1]);
        treat(&mut g);
        g.choose(2);
        treat(&mut g);
        serve(&mut g);
        g.choose(1);
        assert_eq!(g.page, Page::Report);
        let path =
            std::env::temp_dir().join(format!("complications-return-{}.sav", std::process::id()));
        g.c.save(&path).unwrap();
        g.c = Career::load(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        g.choose(1);
        assert_eq!(g.page, Page::Lobby);
        assert_eq!(g.name(3), patient);
        assert_eq!(g.base_fee(3), 132);
        for slot in 0..6 {
            for other in 0..slot {
                assert_ne!(g.identity(slot), g.identity(other));
            }
        }
        g.choose(14);
        assert_eq!(g.patient().name, patient);
        assert!(g.patient().complaint.contains("Eis"));
        assert!(!g.can_book());
        assert_eq!(g.special(), Some(Task::Inject));
    }
}

#[test]
fn suction_and_mia_change_the_operation() {
    for (drop, assistant) in [(false, false), (true, false), (true, true)] {
        let mut g = Game::new(None);
        choices(&mut g, &[6, 1, 1]);
        g.c.seed = 42;
        g.c.assistant = assistant;
        choices(&mut g, &[4, 5, 3, 6, 4, 3, 16, 3]);
        treat(&mut g);
        g.choose(1);
        let b = g.table.as_ref().unwrap();
        assert!(b.chute && b.heavy.is_some());
        let targets = b.targets;
        let mut h = Hand {
            cursor: b.pos(),
            clicked: true,
            down: true,
            ..Default::default()
        };
        g.tick(DT, h);
        h.clicked = false;
        let tip = Vec2::from_angle(-0.5) * 35.;
        move_hand(&mut g, &mut h, targets[0] - tip, 55);
        h.pinch = true;
        let dest = if drop {
            targets[0] + Vec2::Y * 25.
        } else {
            vec2(TRAY.x, 148.)
        };
        move_hand(&mut g, &mut h, dest - tip, 65);
        h.pinch = false;
        g.tick(DT, h);
        assert_eq!(g.drops, u8::from(drop));
        if drop {
            g.recover_tool();
            treat(&mut g);
        } else {
            let b = g.table.as_ref().unwrap();
            assert!(b.feeding.is_some() && b.count() == 0);
            move_hand(&mut g, &mut h, dest - tip, 110);
            assert_eq!(g.table.as_ref().unwrap().count(), 1);
            move_hand(&mut g, &mut h, targets[1] - tip, 55);
            h.pinch = true;
            move_hand(&mut g, &mut h, TRAY - tip, 80);
            h.pinch = false;
            g.tick(DT, h);
        }
        let closure = if drop && !assistant {
            Task::Seal
        } else {
            Task::Patch
        };
        assert_eq!(g.table.as_ref().unwrap().task, closure);
        treat(&mut g);
        assert_eq!(g.page, Page::Station);
        assert_eq!(g.charges()[1].1, 0);
    }
}

#[test]
fn primary_wound_has_two_payable_treatments() {
    for (choice, task, pay) in [(1, Task::Seal, 24), (2, Task::Patch, 0)] {
        let mut g = Game::new(None);
        choices(&mut g, &[6, 1, 1, 1, 1]);
        treat(&mut g);
        g.choose(choice);
        assert_eq!(g.table.as_ref().unwrap().task, task);
        treat(&mut g);
        assert_eq!(g.page, Page::Station);
        assert_eq!(g.charges()[1].1, pay);
        assert_eq!(g.visit().case().0, if choice == 1 { 13 } else { 12 });
    }
}

fn click_on(g: &mut Game, x: f32, y: f32) {
    let n =
        view::hit(g, vec2(x, y)).unwrap_or_else(|| panic!("No action at {x},{y} on {:?}", g.page));
    g.choose(n);
}

#[test]
fn desktop_orders_physical_pack_and_consumes_it_once() {
    use crate::{pc::App, room::Kind, stock::Supply};
    let path = std::env::temp_dir().join(format!("klemm-ward-stock-{}.sav", std::process::id()));
    let mut g = Game::new(None);
    g.path = Some(path.clone());
    choices(&mut g, &[6, 1, 1]);
    g.c.seed = 42;
    let h = grab_prop(&mut g, Kind::Terminal);
    g.tick(DT, Hand { down: false, ..h });
    assert_eq!(g.page, Page::Computer);
    click_on(&mut g, 61., 60.);
    assert_eq!(g.pc.app, Some(App::Finance));
    click_on(&mut g, 540., 47.);
    assert!(g.pc.minimized);
    click_on(&mut g, 168., 336.);
    assert!(!g.pc.minimized);
    g.escape();
    assert!(g.pc.app.is_none() && !g.paused);
    click_on(&mut g, 57., 137.);
    click_on(&mut g, 119., 127.);
    let before = g.c.cash;
    click_on(&mut g, 458., 252.);
    assert_eq!(g.c.stock.spent, 10);
    assert_eq!(g.c.cash, before - 10);
    assert_eq!(g.c.stock.count(), 2);
    let paid = g.c.clone();
    click_on(&mut g, 458., 252.);
    assert_eq!(g.c, paid);
    g.escape();
    assert_eq!(g.page, Page::Computer);
    g.escape();
    assert!(g.page == Page::Desk && !g.paused);
    click_on(&mut g, 35., 149.);
    assert_eq!(g.page, Page::Storage);
    let mut h = grab_prop(&mut g, Kind::Ice);
    move_hand(&mut g, &mut h, vec2(455., 255.), 20);
    assert!(
        g.scene()
            .unwrap()
            .pos(Kind::Ice)
            .unwrap()
            .distance(h.cursor)
            < 3.
    );
    g.tick(DT, Hand { down: false, ..h });
    assert_eq!(g.c.packed().unwrap().kind, Supply::Frost);
    let mut restored = Game::new(Some(path.clone()));
    restored.choose(3);
    assert_eq!(restored.c, g.c);
    let mut g = restored;
    choices(&mut g, &[3, 14, 1]);
    assert!(g.table.as_ref().unwrap().double_pack);
    treat(&mut g);
    assert_eq!(g.used, Some(Supply::Frost));
    serve(&mut g);
    assert_eq!(g.invoice(1).stock.count(), 1);
    assert_eq!(g.c.stock.count(), 2);
    g.choose(1);
    assert_eq!(g.c.stock.count(), 1);
    assert_eq!(g.c, Career::load(&path).unwrap());
    std::fs::remove_file(path).unwrap();
}

#[test]
fn pack_film_for_first_wound() {
    let mut g = Game::new(None);
    choices(&mut g, &[6, 1, 1, 20]);
    click_on(&mut g, 475., 166.);
    choices(&mut g, &[23, 11, 1]);
    let b = g.table.as_ref().unwrap();
    assert!(b.film);
    let at = b.targets[0];
    let mut h = Hand {
        cursor: b.pos(),
        clicked: true,
        down: true,
        ..Default::default()
    };
    g.tick(DT, h);
    h.clicked = false;
    move_hand(&mut g, &mut h, at, 130);
    assert_eq!(g.page, Page::Diagnosis);
    assert!(g.survey.is_some() && g.shield == 1);
    g.choose(1);
    treat(&mut g);
    serve(&mut g);
    g.choose(1);
    assert!(g.c.stock.packed.is_none() && g.c.stock.count() == 0);
}

#[test]
fn night_supply_has_deterministic_risk_expiry_and_disposal() {
    use crate::{pc::App, stock::Supply};
    let mut g = Game::new(None);
    choices(&mut g, &[6, 1, 1, 5]);
    click_on(&mut g, 168., 140.);
    assert_eq!(g.pc.app, Some(App::Night));
    let before = g.c.cash;
    g.c.heat = 83;
    click_on(&mut g, 453., 255.);
    assert_eq!((g.c.cash, g.c.stock.count(), g.c.heat), (before, 1, 83));
    g.c.heat = 0;
    click_on(&mut g, 453., 255.);
    assert_eq!((g.c.cash, g.c.stock.count(), g.c.heat), (before - 5, 2, 22));
    click_on(&mut g, 120., 255.);
    assert_eq!(g.inspected, Some(1));
    click_on(&mut g, 478., 164.);
    let lot = g.c.packed().unwrap();
    assert!(lot.shady && lot.kind == Supply::Film && lot.until == 1);
    g.escape();
    g.c.next_day();
    assert!(g.c.packed().is_none());
    let mut restarted = Game::new(None);
    restarted.c = g.c.clone();
    restarted.c.seed = (1..128)
        .find(|seed| matches!(crate::shift::queue(*seed, 2)[0], 0 | 2 | 10..=13))
        .unwrap();
    restarted.page = Page::Desk;
    choices(&mut restarted, &[1, 1]);
    assert!(!restarted.table.as_ref().unwrap().film);
    assert_eq!(g.c.stock.expired(g.c.day), 1);
    g.open_storage();
    g.inspect_action();
    assert_eq!(g.c.stock.count(), 1);
    assert_eq!(g.c.stock.expired(g.c.day), 0);
    assert_eq!(g.c.stock.spent, 0);
}

#[test]
fn pc_hiring_rack_and_mail_drive_the_same_career() {
    use crate::pc::App;
    let mut g = Game::new(None);
    choices(&mut g, &[6, 1, 1, 5]);
    g.c.medical = 2;
    click_on(&mut g, 59., 238.);
    click_on(&mut g, 468., 251.);
    assert!(g.c.assistant && g.c.wages() == 167);
    click_on(&mut g, 115., 126.);
    click_on(&mut g, 468., 251.);
    assert_eq!(g.pc.app, Some(App::Orders));
    g.escape();
    click_on(&mut g, 157., 63.);
    click_on(&mut g, 140., 244.);
    let before = g.c.cash;
    click_on(&mut g, 488., 252.);
    click_on(&mut g, 488., 252.);
    assert_eq!(g.c.cash, before - 72);
    assert_eq!(g.c.capacity(), 4);
    choices(&mut g, &[26, 22, 31, 40, 40, 40]);
    assert!(g.c.stock.slots[3].unwrap().until == 3);
    choices(&mut g, &[26, 25, 31, 40]);
    assert_eq!(g.page, Page::Storage);
    let mut h = grab_prop(&mut g, crate::room::Kind::Dressing);
    move_hand(&mut g, &mut h, vec2(235., 217.), 20);
    g.tick(DT, Hand { down: false, ..h });
    assert_eq!(g.c.stock.slots[3].unwrap().kind, crate::stock::Supply::Film);
    g.inspect_action();
    g.inspect_action();
    assert!(g.c.stock.packed.is_none());
    assert_eq!(g.c.stock.count(), 4);
    g.escape();
    choices(&mut g, &[5, 25, 32, 40]);
    assert_eq!(g.pc.app, Some(App::Finance));
}

#[test]
fn v7_import_and_invalid_inventory() {
    let path = std::env::temp_dir().join(format!("klemm-v8-{}.sav", std::process::id()));
    let mut g = Game::new(None);
    choices(&mut g, &[6, 1, 1, 5, 21, 35, 40, 26, 22, 31, 40, 41, 21]);
    let expected = g.c.clone();
    assert!(expected.rack && expected.packed().is_some());
    expected.save(&path).unwrap();
    assert_eq!(Career::load(&path), Some(expected.clone()));
    let save = std::fs::read_to_string(&path).unwrap();
    let mut fields: Vec<_> = save.split_whitespace().collect();
    fields[55] = "4";
    std::fs::write(&path, fields.join(" ")).unwrap();
    assert!(Career::load(&path).is_none());
    fields.drain(54..60);
    fields[0] = "KLEMM-7";
    std::fs::write(&path, fields.join(" ")).unwrap();
    let old = Career::load(&path).unwrap();
    assert!(old.rack && old.stock.count() == 1 && old.stock.packed.is_none());
    assert_eq!(old.story, expected.story);
    assert_eq!(old.cash, expected.cash);
    std::fs::remove_file(path).unwrap();
}
