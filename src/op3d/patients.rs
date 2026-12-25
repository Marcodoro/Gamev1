//! Scheduled people. Wardrobe, lines and terms travel together from chair to receipt.
use super::{patient::Dice, procedure::ProcedureSummary};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Posture {
    #[default]
    Neutral,
    BroadSlump,
    RigidUpright,
    NervousLean,
    HeavySlouch,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum HeadAccessory {
    #[default]
    None,
    WorkCap,
    ThickGlasses,
    HighCollar,
    HeadBandage,
    Beanie,
}

// SCALABILITY: Stage 3 WalkInArchetype and disguised UndercoverOfficer share
// these two public-facing specs. Never pass a hidden visitor role to the rig.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CharacterAppearanceSpec {
    pub idle: IdleSpec,
    pub posture: Posture,
    pub head_accessory: HeadAccessory,
    pub primary_color: u32,
    pub accent_color: u32,
    pub wristwatch: bool,
}

// Milliseconds and milliradians. Zero period holds the rest pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct IdleSpec {
    pub period_ms: u16,
    pub nod_mrad: i16,
    pub tilt_mrad: i16,
}

#[derive(Debug)]
pub(super) struct ComplicationBarks {
    pub vessel: &'static str,
    pub messy: &'static str,
}

#[derive(Debug)]
pub(super) struct CharacterDialogueSpec {
    pub intake_lines: [&'static str; 2],
    pub waiting_lines: [&'static str; 3],
    pub complication_barks: ComplicationBarks,
    pub report_reaction_clean: &'static str,
    pub report_reaction_shortcut: &'static str,
    pub report_reaction_complication: &'static str,
}

impl CharacterDialogueSpec {
    pub fn report(&self, summary: &ProcedureSummary) -> &'static str {
        if summary.incident() {
            self.report_reaction_complication
        } else if summary.shortcuts.early() {
            self.report_reaction_shortcut
        } else {
            self.report_reaction_clean
        }
    }
}

// SCALABILITY: Stage 2B keeps these terms on the base procedure. Material
// costs and daily policy compose at settlement, never in the character rig.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CharacterBehaviorSpec {
    pub shortcut_suspicion: i32,
    pub clean_suspicion_delta: i32,
    pub complication_suspicion_bonus: i32,
    pub payout_multiplier: f32,
}

impl CharacterBehaviorSpec {
    pub fn payout(self, base: i32) -> i32 {
        (base as f32 * self.payout_multiplier).round() as i32
    }

    pub fn suspicion(self, summary: &ProcedureSummary, otherwise_clean: bool) -> i32 {
        let early = summary.shortcuts.early();
        let full = summary.shortcuts.closure.is_some_and(|c| {
            !c.early() && c.pairs_required > 0 && c.pairs_done == c.pairs_required
        });
        if full
            && otherwise_clean
            && !summary.incident()
            && !summary.shortcuts.office_prep
            && summary.shortcuts.dirty_count() == 0
        {
            return self.clean_suspicion_delta;
        }
        i32::from(early) * self.shortcut_suspicion
            + i32::from(summary.incident()) * self.complication_suspicion_bonus
    }
}

/// Only seated patients use these larger gestures. Exam and OP retain IdleSpec.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WaitingGesture {
    NeckStretch,
    CheckWatch,
    KneeBounce,
    DoubleTake,
    Fidget,
    Doze,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct WaitingSpec {
    pub gesture: WaitingGesture,
    pub glance_period: f32,
    pub tap_hz: f32,
}

// SCALABILITY: Stage 4 stores scars and prior outcomes per KnownVisitorId
// on admission. This shared profile is immutable and never holds run state.
#[derive(Debug)]
pub(super) struct PatientArchetype {
    pub id: &'static str,
    pub display_role_debug: &'static str,
    pub appearance: CharacterAppearanceSpec,
    pub dialogue: CharacterDialogueSpec,
    pub waiting: WaitingSpec,
    pub behavior: CharacterBehaviorSpec,
}
pub(super) type CharacterProfile = &'static PatientArchetype;

pub(super) fn pick(seed: u64, allowed: impl Fn(CharacterProfile) -> bool) -> CharacterProfile {
    let start = Dice(seed ^ 0x94df_06b2_d5c7_1183).next() as usize % PATIENTS.len();
    (0..PATIENTS.len())
        .map(|i| &PATIENTS[(start + i) % PATIENTS.len()])
        .find(|&p| allowed(p))
        .unwrap_or(&PATIENTS[start])
}

pub(super) fn seeded(seed: u64) -> CharacterProfile {
    pick(seed, |_| true)
}

use HeadAccessory::*;
use Posture::*;

pub(super) static PATIENTS: &[PatientArchetype] = &[
    PatientArchetype {
        id: "dockhand",
        display_role_debug: "NIGHT DOCKHAND",
        appearance: CharacterAppearanceSpec {
            idle: IdleSpec {
                period_ms: 1820,
                nod_mrad: 49,
                tilt_mrad: 22,
            },
            posture: BroadSlump,
            head_accessory: WorkCap,
            primary_color: 0x465964,
            accent_color: 0xb38a4b,
            wristwatch: false,
        },
        waiting: WaitingSpec {
            gesture: WaitingGesture::NeckStretch,
            glance_period: 5.9,
            tap_hz: 1.3,
        },
        dialogue: CharacterDialogueSpec {
            waiting_lines: [
                "I WAS DUE ON THE DOCKS LAST TUESDAY.",
                "THE FORKLIFT GOT SEEN FIRST.",
                "MY REPLACEMENT JUST CLOCKED OUT.",
            ],
            intake_lines: [
                "A forklift failed its eye test.",
                "Wrap me quick. I'm training it at six.",
            ],
            complication_barks: ComplicationBarks {
                vessel: "That's my only hi-vis shirt!",
                messy: "You need a spotter for that turn.",
            },
            report_reaction_clean: "BEAUTIFUL. NOW I'M LATE.",
            report_reaction_shortcut: "CLOCKED IN WITH A MINUTE TO SPARE.",
            report_reaction_complication: "GOOD NEWS. I QUALIFY FOR A BREAK.",
        },
        behavior: CharacterBehaviorSpec {
            shortcut_suspicion: 0,
            clean_suspicion_delta: 0,
            complication_suspicion_bonus: 0,
            payout_multiplier: 1.0,
        },
    },
    PatientArchetype {
        id: "fixer_suit",
        display_role_debug: "FIXER",
        appearance: CharacterAppearanceSpec {
            idle: IdleSpec {
                period_ms: 0,
                nod_mrad: 0,
                tilt_mrad: 0,
            },
            posture: RigidUpright,
            head_accessory: HighCollar,
            primary_color: 0x343b3e,
            accent_color: 0x77494b,
            wristwatch: true,
        },
        waiting: WaitingSpec {
            gesture: WaitingGesture::CheckWatch,
            glance_period: 4.6,
            tap_hz: 2.1,
        },
        dialogue: CharacterDialogueSpec {
            waiting_lines: [
                "EVEN THE CLOCK HAS A WITNESS.",
                "I PAID THE METER UNDER A FALSE NAME.",
                "HOW LONG DO YOU KEEP THE TAPES?",
            ],
            intake_lines: [
                "The paper shredder knows too much.",
                "No names. Cash. Two stitches. I'm gone.",
            ],
            complication_barks: ComplicationBarks {
                vessel: "Even the mop will need hush money.",
                messy: "That's starting to look like a signature.",
            },
            report_reaction_clean: "A PERFECT SEAM. NOW EAT THE RECEIPT.",
            report_reaction_shortcut: "FAST. DISCREET. WHO ARE YOU AGAIN?",
            report_reaction_complication: "I'M ADDING THE MOP TO THE PAYROLL.",
        },
        behavior: CharacterBehaviorSpec {
            shortcut_suspicion: 0,
            clean_suspicion_delta: 0,
            complication_suspicion_bonus: 1,
            payout_multiplier: 1.25,
        },
    },
    PatientArchetype {
        id: "connected_local",
        display_role_debug: "COUNTY COUSIN",
        appearance: CharacterAppearanceSpec {
            idle: IdleSpec {
                period_ms: 4170,
                nod_mrad: 105,
                tilt_mrad: 32,
            },
            posture: HeavySlouch,
            head_accessory: Beanie,
            primary_color: 0x69705a,
            accent_color: 0x9ca19a,
            wristwatch: false,
        },
        waiting: WaitingSpec {
            gesture: WaitingGesture::KneeBounce,
            glance_period: 5.2,
            tap_hz: 1.65,
        },
        dialogue: CharacterDialogueSpec {
            waiting_lines: [
                "MY COUSIN LOVES A LONG WAIT. MORE NOTES.",
                "DO I COUNT THE CEILING TILES OR THE GAPS?",
                "COUNTY SAYS TO KEEP MY TICKET.",
            ],
            intake_lines: [
                "I opened a can with another can.",
                "My cousin audits clinics for County.",
            ],
            complication_barks: ComplicationBarks {
                vessel: "Hang on. She has a form for fountains.",
                messy: "Ooh. She circles those in red.",
            },
            report_reaction_clean: "MY COUSIN SAYS YOU CAN USE HER AS A REFERENCE.",
            report_reaction_shortcut: "SHE'S ASKING IF YOU RAN OUT OF STRING.",
            report_reaction_complication: "SHE'S TYPING. SHE'S STILL TYPING.",
        },
        behavior: CharacterBehaviorSpec {
            shortcut_suspicion: 2,
            clean_suspicion_delta: -1,
            complication_suspicion_bonus: 1,
            payout_multiplier: 1.0,
        },
    },
    PatientArchetype {
        id: "litigious_vip",
        display_role_debug: "LITIGIOUS VIP",
        appearance: CharacterAppearanceSpec {
            idle: IdleSpec {
                period_ms: 2850,
                nod_mrad: 0,
                tilt_mrad: 12,
            },
            posture: RigidUpright,
            head_accessory: ThickGlasses,
            primary_color: 0xb8b5a5,
            accent_color: 0x515e68,
            wristwatch: false,
        },
        waiting: WaitingSpec {
            gesture: WaitingGesture::DoubleTake,
            glance_period: 3.65,
            tap_hz: 1.45,
        },
        dialogue: CharacterDialogueSpec {
            waiting_lines: [
                "THE TIMESTAMP IS DOING ALL THE WORK.",
                "IS THIS CHAIR LICENSED?",
                "MY LAWYER JUST WENT TO LUNCH.",
            ],
            intake_lines: [
                "I tripped over a wet floor sign.",
                "I'm filming. Every stitch, please.",
            ],
            complication_barks: ComplicationBarks {
                vessel: "Exhibit B is getting on Exhibit A.",
                messy: "My lawyer just unmuted.",
            },
            report_reaction_clean: "I REGRET TO INFORM YOU I AM SATISFIED.",
            report_reaction_shortcut: "I COUNTED. SO DID THE COURT REPORTER.",
            report_reaction_complication: "MY LAWYER HAS CANCELLED HIS HOLIDAY.",
        },
        behavior: CharacterBehaviorSpec {
            shortcut_suspicion: 2,
            clean_suspicion_delta: -1,
            complication_suspicion_bonus: 1,
            payout_multiplier: 1.35,
        },
    },
    PatientArchetype {
        id: "cheapskate_cab",
        display_role_debug: "CAB DRIVER",
        appearance: CharacterAppearanceSpec {
            idle: IdleSpec {
                period_ms: 365,
                nod_mrad: 12,
                tilt_mrad: 35,
            },
            posture: NervousLean,
            head_accessory: HeadBandage,
            primary_color: 0x957641,
            accent_color: 0x614d42,
            wristwatch: false,
        },
        waiting: WaitingSpec {
            gesture: WaitingGesture::Fidget,
            glance_period: 3.15,
            tap_hz: 3.2,
        },
        dialogue: CharacterDialogueSpec {
            waiting_lines: [
                "METER'S STILL RUNNING, DOC.",
                "EVEN MY CAB HAS A WAITING LIMIT.",
                "IS PARKING PART OF THE TREATMENT?",
            ],
            intake_lines: [
                "The cab meter bit me. Still running.",
                "Easy on the thread. I'm paying cash.",
            ],
            complication_barks: ComplicationBarks {
                vessel: "I don't pay for leaks you install.",
                messy: "Scenic route? On my tab?",
            },
            report_reaction_clean: "DID I BUY THE WHOLE SPOOL?",
            report_reaction_shortcut: "STRAIGHT THERE. NO DETOURS. FIVE STARS.",
            report_reaction_complication: "THAT'S COMING OFF YOUR TIP.",
        },
        behavior: CharacterBehaviorSpec {
            shortcut_suspicion: 0,
            clean_suspicion_delta: 0,
            complication_suspicion_bonus: 0,
            payout_multiplier: 0.85,
        },
    },
    PatientArchetype {
        id: "med_student",
        display_role_debug: "MED STUDENT",
        appearance: CharacterAppearanceSpec {
            idle: IdleSpec {
                period_ms: 515,
                nod_mrad: 32,
                tilt_mrad: 14,
            },
            posture: HeavySlouch,
            head_accessory: ThickGlasses,
            primary_color: 0x365958,
            accent_color: 0x899595,
            wristwatch: false,
        },
        waiting: WaitingSpec {
            gesture: WaitingGesture::Doze,
            glance_period: 6.8,
            tap_hz: 1.05,
        },
        dialogue: CharacterDialogueSpec {
            waiting_lines: [
                "WAKE ME WHEN I'M THE PATIENT.",
                "I JUST DREAMT I PASSED ANATOMY.",
                "DOES THIS COUNT AS A ROTATION?",
            ],
            intake_lines: [
                "Fell asleep in a revolving door.",
                "Forty hours up. I still count stitches.",
            ],
            complication_barks: ComplicationBarks {
                vessel: "I know that pulse. It's mine.",
                messy: "Is that on the exam? Please say no.",
            },
            report_reaction_clean: "CAN I SHADOW YOU FROM DOWN HERE?",
            report_reaction_shortcut: "ARE THE OTHER STITCHES HOMEWORK?",
            report_reaction_complication: "FIRST TIME I'VE BEEN MY OWN CASE STUDY.",
        },
        behavior: CharacterBehaviorSpec {
            shortcut_suspicion: 1,
            clean_suspicion_delta: 0,
            complication_suspicion_bonus: 1,
            payout_multiplier: 0.95,
        },
    },
];

#[test]
fn scripts_fit_the_native_strips_and_every_head_has_its_own_rhythm() {
    assert_eq!(PATIENTS.len(), 6);
    for (i, p) in PATIENTS.iter().enumerate() {
        let d = &p.dialogue;
        let idle = p.appearance.idle;
        for previous in &PATIENTS[..i] {
            assert_ne!(idle, previous.appearance.idle);
            assert_ne!(d.intake_lines, previous.dialogue.intake_lines);
        }
        assert_eq!(
            idle.period_ms == 0,
            idle.nod_mrad == 0 && idle.tilt_mrad == 0
        );
        for line in d.intake_lines {
            assert!(!line.is_empty() && line.len() <= 40, "{line}");
        }
        for line in [d.complication_barks.vessel, d.complication_barks.messy] {
            assert!(!line.is_empty() && line.len() <= 46, "{line}");
        }
        let reactions = [
            d.report_reaction_clean,
            d.report_reaction_shortcut,
            d.report_reaction_complication,
        ];
        for (i, line) in reactions.iter().enumerate() {
            assert!(!line.is_empty() && !reactions[..i].contains(line));
        }
    }
}
