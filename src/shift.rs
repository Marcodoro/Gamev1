//! A saved career seed gives every night a stable hand of three different cases.
use std::time::{SystemTime, UNIX_EPOCH};
pub fn new_seed() -> u32 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    mix(now.as_nanos() as u32 ^ now.as_secs() as u32 ^ std::process::id()).max(1)
}
pub fn mix(mut v: u32) -> u32 {
    v = (v ^ (v >> 16)).wrapping_mul(0x7feb352d);
    v = (v ^ (v >> 15)).wrapping_mul(0x846ca68b);
    v ^ (v >> 16)
}
pub fn draw(seed: u32, day: i32, key: u32) -> usize {
    mix(seed ^ mix(day as u32) ^ mix(key + 1)) as usize
}
pub fn queue(seed: u32, day: i32) -> [usize; 3] {
    let draw = |i| draw(seed, day, i);
    let glass = 2 * (draw(0) % 3);
    let bone = 2 * (draw(1) % 3) + 1;
    let serum = 6 + draw(2) % 2;
    let cold = 8 + draw(3) % 2;
    let (a, b) = if draw(4) % 2 == 0 {
        (glass, bone)
    } else {
        (bone, glass)
    };
    // Keep at least one diagnostic case. The first night always includes the syringe.
    let mut cases = match draw(5) % 4 {
        0 => [a, b, serum],
        1 if day > 1 => [a, b, cold],
        _ => [a, serum, cold],
    };
    // The diagnostic slot stays intact. Only replace a nonessential slot.
    if weighted(seed, day, 0, 9, &[42, 35, 23]) != 0 {
        let i = if matches!(cases[1], 6 | 7) { 2 } else { 1 };
        cases[i] = 10 + weighted(seed, day, 0, 10, &[38, 18, 22, 22]);
    }
    cases.swap(2, draw(6) % 3);
    cases.swap(1, draw(7) % 2);
    cases
}
// Independent streams keep the patient's story stable across retries and UI previews.
pub fn weighted(seed: u32, day: i32, slot: i32, stream: u32, weights: &[u32]) -> usize {
    let total: u32 = weights.iter().sum();
    let mut ticket = draw(seed, day, 400 + stream * 4 + slot as u32) as u32 % total;
    for (i, &w) in weights.iter().enumerate() {
        if ticket < w {
            return i;
        }
        ticket -= w;
    }
    unreachable!()
}
