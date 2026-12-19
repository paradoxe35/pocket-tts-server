//! Yoruba (Africa TTS). Yoruba counts by twenties with subtraction (45 is "àrùndínláàádọ́ta",
//! fifty less five) and has several ways to say numbers past a hundred (150 is "àádọ́jọ" or
//! "ọgọ́rùn ó lé àádọ́ta"): only whole numbers up to 100 are spelled. Times, dates, amounts and
//! percentages stay as written: a number after a noun takes another form ("aago mẹ́wàá", ten
//! o'clock; "ìṣẹ́jú márùn-ún", five minutes), whose tones the sources do not agree on, and years
//! and amounts are mostly past a hundred.
//! Sources: https://omniglot.com/language/time/yoruba.htm and
//! https://africa.uga.edu/Yoruba/unit_11/tellingtime.html ("agogo" and "aago", "ààbọ̀" and "abọ").
//!
//! n2words is not used: it reads 60 and 80 "ogóta" and "ogórin" (ọgọ́ta, ọgọ́rin), and splits
//! the compounds ("ọ̀kan lé lógún" for ọ̀kànlélógún).

use crate::language::{BASIC, Data, Language, strip_zeros};
use n2words::FormKind;

pub(crate) struct Yoruba;

static DATA: Data = Data { max: 100, ..BASIC };

const UNITS: [&str; 11] = [
    "òdo",
    "ọ̀kan",
    "èjì",
    "ẹ̀ta",
    "ẹ̀rin",
    "àrún",
    "ẹ̀fà",
    "èje",
    "ẹ̀jọ",
    "ẹ̀sán",
    "ẹ̀wá",
];
/// The units 1 to 5 inside a compound, low tone: "ẹ̀tàlá", "ẹ̀rìndínlógún", "àrùndín…".
const BOUND: [&str; 6] = ["", "ọ̀kàn", "èjì", "ẹ̀tà", "ẹ̀rìn", "àrùn"];
/// 20 to 100, and their form after "lé" (plus) and "dín" (less).
const TENS: [(&str, &str); 9] = [
    ("ogún", "lógún"),
    ("ọgbọ̀n", "lọ́gbọ̀n"),
    ("ogójì", "lógójì"),
    ("àádọ́ta", "láàádọ́ta"),
    ("ọgọ́ta", "lọ́gọ́ta"),
    ("àádọ́rin", "láàádọ́rin"),
    ("ọgọ́rin", "lọ́gọ́rin"),
    ("àádọ́rùn", "láàádọ́rùn"),
    ("ọgọ́rùn", "lọ́gọ́rùn"),
];

/// 0 to 100: 11 to 14 are "ẹ̀tàlá" (three on ten); a unit 1 to 4 is added to the ten below
/// ("ọ̀kànlélógún", one on twenty), 5 to 9 are taken from the ten above ("ẹ̀rìndínlọ́gbọ̀n",
/// thirty less four); 15 and 25 are "ẹ̀ẹ́dógún" and "ẹ̀ẹ́dọ́gbọ̀n".
/// Sources: https://en.wikipedia.org/wiki/Yoruba_numerals (units, 11 to 19, the tens, 15, 25 and
/// 28 "eéjìdínlọ́gbọ̀n") and the list of 1 to 100 at
/// https://www.withinnigeria.com/piece/2024/10/26/numbers-in-yoruba-onka-yoruba-1-to-200/
/// ("mẹ́tàlélógún", "márùndínlọ́gọ́ta", "mọ́kànlélọ́gọ́rin", in the counting form with "m").
pub(crate) fn cardinal(n: u64) -> Option<String> {
    let n = usize::try_from(n).ok()?;
    let tens = |n: usize| TENS[n / 10 - 2];
    Some(match n {
        0..=10 => UNITS[n].to_string(),
        11..=14 => format!("{}lá", BOUND[n - 10]),
        15 => "ẹ̀ẹ́dógún".to_string(),
        25 => "ẹ̀ẹ́dọ́gbọ̀n".to_string(),
        16..=19 => format!("{}dínlógún", BOUND[20 - n]),
        _ if n > 100 => return None,
        _ if n % 10 == 0 => tens(n).0.to_string(),
        _ if n % 10 < 5 => format!("{}lé{}", BOUND[n % 10], tens(n - n % 10).1),
        _ => format!("{}dín{}", BOUND[10 - n % 10], tens(n + 10 - n % 10).1),
    })
}

impl Language for Yoruba {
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
