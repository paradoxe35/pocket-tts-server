//! Hausa (Africa TTS): numbers, decimals ("digo", point) and percentages ("kashi 25 cikin ɗari",
//! 25 parts in a hundred). n2words orders Hausa thousands wrongly ("biyu dubu"), so the numbers are
//! spelled here.

use crate::language::{BASIC, Data, Language, strip_zeros};
use n2words::FormKind;

pub(crate) struct Hausa;

static DATA: Data = Data {
    point: "digo",
    percent: "kashi",
    ..BASIC
};

const UNITS: [&str; 10] = [
    "sifiri", "ɗaya", "biyu", "uku", "huɗu", "biyar", "shida", "bakwai", "takwas", "tara",
];
const TENS: [&str; 10] = [
    "", "goma", "ashirin", "talatin", "arba'in", "hamsin", "sittin", "saba'in", "tamanin",
    "casa'in",
];

fn below_hundred(n: u64) -> String {
    let (tens, units) = ((n / 10) as usize, (n % 10) as usize);
    match (tens, units) {
        (0, u) => UNITS[u].to_string(),
        (1, 0) => "goma".to_string(),
        (1, u) => format!("goma sha {}", UNITS[u]),
        (t, 0) => TENS[t].to_string(),
        (t, u) => format!("{} da {}", TENS[t], UNITS[u]),
    }
}

fn below_thousand(n: u64) -> Vec<String> {
    let mut parts = Vec::new();
    match n / 100 {
        0 => {}
        1 => parts.push("ɗari".to_string()),
        h => parts.push(format!("ɗari {}", UNITS[h as usize])),
    }
    if !n.is_multiple_of(100) {
        parts.push(below_hundred(n % 100));
    }
    parts
}

/// Units, "goma sha" for 11 to 19, Arabic tens, then "ɗari", "dubu" and "miliyan" before their
/// multiplier, which is left out for one ("ɗari", "dubu", "miliyan"), the parts joined with "da":
/// 1963 is "dubu da ɗari tara da sittin da uku".
/// Sources: https://www.languagesandnumbers.com/how-to-count-in-hausa/en/hau/ and
/// https://omniglot.com/language/numbers/hausa.htm. 90 is "casa'in", the headword of Wiktionary
/// (https://en.wiktionary.org/wiki/casa%27in, Standard Kano Hausa), whose alternative form is the
/// older loan "tis'in" that languagesandnumbers lists.
pub(crate) fn cardinal(n: u64) -> Option<String> {
    if n == 0 {
        return Some(UNITS[0].into());
    }
    if n >= 1_000_000_000 {
        return None;
    }
    let mut parts = Vec::new();
    for (scale, word) in [(1_000_000, "miliyan"), (1_000, "dubu")] {
        match n / scale % 1000 {
            0 => {}
            1 => parts.push(word.to_string()),
            count => parts.push(format!("{word} {}", below_thousand(count).join(" da "))),
        }
    }
    parts.extend(below_thousand(n % 1000));
    Some(parts.join(" da "))
}

impl Language for Hausa {
    fn data(&self) -> &'static Data {
        &DATA
    }

    fn spell(&self, kind: FormKind, digits: &str) -> Option<String> {
        match kind {
            FormKind::Cardinal => cardinal(strip_zeros(digits).parse().ok()?),
            _ => None,
        }
    }

    fn percent(&self, spoken: &str) -> Option<String> {
        Some(format!("kashi {spoken} cikin ɗari"))
    }
}
