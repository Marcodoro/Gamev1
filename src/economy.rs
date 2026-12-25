//! The 3D clinic's wallet. Only posted transactions change a career.
use crate::career::Career;

pub const SUTURE_COST_PER_PAIR: i32 = 7;
pub const DAILY_RENT_BASE: i32 = 86;
pub const DAILY_RENT_ESCALATION_PER_DAY: i32 = 6;
pub const AUDIT_SUSPICION_THRESHOLD: i32 = 6;
pub const BOARD_AUDIT_FINE: i32 = 40;
pub const AUDIT_COOLDOWN: i32 = 2;
pub const SHUTDOWN_SUSPICION_LIMIT: i32 = 10;

/// Legacy desk services and stock use a 100-point scale.
pub fn clinic_heat(legacy: i32) -> i32 {
    const POINTS_PER_HEAT: i32 = 100 / SHUTDOWN_SUSPICION_LIMIT;
    (legacy.max(0) + POINTS_PER_HEAT - 1) / POINTS_PER_HEAT
}

pub fn rent(day: i32) -> i32 {
    DAILY_RENT_BASE + (day - 1).max(0) * DAILY_RENT_ESCALATION_PER_DAY
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub thread_discount: i32,
    pub bleed_discount_pct: u8,
    pub trauma_discount_pct: u8,
    pub incident_relief: i32,
}

impl Modifiers {
    pub fn bleed_scale(self) -> f32 {
        1. - self.bleed_discount_pct as f32 / 100.
    }
    pub fn trauma_scale(self) -> f32 {
        1. - self.trauma_discount_pct as f32 / 100.
    }
    pub fn thread_price(self) -> i32 {
        (SUTURE_COST_PER_PAIR - self.thread_discount).max(0)
    }
}

#[derive(Debug, Clone, Copy)]
enum Effect {
    Thread(i32),
    Bleed(u8),
    Trauma(u8),
    Paperwork(i32),
    Storage,
}

#[derive(bevy::prelude::Component, Debug, Copy, Clone, PartialEq, Eq)]
pub enum ClinicPropAnchor {
    Thread,
    Cooler,
    Lamp,
    Shredder,
    SecretShelves,
}

// SCALABILITY (Future Physical Upgrades & Stage 3 Black Market): bind a prop
// or seller to the stable ID. Keep saved bits unique and permanent. Only this
// registry translates ownership into effects, independent of the selling UI.
pub struct ClinicUpgradeSpec {
    pub prop: ClinicPropAnchor,
    pub id: &'static str,
    bit: u32,
    pub name: &'static str,
    pub description: &'static str,
    pub price: i32,
    effect: Effect,
}

pub const UPGRADES: &[ClinicUpgradeSpec] = &[
    ClinicUpgradeSpec {
        id: "bulk_sutures",
        prop: ClinicPropAnchor::Thread,
        bit: 1,
        name: "Bulk Thread Contract",
        description: "Save $2 on every pair, including repairs.",
        price: 60,
        effect: Effect::Thread(2),
    },
    ClinicUpgradeSpec {
        id: "coagulant_tray",
        prop: ClinicPropAnchor::Cooler,
        bit: 2,
        name: "Emergency Coagulant Kit",
        description: "35% slower vessel blood loss.",
        price: 75,
        effect: Effect::Bleed(35),
    },
    ClinicUpgradeSpec {
        id: "precision_lamp",
        prop: ClinicPropAnchor::Lamp,
        bit: 4,
        name: "Salvaged Surgical Lamp",
        description: "25% less trauma from stray cuts.",
        price: 95,
        effect: Effect::Trauma(25),
    },
    ClinicUpgradeSpec {
        id: "shredder_retainer",
        prop: ClinicPropAnchor::Shredder,
        bit: 8,
        name: "Quiet Paperwork Shredder",
        description: "Hide 1 shortcut or incident heat per case.",
        price: 145,
        effect: Effect::Paperwork(1),
    },
    ClinicUpgradeSpec {
        id: "secret_shelves",
        prop: ClinicPropAnchor::SecretShelves,
        bit: 16,
        name: "Secret Room Storage Racks",
        description: "Rack six crates behind STAFF ONLY.",
        price: 80,
        effect: Effect::Storage,
    },
];

#[derive(Default, Debug, Copy, Clone, Eq, PartialEq)]
pub struct OwnedUpgrades(u32);
impl OwnedUpgrades {
    pub fn has(self, spec: &ClinicUpgradeSpec) -> bool {
        self.0 & spec.bit != 0
    }
    pub fn count(self) -> u32 {
        self.0.count_ones()
    }
    // F9 may preview the physical installation on a copy. Only a paid
    // purchase writes ownership back to the clinic and its save.
    pub(crate) fn with_prop(mut self, prop: ClinicPropAnchor, enabled: bool) -> Self {
        if let Some(spec) = UPGRADES.iter().find(|spec| spec.prop == prop) {
            if enabled {
                self.0 |= spec.bit;
            } else {
                self.0 &= !spec.bit;
            }
        }
        self
    }
    pub fn modifiers(self) -> Modifiers {
        let mut m = Modifiers::default();
        for spec in UPGRADES.iter().filter(|s| self.has(s)) {
            match spec.effect {
                Effect::Thread(n) => m.thread_discount += n,
                Effect::Bleed(n) => m.bleed_discount_pct += n,
                Effect::Trauma(n) => m.trauma_discount_pct += n,
                Effect::Paperwork(n) => m.incident_relief += n,
                Effect::Storage => {} // Physical slots only.
            }
        }
        m
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Shutdown {
    Foreclosed,
    LicenseRevoked,
}

#[derive(Default, Debug, Copy, Clone, Eq, PartialEq)]
pub struct EndOfDayLedger {
    pub gross: i32,
    pub tools: i32,
    pub suture_pairs: u32,
    pub sutures: i32,
    pub fine: i32,
    pub rent_paid: i32,
    pub investments: i32,
    pub closed: bool,
    // SCALABILITY (Stage 3 Walk-Ins & Undercover Cops): post daily_walkin_cash
    // and daily_walkin_suspicion here before the audit, outside the surgery quota.
}

#[derive(Default, Debug, Copy, Clone, Eq, PartialEq)]
pub struct Survival {
    pub active: bool,
    pub owned_upgrades: OwnedUpgrades,
    pub rent_overdue_warnings: u8,
    pub arrears: i32,
    pub shutdown: Option<Shutdown>,
    pub ledger: EndOfDayLedger,
}

impl Survival {
    pub fn due(&self, day: i32) -> i32 {
        if self.ledger.closed {
            self.arrears
        } else {
            rent(day) + self.arrears
        }
    }

    pub fn fields(self) -> [i32; 12] {
        let l = self.ledger;
        [
            self.owned_upgrades.0 as i32,
            self.rent_overdue_warnings as i32,
            self.arrears,
            match self.shutdown {
                None => 0,
                Some(Shutdown::Foreclosed) => 1,
                Some(Shutdown::LicenseRevoked) => 2,
            },
            l.gross,
            l.tools,
            l.suture_pairs as i32,
            l.sutures,
            l.fine,
            l.rent_paid,
            l.investments,
            l.closed as i32,
        ]
    }

    pub fn parse(words: &mut std::str::SplitWhitespace<'_>) -> Option<Self> {
        let mut v = [0i32; 12];
        for field in &mut v {
            *field = words.next()?.parse().ok()?;
            if !(0..=100_000_000).contains(field) {
                return None;
            }
        }
        let mask = UPGRADES.iter().fold(0, |mask, u| mask | u.bit);
        if v[0] as u32 & !mask != 0 || v[1] > 1 || v[11] > 1 {
            return None;
        }
        Some(Self {
            active: true,
            owned_upgrades: OwnedUpgrades(v[0] as u32),
            rent_overdue_warnings: v[1] as u8,
            arrears: v[2],
            shutdown: match v[3] {
                0 => None,
                1 => Some(Shutdown::Foreclosed),
                2 => Some(Shutdown::LicenseRevoked),
                _ => return None,
            },
            ledger: EndOfDayLedger {
                gross: v[4],
                tools: v[5],
                suture_pairs: v[6] as u32,
                sutures: v[7],
                fine: v[8],
                rent_paid: v[9],
                investments: v[10],
                closed: v[11] != 0,
            },
        })
    }
}

impl Career {
    pub fn buy_upgrade(&mut self, id: &str) -> bool {
        self.survival.ledger.closed && self.purchase_equipment(id)
    }

    /// Both the day sheet and the live terminal post exactly one investment.
    pub fn purchase_equipment(&mut self, id: &str) -> bool {
        let Some(u) = UPGRADES.iter().find(|u| u.id == id) else {
            return false;
        };
        if !self.survival.active
            || self.survival.shutdown.is_some()
            || self.survival.owned_upgrades.has(u)
            || self.cash < u.price
        {
            return false;
        }
        self.invest(u.price);
        self.survival.owned_upgrades.0 |= u.bit;
        self.survival.ledger.investments += u.price;
        self.daily.daily_cash_delta -= u.price;
        true
    }

    pub fn check_license(&mut self) {
        self.heat = self.heat.clamp(0, SHUTDOWN_SUSPICION_LIMIT);
        if self.heat == SHUTDOWN_SUSPICION_LIMIT {
            self.survival.shutdown = Some(Shutdown::LicenseRevoked);
        }
    }

    /// The board comes before the landlord. Never cool a revoked license.
    /// Pay available cash once. Only the unpaid portion follows the player.
    pub fn close_clinic_day(&mut self) {
        self.check_license();
        if !self.day_complete() || self.survival.ledger.closed || self.survival.shutdown.is_some() {
            return;
        }
        // Office stock orders were paid at the desk. Include only the
        // difference from already posted trays and invoices, never debit twice.
        let ledger = &mut self.survival.ledger;
        let office = (self.stock.spent - ledger.tools - ledger.sutures).max(0);
        ledger.tools += office;
        self.daily.daily_cash_delta -= office;
        if self.heat >= AUDIT_SUSPICION_THRESHOLD {
            self.survival.ledger.fine = BOARD_AUDIT_FINE;
            self.cash -= BOARD_AUDIT_FINE;
            self.fines += BOARD_AUDIT_FINE;
            self.heat -= AUDIT_COOLDOWN;
            self.daily.daily_suspicion_delta -= AUDIT_COOLDOWN;
        }
        let due = self.survival.due(self.day);
        let paid = self.cash.clamp(0, due);
        self.cash -= paid;
        self.survival.ledger.rent_paid = paid;
        self.survival.ledger.closed = true;
        self.daily.daily_cash_delta -= paid + self.survival.ledger.fine;
        self.survival.arrears = due - paid;
        if paid == due {
            self.survival.rent_overdue_warnings = 0;
        } else if self.survival.rent_overdue_warnings == 0 {
            self.survival.rent_overdue_warnings = 1;
        } else {
            self.survival.shutdown = Some(Shutdown::Foreclosed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::career::PATIENTS_PER_DAY;

    fn last_invoice(cash: i32) -> Career {
        let mut c = Career::new(false);
        c.begin_survival();
        c.cases = PATIENTS_PER_DAY as i32;
        c.cash = cash;
        c
    }

    #[test]
    fn short_rent_carries_only_the_balance_and_a_consecutive_miss_forecloses() {
        let mut c = last_invoice(DAILY_RENT_BASE - 14);
        c.close_clinic_day();
        assert_eq!(
            (c.cash, c.survival.arrears, c.survival.rent_overdue_warnings),
            (0, 14, 1)
        );
        assert_eq!(c.survival.shutdown, None);
        let once = c.clone();
        c.close_clinic_day();
        assert_eq!(once, c);
        c.next_day();
        assert_eq!(c.survival.ledger, EndOfDayLedger::default());
        let next = DAILY_RENT_BASE + DAILY_RENT_ESCALATION_PER_DAY + 14;
        assert_eq!(c.survival.due(c.day), next);
        c.cases = PATIENTS_PER_DAY as i32;
        let mut pays = c.clone();
        pays.cash = next;
        pays.close_clinic_day();
        assert_eq!(
            (
                pays.cash,
                pays.survival.arrears,
                pays.survival.rent_overdue_warnings
            ),
            (0, 0, 0)
        );
        assert_eq!(pays.survival.shutdown, None);
        c.cash = next - 1;
        c.close_clinic_day();
        assert_eq!(c.survival.shutdown, Some(Shutdown::Foreclosed));
        assert_eq!(c.survival.arrears, 1);
    }

    #[test]
    fn board_settles_before_rent_once_and_never_rescues_a_revoked_license() {
        for heat in 0..SHUTDOWN_SUSPICION_LIMIT {
            let mut c = last_invoice(DAILY_RENT_BASE);
            c.heat = heat;
            c.close_clinic_day();
            let audited = heat >= AUDIT_SUSPICION_THRESHOLD;
            let fine = if audited { BOARD_AUDIT_FINE } else { 0 };
            assert_eq!(c.survival.ledger.fine, fine);
            assert_eq!(c.heat, heat - if audited { AUDIT_COOLDOWN } else { 0 });
            assert_eq!(c.survival.arrears, fine);
            assert_eq!(c.daily.daily_cash_delta, -DAILY_RENT_BASE);
            assert_eq!(c.daily.daily_suspicion_delta, c.heat - heat);
            let once = c.clone();
            c.close_clinic_day();
            assert_eq!(c, once);
        }
        let mut c = last_invoice(100);
        c.cases = 1;
        c.heat = SHUTDOWN_SUSPICION_LIMIT + 1;
        c.close_clinic_day();
        assert_eq!(c.survival.shutdown, Some(Shutdown::LicenseRevoked));
        assert_eq!(c.heat, SHUTDOWN_SUSPICION_LIMIT);
        assert_eq!(c.cash, 100);
        assert_eq!(c.survival.ledger.fine, 0);
    }

    #[test]
    fn legacy_office_supplies_enter_the_ledger_without_another_cash_charge() {
        let mut game = crate::game::Game::new(None);
        game.c.begin_survival();
        game.c.rack = true;
        game.c.stock.slots.fill(None);
        let opening = game.c.cash;
        game.order_pack(crate::stock::Supply::Film, true);
        let paid = opening - game.c.cash;
        assert!(paid > 0);
        assert_eq!((game.c.heat, game.c.daily.daily_suspicion_delta), (1, 1));
        game.c.cases = PATIENTS_PER_DAY as i32;
        game.c.close_clinic_day();
        assert_eq!(game.c.survival.ledger.tools, paid);
        assert_eq!(game.c.cash, opening - paid - DAILY_RENT_BASE);
        assert_eq!(game.c.daily.daily_cash_delta, game.c.cash - opening);
    }

    #[test]
    fn shelf_preview_is_local_and_purchase_preserves_procedure_costs() {
        let u = UPGRADES
            .iter()
            .find(|u| u.prop == ClinicPropAnchor::SecretShelves)
            .unwrap();
        let mut c = crate::career::Career::new(false);
        c.begin_survival();
        let owned = c.survival.owned_upgrades;
        let preview = owned.with_prop(u.prop, true);
        assert!(preview.has(u));
        assert_eq!(preview.with_prop(u.prop, false), owned);
        assert_eq!(c.survival.owned_upgrades, owned);
        c.cash = u.price;
        assert!(c.purchase_equipment(u.id));
        assert_eq!(c.cash, 0);
        assert_eq!(c.survival.owned_upgrades, preview);
        assert_eq!(preview.modifiers(), owned.modifiers());
        c.cash = u.price;
        assert!(!c.purchase_equipment(u.id));
        assert_eq!(c.cash, u.price);
    }

    #[test]
    fn upgrades_are_permanent_unique_and_purchase_only_after_rent() {
        let mut c = last_invoice(DAILY_RENT_BASE);
        let mut bits = 0;
        for u in UPGRADES {
            assert!(u.bit.is_power_of_two() && bits & u.bit == 0);
            bits |= u.bit;
            assert!(!c.buy_upgrade(u.id));
        }
        c.close_clinic_day();
        let mut spent = 0;
        for u in UPGRADES {
            c.cash = u.price - 1;
            let before = c.clone();
            assert!(!c.buy_upgrade(u.id));
            assert_eq!(c, before);
            c.cash += 1;
            assert!(c.buy_upgrade(u.id));
            spent += u.price;
            assert_eq!(c.cash, 0);
            assert_eq!(c.daily.daily_cash_delta, -DAILY_RENT_BASE - spent);
            assert_eq!(c.survival.ledger.investments, spent);
            c.cash = u.price;
            assert!(!c.buy_upgrade(u.id));
            assert_eq!(c.cash, u.price);
        }
        c.next_day();
        assert_eq!(c.daily, Default::default());
        assert_eq!(c.survival.ledger, Default::default());
        assert_eq!(c.survival.owned_upgrades.count() as usize, UPGRADES.len());
        let m = c.survival.owned_upgrades.modifiers();
        assert_eq!(m.thread_price(), 5);
        assert_eq!(m.bleed_scale(), 0.65);
        assert_eq!(m.trauma_scale(), 0.75);
        assert_eq!(m.incident_relief, 1);
    }
}
