//! Persistent data is a checkpoint at the desk or at shift settlement.
//! The live physics world deliberately never gets serialized.
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

#[derive(Clone, Debug, PartialEq)]
pub struct Career {
    pub hard: bool,
    pub seed: u32,
    pub day: i32,
    pub cases: i32,
    pub cash: i32,
    pub rep: i32,
    pub heat: i32,
    pub care: bool,
    pub medical: i32,
    pub admin: i32,
    pub assistant: bool,
    pub mia_worked: bool,
    pub calibrated: bool,
    pub deal: bool,
    pub contacts: i32,
    pub receipts: i32,
    pub expenses: i32,
    pub fines: i32,
    pub successes: i32,
    pub assigned: bool,
}

impl Career {
    pub fn new(hard: bool) -> Self {
        Self {
            hard,
            seed: 0,
            day: 1,
            cases: 0,
            cash: if hard { 110 } else { 165 },
            rep: 65,
            heat: 0,
            care: true,
            medical: 0,
            admin: 0,
            assistant: false,
            mia_worked: false,
            calibrated: false,
            deal: false,
            contacts: 0,
            receipts: 0,
            expenses: 0,
            fines: 0,
            successes: 0,
            assigned: false,
        }
    }
    pub fn bills(&self) -> i32 {
        self.rent() + self.wages()
    }
    pub fn rent(&self) -> i32 {
        if self.hard { 180 } else { 145 }
    }
    pub fn wages(&self) -> i32 {
        125 + if self.assistant || self.mia_worked {
            42
        } else {
            0
        }
    }
    pub fn lost(&self) -> bool {
        self.rep <= 0 || self.cash < 0
    }
    pub fn rank(&self) -> &'static str {
        match (self.care, self.medical, self.admin) {
            (true, 0..=1, _) | (false, _, 0..=1) => "Aushilfe",
            (true, 2..=5, _) => "OP-Pflege",
            (true, _, _) => "OP-Leitung",
            (false, _, 2..=5) => "Disposition",
            _ => "Direktion",
        }
    }
    pub fn can_hire(&self) -> bool {
        self.medical.max(self.admin) >= 2
    }
    pub fn risk_limit(&self) -> i32 {
        if self.hard { 65 } else { 80 }
    }
    pub fn risk(&self, n: i32) -> i32 {
        let discount = if !self.care { 5 + self.admin.min(6) } else { 0 };
        (n - discount).max(0)
    }
    pub fn add_heat(&mut self, n: i32) {
        self.heat = (self.heat + self.risk(n)).clamp(0, 200);
    }
    pub fn receive(&mut self, n: i32) {
        self.cash += n;
        self.receipts += n;
    }
    pub fn spend(&mut self, n: i32) {
        self.cash -= n;
        self.expenses += n;
    }
    pub fn deal_value(&self) -> i32 {
        65 + self.contacts.min(3) * 25
    }
    pub fn trade(&mut self) {
        if self.deal {
            return;
        }
        self.receive(self.deal_value());
        self.add_heat(38 + self.contacts.min(3) * 5);
        self.contacts += 1;
        self.deal = true;
    }
    pub fn finish_day(&mut self) {
        self.cash -= self.bills();
        if self.heat >= self.risk_limit() {
            self.fines = 155 + self.heat;
            self.cash -= self.fines;
            self.rep = (self.rep - 17).max(0);
            self.heat = 22;
        } else {
            self.heat = (self.heat - 14).max(0);
        }
    }
    pub fn next_day(&mut self) {
        self.day += 1;
        self.cases = 0;
        self.receipts = 0;
        self.expenses = 0;
        self.fines = 0;
        self.successes = 0;
        self.deal = false;
        self.assigned = false;
        self.mia_worked = false;
    }

    fn encode(&self) -> String {
        let data = [
            self.hard as i32,
            self.day,
            self.cases,
            self.cash,
            self.rep,
            self.heat,
            self.care as i32,
            self.medical,
            self.admin,
            // In older checkpoints this field was just 0/1.
            self.assistant as i32 + 2 * self.mia_worked as i32,
            self.calibrated as i32,
            self.deal as i32,
            self.contacts,
            self.receipts,
            self.expenses,
            self.fines,
            self.successes,
            self.assigned as i32,
        ];
        format!(
            "KLEMM-2 {} {}\n",
            self.seed,
            data.map(|v| v.to_string()).join(" ")
        )
    }
    fn parse(s: &str) -> Option<Self> {
        let mut words = s.split_whitespace();
        let seed = match words.next()? {
            "KLEMM-1" => 0,
            "KLEMM-2" => words.next()?.parse().ok()?,
            _ => return None,
        };
        let mut v = [0; 18];
        for i in &mut v {
            *i = words.next()?.parse::<i32>().ok()?;
        }
        if words.next().is_some()
            || v.iter().any(|&i| !(-2000..=100_000_000).contains(&i))
            || v.iter().enumerate().any(|(i, &n)| i != 3 && n < 0)
            || v[1] == 0
            || v[2] > 3
            || v[4] > 100
            || v[5] > 200
            || v[16] > v[2]
            || v[9] > 3
            || [0, 6, 10, 11, 17].iter().any(|&i| v[i] > 1)
            || (v[2] > 0 && v[17] == 0)
        {
            return None;
        }
        Some(Self {
            hard: v[0] != 0,
            seed,
            day: v[1],
            cases: v[2],
            cash: v[3],
            rep: v[4],
            heat: v[5],
            care: v[6] != 0,
            medical: v[7],
            admin: v[8],
            assistant: v[9] & 1 != 0,
            mia_worked: v[9] & 2 != 0,
            calibrated: v[10] != 0,
            deal: v[11] != 0,
            contacts: v[12],
            receipts: v[13],
            expenses: v[14],
            fines: v[15],
            successes: v[16],
            assigned: v[17] != 0,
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
