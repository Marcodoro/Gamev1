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
    pub posture: Posture,
    pub head_accessory: HeadAccessory,
    pub primary_color: u32,
    pub accent_color: u32,
}

#[derive(Debug)]
pub(super) struct ComplicationBarks {
    pub vessel: &'static str,
    pub messy: &'static str,
}

#[derive(Debug)]
pub(super) struct CharacterDialogueSpec {
    pub intake_lines: [&'static str; 2],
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

// SCALABILITY: Stage 4 stores scars and prior outcomes per KnownVisitorId
// on admission. This shared profile is immutable and never holds run state.
#[derive(Debug)]
pub(super) struct PatientArchetype {
    pub id: &'static str,
    pub display_role_debug: &'static str,
    pub appearance: CharacterAppearanceSpec,
    pub dialogue: CharacterDialogueSpec,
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
            posture: BroadSlump,
            head_accessory: WorkCap,
            primary_color: 0x465964,
            accent_color: 0xb38a4b,
        },
        dialogue: CharacterDialogueSpec {
            intake_lines: [
                "Caught a pallet hook at the docks.",
                "Twenty minutes till shift. Just wrap it.",
            ],
            complication_barks: ComplicationBarks {
                vessel: "That's the good shirt. Get a clamp.",
                messy: "You're cutting this like shrink wrap.",
            },
            report_reaction_clean: "NEAT WORK. I CAN STILL CLOCK IN.",
            report_reaction_shortcut: "THE REST CAN WAIT TILL MY BREAK.",
            report_reaction_complication: "THERE GOES MY ATTENDANCE BONUS.",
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
            posture: RigidUpright,
            head_accessory: HighCollar,
            primary_color: 0x343b3e,
            accent_color: 0x77494b,
        },
        dialogue: CharacterDialogueSpec {
            intake_lines: [
                "A door caught me. Leave the name blank.",
                "Cash. Quick seal. Lose the carbon copy.",
            ],
            complication_barks: ComplicationBarks {
                vessel: "Keep your voice down. And stop that leak.",
                messy: "One discreet line was the arrangement.",
            },
            report_reaction_clean: "GOOD. NOW SHRED THE DUPLICATE.",
            report_reaction_shortcut: "QUICK AND QUIET. WE NEVER MET.",
            report_reaction_complication: "THE RECEPTIONIST HEARD THAT.",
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
            posture: HeavySlouch,
            head_accessory: Beanie,
            primary_color: 0x69705a,
            accent_color: 0x9ca19a,
        },
        dialogue: CharacterDialogueSpec {
            intake_lines: [
                "Kitchen slip. My cousin knows this place.",
                "She does inspections for County Health.",
            ],
            complication_barks: ComplicationBarks {
                vessel: "Oh. My cousin has a form for that.",
                messy: "She's always asking about straight cuts.",
            },
            report_reaction_clean: "I'LL TELL MY COUSIN YOU DO GOOD WORK.",
            report_reaction_shortcut: "DOES COUNTY KNOW ABOUT THOSE GAPS?",
            report_reaction_complication: "SHE'LL WANT THE DATE AND ROOM NUMBER.",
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
            posture: RigidUpright,
            head_accessory: ThickGlasses,
            primary_color: 0xb8b5a5,
            accent_color: 0x515e68,
        },
        dialogue: CharacterDialogueSpec {
            intake_lines: [
                "I slipped. The photos are time-stamped.",
                "Every stitch by the book, Doctor.",
            ],
            complication_barks: ComplicationBarks {
                vessel: "Recording the time of the bleed.",
                messy: "I'm adding that detour to the file.",
            },
            report_reaction_clean: "I'VE DELETED THE DRAFT COMPLAINT.",
            report_reaction_shortcut: "I COUNTED. SO WILL MY LAWYER.",
            report_reaction_complication: "KEEP THE ORIGINALS FOR DISCLOSURE.",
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
            posture: NervousLean,
            head_accessory: HeadBandage,
            primary_color: 0x957641,
            accent_color: 0x614d42,
        },
        dialogue: CharacterDialogueSpec {
            intake_lines: [
                "Bent fare meter. I tried fixing it.",
                "Easy on the thread. I'm paying cash.",
            ],
            complication_barks: ComplicationBarks {
                vessel: "You started that leak. It's on you.",
                messy: "That extra mileage better be free.",
            },
            report_reaction_clean: "DID I BUY THE WHOLE SPOOL?",
            report_reaction_shortcut: "THAT'S THE SHORT ROUTE. THANKS.",
            report_reaction_complication: "KNOCK OFF THE WAITING TIME.",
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
            posture: HeavySlouch,
            head_accessory: ThickGlasses,
            primary_color: 0x365958,
            accent_color: 0x899595,
        },
        dialogue: CharacterDialogueSpec {
            intake_lines: [
                "Forty hours awake. Walked into a cart.",
                "Hang on. Why are there two scalpels?",
            ],
            complication_barks: ComplicationBarks {
                vessel: "That's pulsatile. Oh. That's mine.",
                messy: "That wasn't in the demonstration.",
            },
            report_reaction_clean: "CAN I BORROW YOUR NOTES?",
            report_reaction_shortcut: "I'M FAIRLY SURE YOU MISSED A FEW.",
            report_reaction_complication: "WELL, I'M AWAKE NOW.",
        },
        behavior: CharacterBehaviorSpec {
            shortcut_suspicion: 1,
            clean_suspicion_delta: 0,
            complication_suspicion_bonus: 1,
            payout_multiplier: 0.95,
        },
    },
];
