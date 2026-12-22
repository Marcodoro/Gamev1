//! Seeded intake and the single invoice shared by the clipboard and discharge.
use crate::{career::Career, game::Game};
use super::{exam::{self, Kind}, patient::Dice};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct PatientChart {
    pub id: u32,
    pub age: i32,
    pub insurance: &'static str,
    pub vip: bool,
    pub answers: [&'static str; 2],
    pub severity: i32,
    pub jitter: i32,
    gullible: bool,
    roll: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_and_outcomes_are_reproducible_and_age_gated() {
        let fees = Fees { base: 92, extras: [(22,12),(60,32),(112,46)] };
        let mut accepted = 0;
        for seed in 0..256 {
            let chart = PatientChart::new(seed);
            assert_eq!(chart,PatientChart::new(seed));
            assert_ne!(chart,PatientChart::new(seed+1));
            assert!((19..=84).contains(&chart.age));
            let mut d = Decisions { over_60_joint: true, ..Default::default() };
            let quote = d.quote(chart,fees);
            assert_eq!(quote.net(),68+112*i32::from(chart.age>=60));
            assert_eq!(quote.risk,46*i32::from(chart.age>=60));
            let missed = d.outcome(chart,fees,false);
            assert!(missed.complaint && missed.net()==quote.net()-46 && missed.risk==quote.risk+14);
            d.path = Path::Placebo;
            let bill = d.outcome(chart,fees,true);
            if bill.complaint {
                assert_eq!((bill.net(),bill.risk),(-1,quote.risk+40));
            } else {
                assert_eq!(bill.net(),quote.payout-1);
                accepted += 1;
            }
        }
        assert!((40..220).contains(&accepted));
    }
}

impl PatientChart {
    pub fn new(seed: u64) -> Self {
        let mut dice = Dice(seed ^ 0x640a_7722_91c2_ff01);
        let id = dice.next() % 900000 + 100000;
        let age = 19 + (dice.next() % 66) as i32;
        let insurance = match dice.next() % 10 {
            0..=4 => "PUBLIC", 5..=7 => "PRIVATE", _ => "SELF-PAY",
        };
        let vip = dice.next() % 7 == 0;
        let severity = 1 + (dice.next() % 3) as i32;
        let gullible = dice.next() % 5 < 2;
        let (kind,zone) = exam::truth(seed);
        let symptom = match kind {
            Kind::Align => ["MY CUFF CLICKS.", "IT CLICKS WHEN I SHRUG.", "I RATTLE WHEN I TURN."],
            Kind::Seam => ["MY SLEEVE CATCHES.", "ONE STRAP KEEPS SLIPPING.", "MY BELT WILL NOT HOLD."],
            Kind::Scan => ["MY WATCH TICKS TWICE.", "I HEAR EACH SHRUG TWICE.", "MY SHIRT HUMS."],
            Kind::Heat => ["MY CUFF DRIES FIRST.", "ONE STRAP FEELS WARM.", "I MELT NAME TAGS."],
        }[zone as usize];
        let history = match (gullible, severity) {
            (true,1) => "A STICKER USUALLY DOES IT.",
            (true,2) => "I TRUST THE PACKAGING.",
            (true,_) => "EVEN THE STICKER WORE OFF.",
            (false,1) => "BARELY NOTICE IT AT WORK.",
            (false,2) => "I KEPT THE LAST RECEIPT.",
            (false,_) => "THIRD VISIT. I TOOK NOTES.",
        };
        Self { id, age, insurance, vip, severity, gullible, answers: [symptom,history],
            jitter: 1 + (dice.next()%4) as i32, roll: (dice.next()%100) as i32 }
    }

    pub fn acceptance(self) -> i32 {
        15 + i32::from(self.gullible)*45 + (3-self.severity)*17
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Path { #[default] Proper, Cheap, Placebo }

impl Path {
    pub const ALL: [Self; 3] = [Self::Proper, Self::Cheap, Self::Placebo];
    pub fn cost(self) -> i32 { [24,6,1][self as usize] }
    pub fn risk(self) -> i32 { [0,9,16][self as usize] }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Decisions {
    pub path: Path,
    pub extra_scan: bool,
    pub reha_referral: bool,
    pub over_60_joint: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Fees {
    pub base: i32,
    pub extras: [(i32,i32); 3],
}

impl Fees {
    pub fn new(game: &Game, c: &Career, chart: PatientChart) -> Self {
        let (_, reha, risk) = game.rehab();
        let scan = 22 + 16*i32::from(chart.insurance != "SELF-PAY") + 16*i32::from(chart.vip);
        Self { base: game.base_fee(c.cases.min(2)) + c.rank_pay(),
            extras: [(scan,12),(reha,risk),(112,46)] }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Invoice {
    pub payout: i32,
    pub supplies: i32,
    pub risk: i32,
    pub complaint: bool,
}

impl Decisions {
    pub fn quote(self, chart: PatientChart, fees: Fees) -> Invoice {
        let mut bill = Invoice { payout: fees.base, supplies: self.path.cost(),
            risk: self.path.risk(), complaint: false };
        let flags = [self.extra_scan, self.reha_referral, self.over_60_joint && chart.age >= 60];
        for (on, (fee,risk)) in flags.into_iter().zip(fees.extras) {
            if on { bill.payout += fee; bill.risk += risk; }
        }
        bill
    }

    pub fn outcome(self, chart: PatientChart, fees: Fees, correct: bool) -> Invoice {
        let mut bill = self.quote(chart, fees);
        if self.path == Path::Placebo {
            if chart.roll >= chart.acceptance() {
                bill.payout = 0;
                bill.risk += 24;
                bill.complaint = true;
            }
        } else if !correct {
            bill.payout -= fees.base / 2;
            bill.risk += 14;
            bill.complaint = true;
        }
        // A partner referral sometimes comes back as a billing complaint.
        bill.complaint |= self.reha_referral && chart.id % 5 == 0;
        bill
    }
}

impl Invoice {
    pub fn net(self) -> i32 { self.payout - self.supplies }

    pub fn post(self, career: &mut Career) {
        career.receive(self.payout);
        career.spend(self.supplies);
        career.stock.spent += self.supplies;
        career.add_heat(self.risk);
        career.complaints += i32::from(self.complaint);
        career.successes += i32::from(!self.complaint);
        career.cases += 1;
    }
}
