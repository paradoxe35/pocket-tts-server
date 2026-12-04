//! Tigrinya (Africa TTS), in Ge'ez script as its G2P table reads it: numbers, decimals ("ነጥቢ",
//! point, the decimals digit by digit) and percentages ("ሚእታዊት"). "ሓደ" (one) is the masculine
//! form, the one compounds use; a feminine noun after a lone "1" would need "ሓንቲ".

use crate::language::{BASIC, Data, Language, strip_zeros};
use n2words::FormKind;

pub(crate) struct Tigrinya;

static DATA: Data = Data {
    point: "ነጥቢ",
    percent: "ሚእታዊት",
    ..BASIC
};

const UNITS: [&str; 10] = [
    "ዜሮ",
    "ሓደ",
    "ክልተ",
    "ሰለስተ",
    "ኣርባዕተ",
    "ሓሙሽተ",
    "ሽዱሽተ",
    "ሸውዓተ",
    "ሸሞንተ",
    "ትሽዓተ",
];
const TENS: [&str; 10] = [
    "",
    "ዓሰርተ",
    "ዕስራ",
    "ሰላሳ",
    "ኣርብዓ",
    "ሓምሳ",
    "ሱሳ",
    "ሰብዓ",
    "ሰማንያ",
    "ቴስዓ",
];
const HUNDRED: &str = "ሚእቲ";

/// The parts added up to make a number below a thousand: 118 is "ሚእቲ" and "ዓሰርተ ሸሞንተ", 25 is
/// "ዕስራ" and "ሓሙሽተ". A teen is one part.
fn below_thousand(n: u64, parts: &mut Vec<String>) {
    match n / 100 {
        0 => {}
        1 => parts.push(HUNDRED.to_string()),
        h => parts.push(format!("{} {HUNDRED}", UNITS[h as usize])),
    }
    let (tens, units) = ((n % 100 / 10) as usize, (n % 10) as usize);
    match tens {
        0 => {}
        1 if units > 0 => parts.push(format!("{} {}", TENS[1], UNITS[units])),
        t => parts.push(TENS[t].to_string()),
    }
    if units > 0 && tens != 1 {
        parts.push(UNITS[units].to_string());
    }
}

/// The parts joined: alone as they are, or each ending with the conjunction "-ን" when there are
/// several, "ሚእቲ" becoming "ሚእትን".
fn join(parts: Vec<String>) -> String {
    if parts.len() == 1 {
        return parts.into_iter().next().unwrap_or_default();
    }
    parts
        .iter()
        .map(|part| match part.strip_suffix(HUNDRED) {
            Some(head) => format!("{head}ሚእትን"),
            None => format!("{part}ን"),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Units, "ዓሰርተ" and the unit for 11 to 19, the tens, then the multiplier before "ሚእቲ"
/// (hundred, said alone for one hundred), "ሽሕ" (thousand), "ሚልዮን" (million) and "ቢልዮን"
/// (billion); every part of a compound takes "-ን" (and): 2023 is "ክልተ ሽሕን ዕስራን ሰለስተን", and
/// 25,000 "ዕስራን ሓሙሽተን ሽሕ". Source: F. Gaim and I. Tesfamariam, "Tigrinya Number
/// Verbalization: Rules, Algorithm, and Implementation", https://arxiv.org/abs/2601.03403 (2026),
/// whose 7,894,321 is "ሸውዓተ ሚልዮንን ሸሞንተ ሚእትን ቴስዓን ኣርባዕተን ሽሕን ሰለስተ ሚእትን ዕስራን ሓደን".
pub(crate) fn cardinal(n: u64) -> Option<String> {
    if n == 0 {
        return Some(UNITS[0].into());
    }
    if n >= 1_000_000_000_000 {
        return None;
    }
    let mut parts = Vec::new();
    for (scale, word) in [(1_000_000_000, "ቢልዮን"), (1_000_000, "ሚልዮን"), (1_000, "ሽሕ")]
    {
        match n / scale % 1000 {
            0 => {}
            1 => parts.push(format!("{} {word}", UNITS[1])),
            count => {
                let mut multiplier = Vec::new();
                below_thousand(count, &mut multiplier);
                parts.push(format!("{} {word}", join(multiplier)));
            }
        }
    }
    below_thousand(n % 1000, &mut parts);
    Some(join(parts))
}

impl Language for Tigrinya {
    fn data(&self) -> &'static Data {
        &DATA
    }

    fn spell(&self, kind: FormKind, digits: &str) -> Option<String> {
        match kind {
            FormKind::Cardinal => cardinal(strip_zeros(digits).parse().ok()?),
            _ => None,
        }
    }
}
