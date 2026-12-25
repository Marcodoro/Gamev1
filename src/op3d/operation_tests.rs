//! Exercise the real tray, field, admission and invoice paths together.
use super::super::procedure::ProcedurePlan;
use super::super::tools::{CHEAP, PRECISION};
use super::{tests::clinic, *};

fn access_case() -> (Game, Workspace, ClinicState) {
    let (game, mut work, mut hub) = clinic();
    let seat = hub
        .queue
        .iter()
        .flatten()
        .find(|e| !e.def.site().profile.hazards.is_empty())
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
    plan.use_field(Some(vec2(-h, z)), true, true, 0.016, hub.cash);
    plan.use_field(Some(vec2(end, z)), false, true, 0.016, hub.cash);
    plan.use_field(None, false, false, 0.016, hub.cash);
}

fn pristine(p: &ProcedurePlan) {
    assert!(!p.blade_selected && p.blade_fee() == 0 && !p.insufficient);
    assert!(p.active_interrupt.is_none() && p.summary.complications.is_empty());
    assert_eq!(p.summary.shortcuts, chart::Shortcuts::default());
    assert_eq!(p.summary.cut.travel, 0.);
    assert!(p.summary.used.is_empty());
    assert_eq!(p.summary.suture_pairs, 0);
    assert_eq!(p.closure.count(), 0);
    assert!(!p.dressing && !p.closure.armed && p.incision.progress == 0.);
}

#[test]
fn only_a_real_cut_reserves_the_fee_and_a_broke_clinic_can_always_cut() {
    assert_eq!((CHEAP.use_cost, PRECISION.use_cost), (0, 35));
    assert!(
        CHEAP.cut_depth > PRECISION.cut_depth
            && CHEAP.cut_width > PRECISION.cut_width
            && CHEAP.cut_speed > PRECISION.cut_speed
    );
    for balance in [0, PRECISION.use_cost - 1, PRECISION.use_cost] {
        let (mut game, mut work, mut hub) = access_case();
        hub.cash = balance;
        let before = work.career(&game).cash;
        work.take_tool(&mut game, PRECISION.tool).unwrap();
        work.bench.release();
        assert_eq!(work.career(&game).cash, before);
        work.bring_tool(&mut game, PRECISION.tool, true).unwrap();
        let p = &mut work.case.plan;
        let h = p.closure.site.profile.half.x;
        trace(&mut hub, p, 0., h);
        trace(&mut hub, p, 0., -h);
        assert_eq!(
            (p.incision.mark, p.incision.progress, hub.cash),
            (1., 0., balance)
        );
        assert!(p.blade_fee() == 0);
        trace(&mut hub, p, 0., -0.022);
        let paid = balance >= PRECISION.use_cost;
        assert_eq!(p.insufficient, !paid);
        assert_eq!(p.incision.progress > 0., paid);
        assert_eq!(p.blade_fee() == PRECISION.use_cost, paid);
        let remaining = balance - if paid { PRECISION.use_cost } else { 0 };
        assert_eq!(hub.cash - p.blade_fee(), remaining);
        work.bring_tool(&mut game, CHEAP.tool, true).unwrap();
        if paid {
            work.bring_tool(&mut game, PRECISION.tool, true).unwrap();
        }
        let p = &mut work.case.plan;
        trace(&mut hub, p, 0., h);
        assert!(p.accessed && !p.insufficient);
        assert_eq!(hub.cash - p.blade_fee(), remaining);
        assert_eq!(work.career(&game).cash, before);
    }
}

#[test]
fn each_character_settles_one_base_fee_and_one_signed_response() {
    // All values below are independent of the registry implementation.
    for (name, shortcut, cooling, bonus, gross) in [
        ("dockhand", 0, 0, 0, 200),
        ("fixer_suit", 0, 0, 1, 250),
        ("connected_local", 2, -1, 1, 200),
        ("litigious_vip", 2, -1, 1, 270),
        ("cheapskate_cab", 0, 0, 0, 170),
        ("med_student", 1, 0, 1, 190),
    ] {
        let person = patients::PATIENTS.iter().find(|p| p.id == name).unwrap();
        let words = &person.dialogue;
        for (pairs, start, sloppy) in [
            (2, 8, false),
            (5, 8, false),
            (5, 0, false),
            (5, 8, true),
            (2, 8, true),
        ] {
            let (game, mut work, mut hub) = clinic();
            let seat = hub
                .queue
                .iter()
                .flatten()
                .find(|e| e.def.visibility == cases::CaseVisibility::Surface)
                .unwrap()
                .seat;
            hub.visit(Target::Seat(seat), &mut work);
            let case = &mut work.case;
            case.record.character = person;
            case.exam.zone = case.zone();
            case.exam.kind = case.record.true_kind;
            case.submit();
            let p = &mut case.plan;
            while !p.suturing() {
                p.finish();
            }
            for i in 0..pairs {
                p.sew_pair(i);
            }
            p.finish_seal().unwrap();
            if sloppy {
                p.summary.cut.mistakes = 2;
            }
            while !p.done() {
                p.finish();
            }
            let early = pairs < 5;
            let response = if sloppy {
                words.report_reaction_complication
            } else if early {
                words.report_reaction_shortcut
            } else {
                words.report_reaction_clean
            };
            assert_eq!(words.report(&p.summary), response);
            let c = work.preview.as_mut().unwrap();
            c.heat = start;
            // Administrative discounts on generic risk cannot erase the tell.
            c.care = false;
            let fees = chart::Fees {
                base: 200,
                ..case.fees(&game, c)
            };
            let before = c.clone();
            let preview = case.report(fees).0;
            assert_eq!(*c, before);
            assert!(resolve_procedure_outcome(case, c, fees));
            let bill = case.record.receipt.unwrap();
            assert_eq!(bill, preview);
            let delta = if early {
                shortcut
            } else if !sloppy {
                cooling
            } else {
                0
            } + if sloppy { bonus } else { 0 };
            assert_eq!(bill.lines.patient_delta, delta, "{name}/{pairs}");
            assert_eq!(
                bill.payout,
                gross
                    - if early {
                        chart::EARLY_CLOSE_DEDUCTION
                    } else {
                        0
                    },
                "{name}"
            );
            assert_eq!(c.cash, before.cash + bill.net());
            assert_eq!(
                c.heat,
                (start + delta).clamp(0, crate::economy::SHUTDOWN_SUSPICION_LIMIT),
                "{name}/{pairs}"
            );
            assert_eq!(c.daily.daily_suspicion_delta, c.heat - start);
            assert_eq!(c.daily.daily_cash_delta, bill.net());
            let posted = c.clone();
            assert!(!resolve_procedure_outcome(case, c, fees));
            assert_eq!(*c, posted);
        }
    }
}

#[test]
fn returning_without_a_blade_clears_the_external_snag_but_keeps_the_person() {
    let (mut game, mut work, mut hub) = clinic();
    let seat = hub
        .queue
        .iter()
        .flatten()
        .find(|e| e.def.visibility == cases::CaseVisibility::ExternalVisible)
        .unwrap()
        .seat;
    hub.visit(Target::Seat(seat), &mut work);
    work.case.spot();
    work.case.submit();
    let person = work.case.record.character;
    work.case.plan.summary.extraction.snags = 1;
    assert!(!work.case.plan.blade_selected && !work.case.plan.closure.armed);
    assert_eq!(
        person.dialogue.report(&work.case.plan.summary),
        person.dialogue.report_reaction_complication
    );
    hub.arrive(&mut work, &mut game);
    assert_eq!(work.case.record.character.id, person.id);
    assert!(!work.case.plan.summary.incident());
    assert!(work.case.record.receipt.is_none());
    assert_eq!(hub.day.patients_completed_today, 0);
}

#[test]
fn chair_chart_and_attempt_have_separate_lifetimes() {
    for seed in 0..24 {
        let (mut game, mut work, _) = clinic();
        let mut hub = ClinicState::default();
        work.case = cases::Case::first(seed);
        hub.arrive(&mut work, &mut game);
        let mut previous = None;
        for visit in 0..PATIENTS_PER_DAY {
            let seats = hub.queue.map(Option::unwrap);
            for (i, e) in seats.iter().enumerate() {
                assert!(
                    seats[..i]
                        .iter()
                        .all(|other| other.character.id != e.character.id)
                );
                assert_ne!(previous, Some(e.character.id));
            }
            // Also exercise manual selection of a freshly refilled seat.
            let entry = if seed % 2 == 0 {
                hub.next().unwrap()
            } else {
                seats[seed as usize % seats.len()]
            };
            hub.visit(Target::Seat(entry.seat), &mut work);
            assert_eq!(work.case.record.character.id, entry.character.id);
            previous = Some(entry.character.id);
            if visit == 0 {
                work.case.plan.blade_selected = true;
                work.case.plan.summary.cut.mistakes = 1;
                hub.arrive(&mut work, &mut game);
                assert!(!work.case.plan.summary.incident());
                assert_eq!(work.case.record.character.id, entry.character.id);
            }
            work.case.exam.zone = work.case.zone();
            work.case.exam.located = true;
            work.case.submit();
            while !work.case.done() {
                work.case.plan.finish();
            }
            hub.settle(&mut work, &mut game);
            hub.arrive(&mut work, &mut game);
            assert!(hub.active_patient.is_none());
        }
        hub.start_day(&mut work, &mut game);
        assert!(hub.active_patient.is_none());
        assert!(work.case.record.receipt.is_none() && !work.case.plan.summary.incident());
        let next = hub.next().unwrap();
        assert_eq!(work.case.record.character.id, next.character.id);
        hub.visit(Target::Next, &mut work);
        let replacement = cases::cycle_seed(next.seed);
        let new_profile = hub.replace_unsigned(replacement);
        assert_ne!(new_profile.id, next.character.id);
        assert_eq!(hub.active_patient.unwrap().character.id, new_profile.id);
        work.session = None;
        work.enter(&game);
        hub.arrive(&mut work, &mut game);
        assert!(hub.active_patient.is_none());
        assert_eq!(hub.day.day_number, 1);
        assert_eq!(hub.day.totals, Default::default());
        assert_eq!(
            work.case.record.character.id,
            hub.next().unwrap().character.id
        );
    }
}

#[test]
fn missed_ink_and_repaired_nick_have_distinct_voices_and_one_incident_bonus() {
    for person in patients::PATIENTS {
        let (_, mut work, mut hub) = access_case();
        let p = &mut work.case.plan;
        let script = &person.dialogue;
        assert_ne!(
            script.complication_barks.vessel,
            script.complication_barks.messy
        );
        let h = p.spec.anatomy.half.x;
        let vessel = p.spec.anatomy.hazards[0].center.z;
        trace(&mut hub, p, 0., h);
        p.choose_blade(CHEAP.tool);
        trace(&mut hub, p, -vessel, -h * 0.4);
        assert_eq!(
            p.patient_line(script),
            Some(script.complication_barks.messy)
        );
        trace(&mut hub, p, vessel, h);
        assert!(p.interrupted());
        assert_eq!(
            p.patient_line(script),
            Some(script.complication_barks.vessel)
        );
        p.sew_pair(0);
        assert!(!p.interrupted());
        assert_eq!(
            script.report(&p.summary),
            script.report_reaction_complication
        );
        assert_eq!(
            person.behavior.suspicion(&p.summary, true),
            person.behavior.complication_suspicion_bonus
        );
        work.case.restart_operation();
        assert!(work.case.plan.patient_line(script).is_none());
    }
}

#[test]
fn signed_invoices_drive_the_day_once_and_only_start_day_opens_a_new_queue() {
    let (mut game, mut work, mut hub) = access_case();
    let initial = work.career(&game).clone();
    let mut previous_seed = 0;
    for patient in 1..=PATIENTS_PER_DAY {
        if patient == 1 {
            let p = &mut work.case.plan;
            p.choose_blade(CHEAP.tool);
            let h = p.spec.anatomy.half.x;
            let z = p.spec.anatomy.hazards[0].center.z;
            trace(&mut hub, p, z, h);
            trace(&mut hub, p, z, h);
            assert!(p.interrupted());
            p.sew_pair(0);
            trace(&mut hub, p, 0., h);
            p.finish();
            for pair in 0..p.closure.site.profile.minimum() {
                p.sew_pair(pair);
            }
            p.finish_seal().unwrap();
        } else {
            hub.visit(Target::Next, &mut work);
            work.case.exam.zone = work.case.zone();
            work.case.exam.located = true;
            work.case.submit();
        }
        while !work.case.done() {
            work.case.plan.finish();
        }
        previous_seed = work.case.record.seed;
        let quote = work.case.fees(&game, work.career(&game));
        let _ = work.case.report(quote);
        assert_eq!(hub.day.patients_completed_today, patient - 1);
        work.test_cash = Some(500);
        hub.settle(&mut work, &mut game);
        assert!(work.case.record.receipt.is_none());
        work.test_cash = None;
        hub.settle(&mut work, &mut game);
        let once = hub.day;
        hub.settle(&mut work, &mut game);
        assert_eq!(hub.day, once);
        let c = work.career(&game);
        assert_eq!(once.patients_completed_today, patient);
        assert_eq!(once.totals.daily_cash_delta, c.cash - initial.cash);
        assert_eq!(once.totals.daily_suspicion_delta, c.heat - initial.heat);
        assert_eq!(once.totals.daily_shortcuts_taken, 1);
        assert_eq!(once.totals.daily_complications_count, 1);
        assert_eq!(hub.day_complete(), patient == PATIENTS_PER_DAY);
        hub.arrive(&mut work, &mut game);
    }
    assert!(hub.day_complete() && hub.visit(Target::Next, &mut work).is_none());
    assert_eq!(work.career(&game).day, 1);
    hub.start_day(&mut work, &mut game);
    assert_eq!(
        (hub.day.day_number, hub.day.patients_completed_today),
        (2, 0)
    );
    assert_ne!(work.case.record.seed, previous_seed);
    assert_eq!(hub.day.totals, Default::default());
    assert!(hub.queue.iter().all(Option::is_some) && hub.active_patient.is_none());
    pristine(&work.case.plan);
    hub.start_day(&mut work, &mut game);
    assert_eq!(hub.day.day_number, 2);
    work.session = None;
    work.enter(&game);
    hub.arrive(&mut work, &mut game);
    assert_eq!(hub.day.day_number, 1);
    assert_eq!(hub.day.patients_completed_today, 0);
    assert_eq!(hub.day.totals, Default::default());
}

#[test]
fn film_landmarks_match_the_seated_prop_and_rapier_plane() {
    use super::super::{displays::film_point, fx::seated_pose};
    for def in cases::REGISTRY
        .iter()
        .filter(|d| !d.site().profile.hazards.is_empty())
    {
        for seed in 0..16 {
            let c = cases::Case::from_def(seed, def, def.site().regions[0]);
            let p = &c.plan;
            let a = &p.spec.anatomy;
            let film_min = film_point(a, -a.half);
            let film_size = film_point(a, a.half) - film_min;
            let seated = seated_pose(p, false).translation.xz();
            assert!(a.to_socket(a.target_zone.center).distance(seated) < 1e-6);
            let check = |local: Vec2, socket: Vec2| {
                let projected = (film_point(a, local) - film_min) / film_size;
                let physical = p.closure.site.plane(socket);
                assert!(local.distance(physical) < 1e-6);
                assert!(projected.distance(a.normalized(physical)) < 1e-5);
            };
            check(a.target_zone.center, seated);
            for local in a.landmarks {
                check(local, a.to_socket(local));
            }
            for hazard in &a.hazards {
                let local = hazard.center.xz();
                check(local, a.to_socket(local));
                let mut field = super::super::field::Field::new(&a.hazards);
                let reach = Vec2::X * a.half.x;
                let hit = field
                    .sweep(CHEAP, local - reach, local + reach, 0.016)
                    .unwrap();
                assert_eq!(hit.contact.unwrap().0, hazard.id);
            }
        }
    }
}

#[test]
fn unrailed_vertical_miss_marks_the_real_skin_then_can_be_extended() {
    let (_, mut work, _) = access_case();
    let p = &mut work.case.plan;
    let drag = |p: &mut ProcedurePlan, from: Vec2, to: Vec2| {
        p.use_field(Some(from), true, true, 0.016, 0);
        p.use_field(Some(to), false, true, 0.016, 0);
        p.use_field(None, false, false, 0.016, 0);
    };
    let end = Vec2::Y * 0.012;
    let mark = vec2(-0.032, 0.);
    drag(p, mark, mark + Vec2::Y * 0.003);
    assert!(p.incision.drawing());
    p.clear_mark();
    drag(p, mark - end, mark + end);
    assert!(
        p.incision
            .pigment(p.spec.anatomy.normalized(mark))
            .is_some()
    );
    p.clear_mark();
    assert!(
        p.incision.drawing()
            && p.incision
                .pigment(p.spec.anatomy.normalized(mark))
                .is_none()
    );
    drag(p, mark + end, mark - end);
    assert!(!p.incision.drawing());
    p.choose_blade(CHEAP.tool);
    let miss = -mark;
    drag(p, miss - end, miss + end);
    assert!(p.cutting() && !p.interrupted() && !p.accessed);
    assert!(
        p.summary.cut.trauma > 0. && p.summary.cut.mistakes > 0 && p.summary.cut.deviation() > 0.99
    );
    assert!(
        p.incision
            .pigment(p.spec.anatomy.normalized(miss))
            .is_some()
    );
    let mistakes = p.summary.cut.mistakes;
    p.clear_mark();
    assert_eq!(p.summary.cut.mistakes, mistakes);
    assert!(!p.incision.drawing());
    let target = p.spec.anatomy.target_zone.center;
    let safe = Vec2::Y * -p.spec.anatomy.hazards[0].center.z.signum();
    drag(p, target + safe * 0.012, target);
    assert!(p.accessed && !p.interrupted());
    assert_eq!(p.summary.fees, 0);
    assert!(p.summary.cut.travel > 0.03);
}

#[test]
fn registry_links_rust_and_clean_models_to_the_right_handles() {
    use super::super::tools::{SCALPELS, ToolVisualStyle};
    for (spec, id, style) in [
        (CHEAP, "cheap_rusty_scalpel", ToolVisualStyle::Rusty),
        (PRECISION, "proper_scalpel", ToolVisualStyle::CleanSurgical),
    ] {
        let linked = spec.tool.scalpel().unwrap();
        assert_eq!((linked.id, linked.visual_style), (id, style));
        assert_eq!(SCALPELS.iter().filter(|s| s.id == id).count(), 1);
    }
    assert_ne!(CHEAP.dock_x, PRECISION.dock_x);
}

#[test]
fn vessel_contact_interrupts_access_until_the_last_repair_eyelet() {
    for (requested, expected) in [(0, 1), (1, 1), (2, 2), (3, 2)] {
        let (mut game, mut work, mut hub) = access_case();
        work.bring_tool(&mut game, CHEAP.tool, true).unwrap();
        let p = &mut work.case.plan;
        let h = p.closure.site.profile.half.x;
        let spec = &mut p.spec.anatomy.hazards[0];
        let cases::HazardKind::MajorVessel {
            repair_pairs_required,
            ..
        } = &mut spec.kind;
        *repair_pairs_required = requested;
        let z = spec.center.z;
        trace(&mut hub, p, z, h);
        assert!(!p.interrupted() && p.incision.mark == 1.);
        trace(&mut hub, p, z, h);
        assert!(p.interrupted() && p.summary.complications[0].state == ComplicationState::Active);
        assert_eq!(p.current().label, p.spec.anatomy.hazards[0].label);
        let script = &work.case.record.character.dialogue;
        assert_eq!(
            p.patient_line(script),
            Some(script.complication_barks.vessel)
        );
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
            assert!(p.interrupted());
            p.sew_pair(i);
        }
        assert!(
            !p.interrupted()
                && p.summary.complications[0].state == ComplicationState::Repaired
                && p.calm > 0.
        );
        assert_eq!(p.closure.count(), 0);
        assert_eq!(p.summary.complications[0].hazard.id, cases::AORTA.id);
        assert!(
            p.patient_line(script)
                .unwrap()
                .contains("finish it cleanly")
        );
        assert_eq!(p.incision.progress, partial);
        trace(&mut hub, p, 0., h);
        assert!(p.accessed && !p.interrupted());
    }
}

#[test]
fn unpatched_nick_times_out_to_one_aborted_invoice() {
    let (mut game, mut work, mut hub) = access_case();
    let p = &mut work.case.plan;
    p.choose_blade(CHEAP.tool);
    let h = p.closure.site.profile.half.x;
    trace(&mut hub, p, 0., h);
    let z = p.spec.anatomy.hazards[0].center.z;
    trace(&mut hub, p, z, h);
    let mut effects = vec![];
    assert!(p.interrupted());
    for _ in 0..((p.grace_left() - 1.) / 0.1) as usize {
        p.tick(0.1, None, 1, &mut effects);
    }
    assert!(!p.done() && p.interrupted() && p.stability > 0.);
    for _ in 0..20 {
        p.tick(0.1, None, 1, &mut effects);
    }
    assert!(p.aborted() && !p.interrupted() && !p.accessed);
    hub.settle(&mut work, &mut game);
    let bill = work.case.record.receipt.unwrap();
    assert!(bill.complaint && bill.risk >= ABORT_SUSPICION && bill.payout == 0);
    let once = work.career(&game).clone();
    hub.settle(&mut work, &mut game);
    assert_eq!(work.career(&game), &once);
    hub.arrive(&mut work, &mut game);
    assert!(hub.notice.to_uppercase().contains("NICK — ABORTED"));
    pristine(&work.case.plan);
}

#[test]
fn partial_seal_and_patch_are_scored_together_and_reset_on_retirement() {
    let (mut game, mut work, mut hub) = access_case();
    let cash = hub.cash;
    let p = &mut work.case.plan;
    let h = p.closure.site.profile.half.x;
    p.choose_blade(PRECISION.tool);
    trace(&mut hub, p, 0., h);
    let z = p.spec.anatomy.hazards[0].center.z;
    trace(&mut hub, p, z, h);
    assert!(p.interrupted() && p.blade_fee() == PRECISION.use_cost);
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
        lines: Default::default(),
        shortcuts: Default::default(),
        payout: 100,
        supplies: 0,
        risk: 0,
        complaint: false,
    };
    assert_eq!(p.summary.suture_pairs, 3, "one repair plus two Seal pairs");
    let scored = score_procedure(quote, &p.summary);
    assert_eq!(
        scored.payout,
        100 - chart::EARLY_CLOSE_DEDUCTION - PATCH_DEDUCTION - scored.lines.trauma
    );
    assert_eq!(
        (scored.supplies, scored.risk),
        (
            PRECISION.use_cost + 3 * crate::economy::SUTURE_COST_PER_PAIR,
            3 + PATCH_SUSPICION + (scored.lines.trauma + TRAUMA_PER_RISK - 1) / TRAUMA_PER_RISK
        )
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
            && hub.notice.to_uppercase().contains("NICK — PATCHED")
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
        p.choose_blade(PRECISION.tool);
        let h = p.closure.site.profile.half.x;
        trace(&mut hub, p, 0., h);
        let z = p.spec.anatomy.hazards[0].center.z;
        trace(&mut hub, p, z, h);
        assert!(p.interrupted() && p.blade_fee() == PRECISION.use_cost);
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

#[test]
fn seal_profit_includes_real_thread_on_every_active_case_even_after_discount() {
    use crate::economy::{SUTURE_COST_PER_PAIR, UPGRADES};
    let (game, work, _) = clinic();
    for discounted in [false, true] {
        let mut opening = work.career(&game).clone();
        if discounted {
            opening.cash = 1000;
            opening.cases = PATIENTS_PER_DAY as i32;
            opening.close_clinic_day();
            assert!(
                opening.buy_upgrade(UPGRADES.iter().find(|u| u.id == "bulk_sutures").unwrap().id)
            );
            opening.next_day();
            opening.assigned = true;
        }
        let unit = if discounted { 5 } else { SUTURE_COST_PER_PAIR };
        assert!(3 * unit > chart::EARLY_CLOSE_DEDUCTION);
        for def in cases::REGISTRY.iter().filter(|d| {
            d.steps
                .iter()
                .any(|s| s.kind == super::super::procedure::Action::Seal)
        }) {
            for person in patients::PATIENTS {
                let net = [2, 5].map(|count| {
                    let mut case = cases::Case::from_def(81, def, def.site().regions[0]);
                    case.record.character = person;
                    case.exam.zone = case.zone();
                    case.exam.located = true;
                    case.submit();
                    let p = &mut case.plan;
                    while !p.suturing() {
                        assert!(!p.done());
                        p.finish();
                    }
                    for pair in 0..count {
                        p.sew_pair(pair);
                    }
                    p.finish_seal().unwrap();
                    while !p.done() {
                        p.finish();
                    }
                    assert_eq!(p.summary.suture_pairs, count as u32);
                    let mut c = opening.clone();
                    let fees = case.fees(&game, &c);
                    assert_eq!(fees.base, def.base_payout + c.rank_pay());
                    assert!(resolve_procedure_outcome(&mut case, &mut c, fees));
                    let bill = case.record.receipt.unwrap();
                    assert_eq!(bill.lines.sutures, count as i32 * unit);
                    assert_eq!(c.survival.ledger.sutures, bill.lines.sutures);
                    assert_eq!(c.survival.ledger.tools, case.record.decisions.path.cost());
                    assert_eq!(c.daily.daily_cash_delta, bill.net());
                    let once = c.clone();
                    assert!(!resolve_procedure_outcome(&mut case, &mut c, fees));
                    assert_eq!(once, c);
                    c.cash - opening.cash
                });
                assert_eq!(net[0] - net[1], 3 * unit - chart::EARLY_CLOSE_DEDUCTION);
            }
        }
    }
}

#[test]
fn shutdown_stops_admissions_and_new_game_replaces_the_whole_run() {
    use crate::economy::{SHUTDOWN_SUSPICION_LIMIT, Shutdown, UPGRADES};
    let (mut game, mut work, mut hub) = clinic();
    work.new_clinic(&mut game);
    assert!(work.preview.is_none() && !game.c.needs_refill());
    game.c.cases = PATIENTS_PER_DAY as i32;
    game.c.cash = 1000;
    game.c.close_clinic_day();
    hub.arrive(&mut work, &mut game);
    assert!(hub.buy(UPGRADES[0].id, &mut work, &mut game));
    assert!(!hub.buy(UPGRADES[0].id, &mut work, &mut game));
    assert_eq!(game.checkpoint.as_ref(), Some(&game.c));
    hub.start_day(&mut work, &mut game);
    assert_eq!(game.c.survival.owned_upgrades.count(), 1);
    assert_eq!(game.c.survival.ledger, Default::default());
    game.c.survival.arrears = 18;
    game.c.survival.rent_overdue_warnings = 1;
    game.c.heat = SHUTDOWN_SUSPICION_LIMIT - 1;
    hub.visit(Target::Next, &mut work);
    work.case.exam.decisions.path = chart::Path::Cheap;
    work.case.exam.zone = work.case.zone();
    work.case.submit();
    while !work.case.done() {
        work.case.plan.finish();
    }
    hub.settle(&mut work, &mut game);
    assert_eq!(hub.day.survival.shutdown, Some(Shutdown::LicenseRevoked));
    assert!(hub.visit(Target::Next, &mut work).is_none());
    assert_eq!(game.c.cases, 1);
    assert_eq!(game.checkpoint.as_ref(), Some(&game.c));
    hub.start_day(&mut work, &mut game);
    assert_eq!(
        (game.c.day, game.c.cases, game.c.heat, game.c.cash),
        (1, 0, 0, crate::career::Career::new(false).cash)
    );
    assert_eq!(game.c.daily, Default::default());
    assert_eq!(
        game.c.survival,
        crate::economy::Survival {
            active: true,
            ..default()
        }
    );
    assert_eq!(game.checkpoint.as_ref(), Some(&game.c));
    assert!(hub.active_patient.is_none() && hub.queue.iter().all(Option::is_some));
    pristine(&work.case.plan);
}

#[test]
fn physical_kit_and_lamp_reduce_loss_and_trauma_without_guiding_the_blade() {
    let (mut game, mut work, mut hub) = access_case();
    let mut run = |upgraded: bool| {
        work.case.restart_operation();
        while !work.case.plan.cutting() {
            assert!(!work.case.done());
            work.case.plan.finish();
        }
        let p = &mut work.case.plan;
        if upgraded {
            let c = &mut game.c;
            c.begin_survival();
            c.cash = 1000;
            c.cases = PATIENTS_PER_DAY as i32;
            c.close_clinic_day();
            assert!(c.buy_upgrade("coagulant_tray") && c.buy_upgrade("precision_lamp"));
            p.summary.modifiers = c.survival.owned_upgrades.modifiers();
        }
        p.choose_blade(CHEAP.tool);
        let h = p.spec.anatomy.half.x;
        let z = p.spec.anatomy.hazards[0].center.z;
        trace(&mut hub, p, 0., h);
        trace(&mut hub, p, z, h);
        assert!(p.interrupted());
        let loss = p.loss.value;
        p.tick(0.1, None, 0, &mut Vec::new());
        (
            p.summary.cut.trauma,
            p.summary.cut.travel,
            p.loss.value - loss,
        )
    };
    let normal = run(false);
    let kit = run(true);
    assert!(normal.0 > 0. && normal.2 > 0.);
    assert_eq!(normal.1, kit.1);
    assert!((kit.0 - normal.0 * 0.75).abs() < 0.001);
    assert!((kit.2 - normal.2 * 0.65).abs() < 0.001);
}

#[test]
fn shredder_offsets_one_incident_point_without_erasing_other_fees_or_clean_cooling() {
    let (game, work, _) = clinic();
    let mut wallet = work.career(&game).clone();
    wallet.cash = 500;
    wallet.cases = PATIENTS_PER_DAY as i32;
    wallet.close_clinic_day();
    assert!(wallet.buy_upgrade("shredder_retainer"));
    wallet.next_day();
    wallet.assigned = true;
    wallet.heat = 3;
    let profile = patients::PATIENTS
        .iter()
        .find(|p| p.id == "connected_local")
        .unwrap();
    let def = cases::REGISTRY
        .iter()
        .find(|d| d.visibility == cases::CaseVisibility::Surface)
        .unwrap();
    for (count, messy, expected) in [(2, false, 1), (2, true, 2), (5, true, 0), (5, false, -1)] {
        let mut c = wallet.clone();
        let mut case = cases::Case::from_def(91, def, def.site().regions[0]);
        case.record.character = profile;
        case.exam.zone = case.zone();
        case.submit();
        let p = &mut case.plan;
        while !p.suturing() {
            assert!(!p.done());
            p.finish();
        }
        for pair in 0..count {
            p.sew_pair(pair);
        }
        p.finish_seal().unwrap();
        p.summary.cut.mistakes = u16::from(messy);
        while !p.done() {
            p.finish();
        }
        let fees = case.fees(&game, &c);
        assert!(resolve_procedure_outcome(&mut case, &mut c, fees));
        assert_eq!(c.heat - wallet.heat, expected);
    }
}
