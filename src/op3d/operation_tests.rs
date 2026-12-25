//! Exercise the real tray, field, admission and invoice paths together.
use super::super::tools::{CHEAP, PRECISION};
use super::{tests::clinic, *};

fn access_case() -> (Game, Workspace, ClinicState) {
    let (game, mut work, mut hub) = clinic();
    let seat = hub
        .queue
        .iter()
        .flatten()
        .find(|e| e.def.site().profile.aorta.is_some())
        .unwrap()
        .seat;
    hub.visit(Target::Seat(seat), &mut work);
    let c = &mut work.case;
    c.exam.zone = c.zone();
    c.exam.located = true;
    c.submit();
    c.xray(true);
    c.plan.finish();
    assert!(c.plan.cutting() && c.plan.located);
    work.issue_kit();
    work.bench
        .supply_blades(work.preview.as_ref().unwrap_or(&game.c));
    (game, work, hub)
}

fn trace(hub: &mut ClinicState, plan: &mut ProcedurePlan, z: f32, end: f32) {
    let h = plan.closure.site.profile.half.x;
    hub.access(plan, Some(vec2(-h, z)), true, true, 0.016);
    hub.access(plan, Some(vec2(end, z)), false, true, 0.016);
    hub.access(plan, None, false, false, 0.016);
}

fn pristine(p: &ProcedurePlan) {
    assert!(!p.blade_selected && !p.proper_scalpel_charged && !p.insufficient);
    assert!(!p.bleeding_active && p.repair.is_none() && p.bleed_secs == 0.);
    assert_eq!(p.shortcuts, chart::Shortcuts::default());
    assert_eq!(p.closure.count(), 0);
    assert!(!p.dressing && !p.closure.armed && p.incision.progress == 0.);
}

#[test]
fn only_a_real_cut_reserves_the_fee_and_a_broke_clinic_can_always_cut() {
    assert_eq!((CHEAP.cost, PRECISION.cost), (0, 35));
    assert!(
        CHEAP.depth > PRECISION.depth
            && CHEAP.radius > PRECISION.radius
            && CHEAP.cut_speed > PRECISION.cut_speed
    );
    for balance in [0, PRECISION.cost - 1, PRECISION.cost] {
        let (mut game, mut work, mut hub) = access_case();
        hub.cash = balance;
        let before = work.career(&game).cash;
        work.take_tool(&mut game, PRECISION.id).unwrap();
        work.bench.release();
        assert_eq!(work.career(&game).cash, before);
        work.bring_tool(&mut game, PRECISION.id, true).unwrap();
        let p = &mut work.case.plan;
        let h = p.closure.site.profile.half.x;
        trace(&mut hub, p, 0., h);
        trace(&mut hub, p, 0., -h);
        assert_eq!(
            (p.incision.mark, p.incision.progress, hub.cash),
            (1., 0., balance)
        );
        assert!(!p.proper_scalpel_charged);
        trace(&mut hub, p, 0., 0.);
        let paid = balance >= PRECISION.cost;
        assert_eq!(p.insufficient, !paid);
        assert_eq!(p.incision.progress > 0., paid);
        assert_eq!(p.proper_scalpel_charged, paid);
        let remaining = balance - if paid { PRECISION.cost } else { 0 };
        assert_eq!(hub.cash, remaining);
        work.bring_tool(&mut game, CHEAP.id, true).unwrap();
        if paid {
            work.bring_tool(&mut game, PRECISION.id, true).unwrap();
        }
        let p = &mut work.case.plan;
        trace(&mut hub, p, 0., h);
        assert!(p.accessed && !p.insufficient);
        assert_eq!(hub.cash, remaining);
        assert_eq!(work.career(&game).cash, before);
    }
}

#[test]
fn vessel_contact_interrupts_access_until_the_last_repair_eyelet() {
    for (requested, expected) in [(0, 1), (1, 1), (2, 2), (3, 2)] {
        let (mut game, mut work, mut hub) = access_case();
        work.bring_tool(&mut game, CHEAP.id, true).unwrap();
        let p = &mut work.case.plan;
        let h = p.closure.site.profile.half.x;
        let spec = p.closure.site.profile.aorta.as_mut().unwrap();
        spec.aorta_repair_pairs = requested;
        let z = spec.center.z;
        trace(&mut hub, p, z, h);
        assert!(!p.bleeding_active && p.incision.mark == 1.);
        trace(&mut hub, p, z, h);
        assert!(p.bleeding_active && p.shortcuts.aorta_nicked && !p.shortcuts.aorta_repaired);
        assert_eq!(p.current().label, "AORTA NICK");
        assert!(p.patient_line().unwrap().contains("Fix that"));
        assert!(p.cutting() && p.stitching() && p.finish_seal().is_err());
        assert_eq!(p.stitches().site.profile.pairs, expected);
        let partial = p.incision.progress;
        assert!(partial > 0. && partial < 1.);
        trace(&mut hub, p, 0., h);
        assert_eq!(p.incision.progress, partial);
        let initial = p.loss.value;
        for _ in 0..30 {
            p.tick(0.1, None, 1, &mut vec![]);
        }
        assert!(p.loss.value > initial && !p.done() && p.grace_left() > 0.);
        assert!(p.loss.drops.iter().any(|d| d.settled));
        let needle = work.case.quick_tool().unwrap();
        work.bring_tool(&mut game, needle, true).unwrap();
        let p = &mut work.case.plan;
        assert!(p.stitches().armed);
        for i in 0..expected {
            assert!(p.bleeding_active);
            p.sew_pair(i);
        }
        assert!(!p.bleeding_active && p.shortcuts.aorta_repaired && p.calm > 0.);
        assert_eq!(p.closure.count(), 0);
        assert_eq!(p.shortcuts.aorta_note(), Some("Aorta nick — patched"));
        assert!(p.patient_line().unwrap().contains("finish it cleanly"));
        assert_eq!(p.incision.progress, partial);
        trace(&mut hub, p, 0., h);
        assert!(p.accessed && !p.bleeding_active);
    }
}

#[test]
fn unpatched_nick_times_out_to_one_aborted_invoice() {
    let (mut game, mut work, mut hub) = access_case();
    let p = &mut work.case.plan;
    p.choose_blade(CHEAP.id);
    let h = p.closure.site.profile.half.x;
    trace(&mut hub, p, 0., h);
    trace(&mut hub, p, cases::AORTA.center.z, h);
    let mut effects = vec![];
    while p.grace_left() > 1. {
        p.tick(0.1, None, 1, &mut effects);
    }
    assert!(!p.done() && p.bleeding_active && p.stability > 0.);
    for _ in 0..20 {
        p.tick(0.1, None, 1, &mut effects);
    }
    assert!(p.aborted() && !p.bleeding_active && !p.accessed);
    hub.settle(&mut work, &mut game);
    let bill = work.case.record.receipt.unwrap();
    assert!(bill.complaint && bill.risk >= ABORT_SUSPICION && bill.payout == 0);
    let once = work.career(&game).clone();
    hub.settle(&mut work, &mut game);
    assert_eq!(work.career(&game), &once);
    hub.arrive(&mut work, &mut game);
    assert!(hub.notice.contains("Aorta nick — aborted"));
    pristine(&work.case.plan);
}

#[test]
fn partial_seal_and_patch_are_scored_together_and_reset_on_retirement() {
    let (mut game, mut work, mut hub) = access_case();
    let cash = hub.cash;
    let p = &mut work.case.plan;
    let h = p.closure.site.profile.half.x;
    p.choose_blade(PRECISION.id);
    trace(&mut hub, p, 0., h);
    trace(&mut hub, p, cases::AORTA.center.z, h);
    assert!(p.bleeding_active && p.proper_scalpel_charged);
    p.sew_pair(0);
    trace(&mut hub, p, 0., h);
    assert!(p.accessed);
    p.finish();
    p.closure.site.profile.closure.shortcut_suspicion = 3;
    p.sew_pair(1);
    assert!(p.finish_seal().is_err());
    p.sew_pair(4);
    p.finish_seal().unwrap();
    p.finish();
    p.finish();
    let quote = chart::Invoice {
        shortcuts: Default::default(),
        payout: 100,
        supplies: 0,
        risk: 0,
        complaint: false,
    };
    let scored = score_operation(quote, p);
    assert_eq!(
        scored.payout,
        100 - chart::EARLY_CLOSE_DEDUCTION - PATCH_DEDUCTION
    );
    assert_eq!(
        (scored.supplies, scored.risk),
        (PRECISION.cost, 3 + PATCH_SUSPICION)
    );
    let heat = hub.suspicion;
    hub.settle(&mut work, &mut game);
    hub.settle(&mut work, &mut game);
    let bill = work.case.record.receipt.unwrap();
    assert_eq!(
        (hub.cash, hub.suspicion),
        (cash + bill.net(), heat + bill.risk)
    );
    hub.arrive(&mut work, &mut game);
    assert!(
        hub.notice.contains("2/5 pairs — optimistic")
            && hub.notice.contains("Aorta nick — patched")
    );
    pristine(&work.case.plan);
    hub.visit(Target::Next, &mut work);
    pristine(&work.case.plan);
}

#[test]
fn hub_return_preserves_the_chart_and_new_sessions_drop_the_whole_attempt() {
    for new_session in [false, true] {
        let (mut game, mut work, mut hub) = access_case();
        let seed = work.case.record.seed;
        let balance = hub.cash;
        let p = &mut work.case.plan;
        p.choose_blade(PRECISION.id);
        let h = p.closure.site.profile.half.x;
        trace(&mut hub, p, 0., h);
        trace(&mut hub, p, cases::AORTA.center.z, h);
        assert!(p.bleeding_active && p.proper_scalpel_charged);
        if new_session {
            work.session = None;
            work.enter(&game);
        } else {
            hub.arrive(&mut work, &mut game);
            assert_eq!(work.case.record.seed, seed);
            assert!(work.case.exam.submitted);
            assert_eq!(hub.cash, balance);
        }
        pristine(&work.case.plan);
    }
}
