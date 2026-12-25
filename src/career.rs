//! Persistent data is a checkpoint at the desk or at shift settlement.
//! The live physics world deliberately never gets serialized.
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

pub const PATIENTS_PER_DAY: u32 = 3;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct DailyTotals {
    pub daily_cash_delta: i32,
    pub daily_suspicion_delta: i32,
    pub daily_shortcuts_taken: u32,
    pub daily_complications_count: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Career {
    pub daily: DailyTotals,
    pub survival: crate::economy::Survival,
    pub hard: bool,
    pub progress: crate::progress::Progress,
    pub story: Option<crate::story::Story>,
    pub seed: u32,
    // Positions change at admission. Patient IDs travel with their original file.
    pub roster: [usize; 6],
    pub returning: Option<crate::clinic::Visit>,
    pub tomorrow: Option<crate::clinic::Visit>,
    pub day: i32,
    pub cases: i32,
    pub cash: i32,
    // Build-only funding. Keep the checkpoint balance separate from the refill.
    unfunded_cash: Option<i32>,
    pub rep: i32,
    pub heat: i32,
    pub care: bool,
    pub medical: i32,
    pub admin: i32,
    pub assistant: bool,
    pub mia_worked: bool,
    // Legacy tool upgrade becomes an insulated storage rack.
    pub rack: bool,
    pub stock: crate::stock::Stock,
    pub deal: bool,
    pub contacts: i32,
    pub receipts: i32,
    pub expenses: i32,
    pub fines: i32,
    pub successes: i32,
    pub assigned: bool,
    pub repairs: i32,
    pub investment: i32,
    pub resolved: i32,
    pub refunds: i32,
    pub complaints: i32,
    pub levels: [u8; 5],
    // Paid during the current case, cleared only when its bill is posted.
    pub paid: u8,
    pub premiums: i32,
    pub examined: bool,
    pub audit_heat: i32,
    pub market: i32,
    pub embargo: bool,
}

impl Career {
    pub fn day_complete(&self) -> bool { self.cases >= PATIENTS_PER_DAY as i32 }

    pub fn needs_refill(&self) -> bool {
        !self.survival.active && (self.unfunded_cash.is_none() || self.cash != Self::BUILD_CASH)
    }

    /// Translate the old desk scale on first Continue only. An existing
    /// checkpoint always gets at least one decision before a license loss.
    pub fn resume_clinic(&mut self) {
        if self.survival.active { return; }
        let convert = |n| crate::economy::clinic_heat(n)
            .min(crate::economy::SHUTDOWN_SUSPICION_LIMIT - 1);
        let opening = convert(self.heat - self.daily.daily_suspicion_delta);
        self.heat = convert(self.heat);
        self.daily.daily_suspicion_delta = self.heat - opening;
        self.begin_survival();
        // Pre-OP2 day-end checkpoints have already paid the legacy bills.
        self.survival.ledger.closed = self.day_complete();
    }

    pub fn begin_survival(&mut self) {
        if self.survival.active { return; }
        if let Some(balance) = self.unfunded_cash.take() { self.cash = balance; }
        self.survival.active = true;
        // A pre-survival checkpoint may already contain settled stock costs.
        self.survival.ledger.tools = self.stock.spent;
        self.assigned = true;
        self.check_license();
    }

    const BUILD_CASH: i32 = 99_999;

    pub fn refill_cash(&mut self) {
        self.unfunded_cash.get_or_insert(self.cash);
        self.cash = Self::BUILD_CASH;
    }

    pub fn new(hard: bool) -> Self {
        Self {
            hard,
            progress: Default::default(),
            story: None,
            seed: 0,
            roster: crate::clinic::ROSTER,
            returning: None,
            tomorrow: None,
            day: 1,
            cases: 0,
            daily: DailyTotals::default(),
            survival: Default::default(),
            cash: if hard { 110 } else { 165 },
            unfunded_cash: None,
            rep: 65,
            heat: 0,
            care: true,
            medical: 0,
            admin: 0,
            assistant: false,
            mia_worked: false,
            rack: false,
            stock: crate::stock::Stock::starter(1),
            deal: false,
            contacts: 0,
            receipts: 0,
            expenses: 0,
            fines: 0,
            successes: 0,
            assigned: false,
            repairs: 0,
            investment: 0,
            resolved: 0,
            refunds: 0,
            complaints: 0,
            levels: [0; 5],
            paid: 0,
            premiums: 0,
            examined: false,
            audit_heat: 0,
            market: 0,
            embargo: false,
        }
    }
    pub fn bills(&self) -> i32 {
        self.rent() + self.wages()
    }
    pub fn rent(&self) -> i32 {
        if self.hard { 180 } else { 145 }
    }
    pub fn wages(&self) -> i32 {
        125 + if (self.assistant || self.mia_worked) && self.levels[4] < 3 {
            42
        } else {
            0
        }
    }
    pub fn lost(&self) -> bool {
        self.rep <= 0
            || self.cash < 0
            || self
                .story
                .as_ref()
                .is_some_and(|s| self.heat >= 100 || s.missed || s.standing.iter().any(|&v| v < 20))
    }
    pub fn points(&self, care: bool) -> i32 {
        if care { self.medical } else { self.admin }
    }
    pub fn tier(points: i32) -> usize {
        Self::THRESHOLDS
            .iter()
            .take_while(|&&n| points >= n)
            .count()
    }
    pub fn title(care: bool, tier: usize) -> &'static str {
        if care {
            ["Aushilfe", "OP-Pflege", "OP-Leitung", "Mentor", "Chefarzt"][tier]
        } else {
            [
                "Aushilfe",
                "Disposition",
                "Direktion",
                "Vorstand",
                "Intendanz",
            ][tier]
        }
    }
    pub fn rank(&self) -> &'static str {
        Self::title(self.care, Self::tier(self.points(self.care)))
    }
    pub const THRESHOLDS: [i32; 4] = [2, 6, 12, 24];
    pub const PAY: [i32; 5] = [0, 4, 10, 18, 28];
    pub fn rank_pay(&self) -> i32 {
        Self::PAY[Self::tier(self.points(self.care))]
    }
    pub fn premium(&mut self, flag: u8, amount: i32) {
        if self.paid & flag == 0 {
            self.receive(amount);
            self.premiums += amount;
            self.paid |= flag;
        }
    }
    pub fn built(&self) -> bool {
        self.levels[0] > 0 || self.levels[1] > 0
    }
    pub fn offer(&self, i: usize) -> (&'static str, i32, &'static str) {
        if i == 5 {
            return (
                "Kühlregal",
                if self.rack { 0 } else { 72 },
                "4 Fächer. Klinikware hält +1 Nacht.",
            );
        }
        let level = self.levels[i] as usize;
        let (name, steps) = &[
            (
                "Ruheraum",
                [
                    (110, "+5 Zufriedenheit (132 $ Nachsorge)"),
                    (230, "+15 s Zeit pro Fall (weniger Stress)"),
                    (410, "Station schützt voll vor Zeitabzug"),
                ],
            ),
            (
                "Depot",
                [
                    (90, "Echoambulanz (138 $) + Befund -6 $"),
                    (210, "Röntgen gratis (spart bis 18 $)"),
                    (435, "Erster Befund pro Nacht gratis"),
                ],
            ),
            (
                "Werkstatt",
                [
                    (125, "Splitter-OP (168 $) + Sog, Bruch 1 $"),
                    (245, "1. Fehler im OP ohne Stabilitätsabzug"),
                    (420, "Alle Reparaturen komplett gratis (0 $)"),
                ],
            ),
            (
                "Station",
                [
                    (150, "+6 $ Prämie bei jeder Station"),
                    (265, "+1 Extra erlaubt (leichtere Pflege)"),
                    (460, "Waage toleriert +1 kg mehr"),
                ],
            ),
            (
                "Sekretariat",
                [
                    (130, "Regulär abrechnen: -10 Verdacht"),
                    (250, "Beschwerden klären nur 9 statt 18 $"),
                    (475, "Mia gratis (spart 42 $ je Nacht)"),
                ],
            ),
        ][i];
        let (cost, desc) = steps
            .get(level)
            .copied()
            .unwrap_or((0, "Alle Vorteile aktiv"));
        let desc = if self.story.is_some() && i == 4 && level == 0 {
            "Revision (-15) + regulär -10 Verdacht"
        } else {
            desc
        };
        (name, cost, desc)
    }
    pub fn refund_cost(&self) -> i32 {
        if self.levels[4] >= 2 { 9 } else { Self::REFUND }
    }
    pub fn can_hire(&self) -> bool {
        self.medical.max(self.admin) >= 2
    }
    pub fn risk_limit(&self) -> i32 {
        if self.survival.active { return crate::economy::SHUTDOWN_SUSPICION_LIMIT; }
        if self.story.is_some() {
            return 100;
        }
        if self.hard { 65 } else { 80 }
    }
    pub fn risk(&self, n: i32) -> i32 {
        if self.survival.active { return crate::economy::clinic_heat(n); }
        let discount = if !self.care { 5 + self.admin.min(6) } else { 0 };
        (n - discount).max(0)
    }
    pub fn add_heat(&mut self, n: i32) {
        if self.survival.active {
            let before = self.heat;
            self.heat += self.risk(n);
            self.check_license();
            self.daily.daily_suspicion_delta += self.heat - before;
            return;
        }
        self.heat =
            (self.heat + self.risk(n)).clamp(0, if self.story.is_some() { 100 } else { 200 });
    }
    pub fn adjust_reputation(&mut self, delta: i32) -> i32 {
        let old = self.rep;
        self.rep = (old + delta).clamp(0,100);
        self.rep - old
    }

    pub fn receive(&mut self, n: i32) {
        self.cash += n;
        self.receipts += n;
    }
    pub fn spend(&mut self, n: i32) {
        self.cash -= n;
        self.expenses += n;
    }
    pub fn repair(&mut self, cost: i32) {
        self.spend(cost);
        self.repairs += cost;
    }
    pub fn invest(&mut self, cost: i32) {
        self.spend(cost);
        self.investment += cost;
    }
    pub const REFUND: i32 = 18;
    pub fn refund(&mut self) {
        self.complaints -= 1;
        self.resolved += 1;
        self.refunds += self.refund_cost();
        self.spend(self.refund_cost());
        self.rep = (self.rep + 3).min(100);
        self.heat = (self.heat - 12).max(0);
    }
    pub fn supplies(&self) -> i32 {
        self.expenses - self.repairs - self.investment - self.refunds
    }
    pub fn deal_value(&self) -> i32 {
        65 + self.contacts.min(3) * 25
    }
    pub fn trade(&mut self) {
        if self.deal || self.embargo {
            return;
        }
        self.market = self.deal_value();
        self.receive(self.market);
        self.add_heat(38 + self.contacts.min(3) * 5);
        self.contacts += 1;
        self.deal = true;
    }
    pub fn inspection(&self, heat: i32) -> &'static str {
        if heat >= self.risk_limit() {
            if self.deal {
                "Polizei sichert die Markenliste"
            } else {
                "Kassenprüfung findet Verstöße"
            }
        } else if self.complaints >= 2 {
            "Amt prüft offene Beschwerden"
        } else if heat >= self.risk_limit() / 2 {
            "Kasse mahnt zur Vorsicht"
        } else if self.resolved > 0 {
            "Schlichtung anerkannt"
        } else if self.complaints == 1 {
            "Patientenrat gibt eine Warnung"
        } else if self.day % 2 == 0 {
            "Gewerbeamt gibt Station frei"
        } else {
            "Kassenprüfung bestanden"
        }
    }
    pub fn finish_day(&mut self) {
        self.audit_heat = self.heat;
        self.cash -= self.bills();
        if self.heat >= self.risk_limit() {
            self.fines = 155 + self.heat;
            self.cash -= self.fines;
            self.rep = (self.rep - 17).max(0);
            self.heat = 22;
        } else {
            if self.complaints >= 2 {
                self.fines = 25 * self.complaints;
                self.cash -= self.fines;
            }
            self.heat = (self.heat - 14).max(0);
        }
        if let Some(s) = &mut self.story {
            s.close(&mut self.cash);
        }
    }
    pub fn next_day(&mut self) {
        self.roster = crate::clinic::ROSTER;
        self.returning = self.tomorrow.take();
        self.progress.advance(self.net());
        if let Some(s) = &mut self.story {
            s.next_night();
        }
        self.embargo = self.deal && self.audit_heat >= self.risk_limit();
        self.day += 1;
        self.cases = 0;
        self.daily = DailyTotals::default();
        self.survival.ledger = Default::default();
        self.receipts = 0;
        self.expenses = 0;
        self.stock.spent = 0;
        self.fines = 0;
        self.successes = 0;
        self.repairs = 0;
        self.investment = 0;
        self.resolved = 0;
        self.refunds = 0;
        self.premiums = 0;
        self.examined = false;
        self.paid = 0;
        self.complaints = 0;
        self.audit_heat = 0;
        self.market = 0;
        self.deal = false;
        self.assigned = false;
        self.mia_worked = false;
    }

    fn encode(&self) -> String {
        let data = [
            self.hard as i32,
            self.day,
            self.cases,
            self.unfunded_cash.unwrap_or(self.cash),
            self.rep,
            self.heat,
            self.care as i32,
            self.medical,
            self.admin,
            // In older checkpoints this field was just 0/1.
            self.assistant as i32 + 2 * self.mia_worked as i32,
            self.rack as i32,
            self.deal as i32,
            self.contacts,
            self.receipts,
            self.expenses,
            self.fines,
            self.successes,
            self.assigned as i32,
            self.repairs,
            self.investment,
            self.resolved,
            self.complaints,
            self.levels[0] as i32,
            self.levels[1] as i32,
            self.audit_heat,
            self.market,
            self.embargo as i32,
            self.levels[2] as i32,
            self.levels[3] as i32,
            self.levels[4] as i32,
            self.paid as i32,
            self.premiums,
            self.refunds,
            self.examined as i32,
        ];
        let mut line = format!(
            "KLEMM-8 {} {}",
            self.seed,
            data.map(|v| v.to_string()).join(" ")
        );
        line.push(' ');
        line.push_str(&self.progress.fields().map(|n| n.to_string()).join(" "));
        line.push(' ');
        line.push_str(&self.roster.map(|n| n.to_string()).join(" "));
        for visit in [self.returning, self.tomorrow] {
            line.push_str(&format!(
                " {}",
                visit.map_or(0, crate::clinic::Visit::field)
            ));
        }
        line.push(' ');
        line.push_str(&self.stock.fields().map(|n| n.to_string()).join(" "));
        if let Some(story) = &self.story {
            line.push(' ');
            line.push_str(&story.fields().map(|n| n.to_string()).join(" "));
        }
        // Optional terminal block. Older checkpoints have neither OP totals
        // nor any extra tokens after the optional story fields.
        if self.daily != DailyTotals::default() {
            let d = self.daily;
            line.push_str(&format!(" OP1 {} {} {} {}",d.daily_cash_delta,d.daily_suspicion_delta,
                d.daily_shortcuts_taken,d.daily_complications_count));
        }
        if self.survival.active {
            line.push_str(" OP2 ");
            line.push_str(&self.survival.fields().map(|n| n.to_string()).join(" "));
        }
        line.push('\n');
        line
    }
    fn parse(s: &str) -> Option<Self> {
        let mut words = s.split_whitespace();
        let version = words.next()?;
        let seed = match version {
            "KLEMM-1" => 0,
            "KLEMM-2" | "KLEMM-3" | "KLEMM-4" | "KLEMM-5" | "KLEMM-6" | "KLEMM-7" | "KLEMM-8" => {
                words.next()?.parse().ok()?
            }
            _ => return None,
        };
        let mut v = [0; 34];
        let count = if matches!(
            version,
            "KLEMM-4" | "KLEMM-5" | "KLEMM-6" | "KLEMM-7" | "KLEMM-8"
        ) {
            34
        } else if version == "KLEMM-3" {
            27
        } else {
            18
        };
        for i in &mut v[..count] {
            *i = words.next()?.parse::<i32>().ok()?;
        }
        if count < 33 {
            v[32] = v[20].checked_mul(Self::REFUND)?;
        }
        let progress = if matches!(version, "KLEMM-6" | "KLEMM-7" | "KLEMM-8") {
            crate::progress::Progress::parse(&mut words)?
        } else {
            Default::default()
        };
        let mut roster = crate::clinic::ROSTER;
        let mut visits = [None; 2];
        if matches!(version, "KLEMM-7" | "KLEMM-8") {
            for slot in &mut roster {
                *slot = words.next()?.parse().ok()?;
            }
            let mut sorted = roster;
            sorted.sort_unstable();
            if sorted != crate::clinic::ROSTER || (seed == 0 && roster != sorted) {
                return None;
            }
            for visit in &mut visits {
                let id = words.next()?.parse::<usize>().ok()?;
                if seed == 0 && id != 0 {
                    return None;
                }
                if id != 0 {
                    *visit = Some(crate::clinic::Visit::parse(id)?);
                }
            }
        }
        let stock = if version == "KLEMM-8" {
            crate::stock::Stock::parse(&mut words, v[1], v[10] != 0)?
        } else {
            crate::stock::Stock::starter(v[1].min(100_000_000))
        };
        let story = if matches!(version, "KLEMM-5" | "KLEMM-6" | "KLEMM-7" | "KLEMM-8")
            && words.clone().next().is_some_and(|s| !matches!(s, "OP1" | "OP2"))
        {
            let mut fields = [0; 8];
            for n in &mut fields {
                *n = words.next()?.parse().ok()?;
            }
            Some(crate::story::Story::parse(&fields)?)
        } else {
            None
        };
        let mut daily = DailyTotals::default();
        if words.clone().next() == Some("OP1") {
            words.next();
            daily = DailyTotals {
                daily_cash_delta: words.next()?.parse().ok()?,
                daily_suspicion_delta: words.next()?.parse().ok()?,
                daily_shortcuts_taken: words.next()?.parse().ok()?,
                daily_complications_count: words.next()?.parse().ok()?,
            };
            if daily.daily_cash_delta.unsigned_abs() > 100_000_000
                || daily.daily_suspicion_delta.unsigned_abs() > 100_000
                || daily.daily_shortcuts_taken > 100_000 || daily.daily_complications_count > 100_000 {
                return None;
            }
        }
        let survival = if words.clone().next() == Some("OP2") {
            words.next();
            crate::economy::Survival::parse(&mut words)?
        } else { Default::default() };
        if words.next().is_some()
            || v.iter().any(|&i| !(-2000..=100_000_000).contains(&i))
            || v.iter().enumerate().any(|(i, &n)| i != 3 && n < 0)
            || v[1] == 0
            || v[2] > PATIENTS_PER_DAY as i32
            || v[4] > 100
            || v[5] > 200
            || v[16] > v[2]
            || v[9] > 3
            || v[20] + v[21] > v[2]
            || v[18] + v[19] + v[32] + stock.spent > v[14]
            || v[32] > v[20] * Self::REFUND
            || v[25] + v[31] > v[13]
            || [22, 23, 27, 28, 29, 30].iter().any(|&i| v[i] > 3)
            || v[24] > 200
            || [0, 6, 10, 11, 17, 26, 33].iter().any(|&i| v[i] > 1)
            || (v[2] > 0 && v[17] == 0)
        {
            return None;
        }
        Some(Self {
            hard: v[0] != 0,
            progress,
            story,
            seed,
            roster,
            returning: visits[0],
            tomorrow: visits[1],
            day: v[1],
            cases: v[2],
            daily,
            survival,
            cash: v[3],
            unfunded_cash: None,
            rep: v[4],
            heat: v[5],
            care: v[6] != 0,
            medical: v[7],
            admin: v[8],
            assistant: v[9] & 1 != 0,
            mia_worked: v[9] & 2 != 0,
            rack: v[10] != 0,
            stock,
            deal: v[11] != 0,
            contacts: v[12],
            receipts: v[13],
            expenses: v[14],
            fines: v[15],
            successes: v[16],
            assigned: v[17] != 0,
            repairs: v[18],
            investment: v[19],
            resolved: v[20],
            complaints: v[21],
            levels: [22, 23, 27, 28, 29].map(|i| v[i] as u8),
            paid: v[30] as u8,
            premiums: v[31],
            refunds: v[32],
            examined: v[33] != 0,
            audit_heat: if count == 18 && v[15] > 0 {
                v[15] - 155
            } else {
                v[24]
            },
            market: v[25],
            embargo: v[26] != 0,
        })
    }
    pub fn load(path: &Path) -> Option<Self> {
        Self::parse(&fs::read_to_string(path).ok()?)
    }
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let temp = path.with_extension("tmp");
        {
            let mut file = fs::File::create(&temp)?;
            file.write_all(self.encode().as_bytes())?;
            file.sync_all()?;
        }
        fs::rename(temp, path)
    }
}

#[test]
fn build_cash_refills_without_changing_checkpoint_balance() {
    let mut c = Career::new(false);
    c.cash = 3;
    c.refill_cash();
    c.spend(500);
    assert!(c.needs_refill());
    c.refill_cash();
    assert!(!c.needs_refill());
    assert_eq!(c.cash, 99_999);
    assert_eq!(Career::parse(&c.encode()).unwrap().cash, 3);
}

#[test]
fn signed_day_totals_survive_resume_and_reset_with_a_new_career() {
    let mut c = Career::new(false);
    assert_eq!(Career::parse(&c.encode()).unwrap(), c);
    c.assigned = true;
    c.cases = 1;
    c.daily = DailyTotals {
        daily_cash_delta: -19,
        daily_suspicion_delta: 4,
        daily_shortcuts_taken: 2,
        daily_complications_count: 1,
    };
    let mut resumed = Career::parse(&c.encode()).unwrap();
    assert_eq!(resumed, c);
    resumed.next_day();
    assert_eq!(resumed.daily, DailyTotals::default());
    assert_eq!(Career::new(false).daily, DailyTotals::default());
}

#[test]
fn legacy_continue_converts_heat_once_and_preserves_a_settled_balance() {
    for (old, current) in [(0, 0), (12, 2), (60, 6), (99, 9), (200, 9)] {
        let mut c = Career::new(false);
        c.assigned = true;
        c.heat = old;
        c.daily.daily_suspicion_delta = old;
        c.cases = PATIENTS_PER_DAY as i32;
        c.cash = 42;
        let mut saved = Career::parse(&c.encode()).unwrap();
        saved.refill_cash();
        saved.resume_clinic();
        assert_eq!((saved.cash, saved.heat, saved.daily.daily_suspicion_delta), (42, current, current));
        assert!(saved.survival.ledger.closed && saved.survival.shutdown.is_none());
        let mut loaded = Career::parse(&saved.encode()).unwrap();
        loaded.resume_clinic();
        loaded.close_clinic_day();
        assert_eq!(loaded, saved);
    }
}

#[test]
fn survival_resumes_wallet_purchases_audit_and_unpaid_rent_without_reposting() {
    let mut c = Career::new(false);
    c.refill_cash();
    c.begin_survival();
    assert_eq!(c.cash, Career::new(false).cash);
    assert!(!c.needs_refill());
    assert_eq!(Career::parse(&c.encode()).unwrap(), c);
    c.cases = PATIENTS_PER_DAY as i32;
    c.cash = 800;
    c.heat = crate::economy::AUDIT_SUSPICION_THRESHOLD;
    c.close_clinic_day();
    assert!(c.buy_upgrade("bulk_sutures"));
    let mut resumed = Career::parse(&c.encode()).unwrap();
    resumed.close_clinic_day();
    assert_eq!(resumed, c);
    for _ in 0..2 {
        c.next_day();
        c.assigned = true;
        c.cases = PATIENTS_PER_DAY as i32;
        c.cash = 10;
        c.close_clinic_day();
        assert_eq!(Career::parse(&c.encode()).unwrap(), c);
    }
    assert_eq!(c.survival.shutdown, Some(crate::economy::Shutdown::Foreclosed));
}
