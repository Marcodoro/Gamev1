//! Seeded intake and the single invoice shared by the clipboard and discharge.
use crate::{career::Career, game::Game};
use super::patient::Dice;

const FIRST: [&str;32] = [
    "Anna","Ben","Carla","David","Elena","Felix","Greta","Hugo",
    "Iris","Jonas","Kira","Leo","Mara","Noah","Olivia","Paul",
    "Rosa","Sam","Tina","Victor","Yasmin","Daniel","Lena","Idris",
    "Alice","Eric","Nora","Tom","Amina","Lucas","Maya","Omar",
];
const LAST: [&str;32] = [
    "Adler","Beck","Cole","Davis","Evans","Fischer","Green","Hoffmann",
    "Ibrahim","Jones","Klein","Lee","Meyer","Novak","Ortiz","Patel",
    "Reed","Schmidt","Taylor","Weber","Zimmer","Khan","Parker","Kim",
    "Ali","Brown","Chen","Martin","Shah","Perez","Ross","Stein",
];

pub(super) const QUESTIONS: [&str;3] = [
    "Where does it hurt?", "How bad is it today?", "How do you feel about extra tests?",
];

// Each answer is a complete line, indexed by the hidden diagnosis and site.
const SYMPTOMS: [[[&str;6];3];4] = [
    [
        ["My left arm clicks when I lift a bag.", "My left wrist catches when I turn a key.",
         "My left arm locks halfway through a wave.", "My left forearm feels crooked when I reach out.",
         "I hear a click in my left arm with every lift.", "My left wrist shifts when I open a jar."],
        ["My shoulder clicks when I reach up.", "My shoulder catches when I put on my coat.",
         "My shoulder slips when I carry groceries.", "My shoulder locks when I raise my hand.",
         "I feel a clunk in my shoulder when I stretch.", "My shoulder feels out of place when I turn."],
        ["Something clicks in my chest when I turn.", "A rib shifts when I bend down.",
         "I feel a click in my chest when I stretch.", "My ribs catch when I reach across the table.",
         "I hear a clunk in my chest when I roll over.", "My chest clicks every time I sit up."],
    ],
    [
        ["The cut on my left arm keeps opening.", "The dressing on my left arm slips when I move.",
         "The tape on my left forearm will not hold.", "The old cut on my left wrist has opened again.",
         "The cut on my left arm pulls apart when I bend my elbow.", "My left sleeve keeps catching on a loose stitch."],
        ["The dressing on my shoulder keeps lifting.", "I felt a stitch pull loose in my shoulder.",
         "The cut on my shoulder opens when I reach.", "The tape on my shoulder peeled off last night.",
         "My shoulder stitches are coming apart.", "The cut on my shoulder has a gap again."],
        ["The cut on my chest pulls open when I cough.", "The dressing on my chest keeps peeling away.",
         "I felt a stitch on my chest come loose.", "My chest bandage slipped off overnight.",
         "There is a gap in the old cut on my chest.", "The tape across my ribs has come loose."],
    ],
    [
        ["I feel a strange pulse in my left arm.", "My left forearm throbs even when I sit still.",
         "My left wrist seems to beat twice at a time.", "There is a flutter under my left sleeve.",
         "My left arm has a faint buzzing feeling.", "I feel a second pulse in my left wrist."],
        ["There is a faint buzzing in my shoulder.", "My shoulder throbs even at rest.",
         "I feel a flutter deep in my shoulder.", "My shoulder pulses twice every few seconds.",
         "I feel a vibration under my shoulder blade.", "There is a strange beat in my shoulder."],
        ["There is a flutter in my chest.", "I feel a double beat in my chest.",
         "My chest feels like it skips a beat.", "I hear a faint thump in my chest at rest.",
         "I feel a strange vibration under my ribs.", "My chest has been fluttering on and off."],
    ],
    [
        ["My left arm feels hot to the touch.", "My left forearm burns under my sleeve.",
         "My left wrist feels warmer than my right.", "The skin on my left arm feels hot and tight.",
         "My left arm gets hot by lunchtime.", "My left forearm feels like a sunburn."],
        ["My shoulder feels hot under my shirt.", "There is a warm patch on my shoulder.",
         "My shoulder burns when I put on a coat.", "The skin over my shoulder feels unusually warm.",
         "One shoulder feels hotter than the other.", "My shoulder gets hot every evening."],
        ["There is a hot patch on my chest.", "My chest feels warm under my shirt.",
         "The skin over my ribs feels hot.", "My chest feels like it has a sunburn.",
         "My chest is warm even in a cold room.", "The skin on my chest feels hot and tight."],
    ],
];

const SEVERITY: [[&str;6];5] = [
    ["I barely notice it.", "I almost forgot why I came in.", "It hardly hurts at all.",
     "It bothered me once yesterday.", "I slept fine and worked all day.", "I can carry on as usual."],
    ["It is a dull ache most mornings.", "I notice it when I get dressed.", "It is annoying but manageable.",
     "I can work if I take a break.", "I slept through it last night.", "It only hurts when I move quickly."],
    ["It hurts enough to slow me down.", "I left work early yesterday.", "It woke me once last night.",
     "I have been sore for three days.", "It hurts whenever I move.", "I had to cancel my plans today."],
    ["It has kept me up for two nights.", "I could not finish my shift.", "It hurts even when I sit still.",
     "It hurts much more than it did yesterday.", "I needed help getting dressed.", "I cannot get comfortable."],
    ["It hurts too much to sleep.", "I can barely move without pain.", "It got much worse in the last hour.",
     "I could not wait for my appointment.", "It is the worst pain I have had.", "I had to stop everything this morning."],
];

// Budget, then cautious / trusting. VIP takes precedence over payment type.
const ATTITUDE: [[[&str;6];2];4] = [
    [
        ["I only want tests the public plan pays for.", "Please check my coverage before you start.",
         "I want to know what the public plan excludes.", "I cannot pay for uncovered tests.",
         "I will need the price in writing first.", "I only want tests that my plan covers."],
        ["I trust you to pick what my plan covers.", "If you think it helps, go ahead.",
         "I am happy to try the simple option first.", "I will go with whatever you recommend.",
         "My plan usually covers it, so I trust you.", "I trust your judgment on the tests."],
    ],
    [
        ["My insurer wants a reason for every test.", "I check every line on my private bill.",
         "I want an estimate for my insurer first.", "Please explain what each test would change.",
         "I need approval before adding any tests.", "My deductible is high, so stick to essentials."],
        ["My private plan covers most things, so go ahead.", "I trust your choice of tests.",
         "I have good coverage and I trust you.", "Just do what you think is useful.",
         "I trust you to decide which tests to run.", "My insurer has never questioned your advice."],
    ],
    [
        ["I pay out of pocket, so keep it cheap.", "Please tell me the price before each test.",
         "I am paying for this myself and need a limit.", "I only have enough for the basics.",
         "I want the cheapest option that actually works.", "Please explain the cost before you add tests."],
        ["I pay cash and trust you to keep it simple.", "I will try the cheapest option you suggest.",
         "If you say a simple fix will do, I am in.", "I trust you to stay within my budget.",
         "I have to pay for this, so please start small.", "I would take a quick fix on your word."],
    ],
    [
        ["My assistant checks the bill before I pay.", "Please justify each charge to my office.",
         "I want a full explanation before any extras.", "My office wants an itemized bill.",
         "I expect a second opinion on expensive tests.", "I have the budget, but I want proof first."],
        ["My office handles the cost, so I trust you.", "I trust you to choose the fastest option.",
         "I will pay for whatever you recommend.", "If it saves time, you have my approval.",
         "My assistant will pay for the tests you pick.", "I am happy to leave the decisions to you."],
    ],
];


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct PatientChart {
    pub id: u32,
    pub name: (&'static str,&'static str),
    pub age: i32,
    pub insurance: &'static str,
    pub vip: bool,
    pub answers: [&'static str; 3],
    pub severity: i32,
    pub jitter: i32,
    gullible: bool,
    roll: i32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interview_lines_fit_the_sheet_and_cover_every_profile() {
        for pool in SYMPTOMS.iter().flatten().chain(&SEVERITY).chain(ATTITUDE.iter().flatten()) {
            assert_eq!(pool.iter().collect::<std::collections::BTreeSet<_>>().len(),6);
            for line in pool {
                assert!(line.len() <= 72 && line.ends_with('.') && line.matches('.').count()==1);
                assert!(line.is_ascii() && !line.contains("  "));
            }
        }
        let names = (0..4096).map(|s| PatientChart::new(s).name).collect::<std::collections::BTreeSet<_>>();
        assert!(names.len() > 900);
    }

    #[test]
    fn changing_the_f9_case_keeps_the_name_but_matches_the_selected_site() {
        let original = PatientChart::new(47);
        for def in super::super::cases::REGISTRY {
            for &zone in def.site().regions {
                let c = super::super::cases::Case::from_def(47,def,zone);
                let chart = c.record.chart;
                assert_eq!(chart.name,original.name);
                assert!(SYMPTOMS[def.id as usize][zone as usize].contains(&chart.answers[0]));
                assert!((def.severity_range.0..=def.severity_range.1).contains(&chart.severity));
            }
        }
    }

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
        Self::for_visit(seed, None)
    }

    // F9 can keep the person and seed while explicitly changing the case.
    // The intake question must describe the same site as the film and rig.
    pub fn for_visit(seed: u64, selected: Option<(&super::cases::CaseDef,super::patient::TreatmentZone)>) -> Self {
        let mut dice = Dice(seed ^ 0x640a_7722_91c2_ff01);
        let id = dice.next() % 900000 + 100000;
        let age = 19 + (dice.next() % 66) as i32;
        let insurance = match dice.next() % 10 {
            0..=4 => "PUBLIC", 5..=7 => "PRIVATE", _ => "SELF-PAY",
        };
        let vip = dice.next().is_multiple_of(7);
        let (def,zone) = selected.unwrap_or_else(|| super::cases::select(seed,age));
        let (lo,hi) = def.severity_range;
        let severity = lo + (dice.next() % (hi-lo+1) as u32) as i32;
        let gullible = dice.next() % 5 < 2;
        let kind = def.id;
        let name = (FIRST[dice.next() as usize % FIRST.len()],LAST[dice.next() as usize % LAST.len()]);
        let budget = if vip { 3 } else { match insurance { "PUBLIC" => 0, "PRIVATE" => 1, _ => 2 } };
        let mut pick = || dice.next() as usize % 6;
        let answers = [
            SYMPTOMS[kind as usize][zone as usize][pick()],
            SEVERITY[severity as usize-1][pick()],
            ATTITUDE[budget][gullible as usize][pick()],
        ];
        Self { id, name, age, insurance, vip, severity, gullible, answers,
            jitter: 1 + (dice.next()%4) as i32, roll: (dice.next()%100) as i32 }
    }

    pub fn acceptance(self) -> i32 {
        15 + i32::from(self.gullible)*45 + (5-self.severity)*17/2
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
    pub fn new(game: &Game, base: i32, chart: PatientChart) -> Self {
        let (_, reha, risk) = game.rehab();
        let scan = 22 + 16*i32::from(chart.insurance != "SELF-PAY") + 16*i32::from(chart.vip);
        Self { base,
            extras: [(scan,12),(reha,risk),(112,46)] }
    }
}

// Cleaning is included in the existing kit quote. Only omitting it changes the net.
pub(super) const EARLY_CLOSE_DEDUCTION: i32 = 12;
pub(super) const EARLY_CLOSE_SUSPICION: i32 = 1;
pub(super) const DRAWER_SAVING: i32 = 1;
pub(super) const DRAWER_SUSPICION: i32 = 1;
pub(super) const OFFICE_PREP_SUSPICION: i32 = 1;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Shortcuts {
    pub closure: Option<super::seam::ClosureOutcome>,
    pub office_prep: bool,

    unwashed: u16,
}

impl Shortcuts {

    pub fn early(self) -> bool {
        self.closure.is_some_and(|result| result.early())
    }
    pub fn stash(&mut self, id: super::tools::ToolId) {
        self.unwashed |= 1 << id.dock();
    }
    pub fn dirty(self, id: super::tools::ToolId) -> bool {
        self.unwashed & (1 << id.dock()) != 0
    }
    pub fn dirty_count(self) -> i32 {
        self.unwashed.count_ones() as i32
    }
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ReportLines {
    pub patient_delta: i32,
    pub complication: Option<&'static str>,
    pub mistakes: u16,
    pub trauma: i32,
    pub fees: i32,
    pub suture_pairs: u32,
    pub sutures: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Invoice {
    pub lines: ReportLines,
    pub shortcuts: Shortcuts,
    pub payout: i32,
    pub supplies: i32,
    pub risk: i32,
    pub complaint: bool,
}

impl Decisions {
    pub fn quote(self, chart: PatientChart, fees: Fees) -> Invoice {
        let mut bill = Invoice { lines: Default::default(), shortcuts: Shortcuts::default(), payout: fees.base, supplies: self.path.cost(),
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
        bill.complaint |= self.reha_referral && chart.id.is_multiple_of(5);
        bill
    }
}

impl Invoice {
    pub fn net(self) -> i32 { self.payout - self.supplies }

    pub fn post(self, career: &mut Career) {
        career.receive(self.payout);
        career.spend(self.supplies);
        career.stock.spent += self.supplies;
        // The invoice is already on the clinic scale, including clean-work cooling.
        career.heat += self.risk;
        career.complaints += i32::from(self.complaint);
        career.successes += i32::from(!self.complaint);
        career.cases += 1;
    }
}
