//! Hausa (Africa TTS): numbers, decimals ("digo", point), percentages ("kashi 25 cikin ɗari", 25
//! parts in a hundred), naira amounts ("naira dubu biyar da kobo hamsin"), halves and quarters
//! ("biyu da rabi"), ranges ("zuwa"), dates ("ashirin da biyar ga watan Disamba, …") and clock
//! times. n2words orders Hausa thousands wrongly ("biyu dubu"), so the numbers are spelled here.
//!
//! A clock time is "ƙarfe" and the hour of the 12-hour clock, its minutes ("da minti goma", "da
//! kwata" for :15, "da rabi" for :30, and past the half the next hour less the rest: "ƙarfe shida
//! saura kwata" for 5:45, "ƙarfe biyar saura minti tara" for 4:51). The part of the day follows
//! when the clock is sure, with a leading zero, an hour of 0 or 13 to 24, "am" or "pm", or in a
//! range or a list of times with such a time: "na dare" to 4, "na safe" from 5 to 11, "na rana" from 12 to 15, "na
//! yamma" from 16 to 19, "na dare" from 20. "ƙarfe 14:00" is "ƙarfe biyu na rana", "ƙarfe 10:30"
//! "ƙarfe goma da rabi", "10:30 pm" "ƙarfe goma da rabi na dare" (the period at the end of "p.m."
//! stays only where it may end a sentence, as that of "etc." does). The books of the Bible are not
//! listed, so "3:16" is a time only after "ƙarfe", a day of the week or a word of `TIME_CUES`, at
//! the head of a range or a list after one, or before "am", "pm" or a part of the day; otherwise it
//! may be a chapter and verse ("Yohanna 3:16") and stays as written. After "ƙarfe" the word is not
//! repeated. A part of the day that is written ("ƙarfe 8:00 na safe", "ƙarfe 8:00 zuwa 10:00 na
//! dare") is not added again, and a range or a list it cannot say all of stays as written
//! ("ƙarfe 13:30 na safe"). A time before "minti" or "daƙiƙa" is a duration and stays as written.
//! Sources: https://www.teachyourselfhausa.com/telling-of-time.php ("Karfe uku da minti ishirin
//! da biyar", "Karfe biyar saura minti tara"),
//! https://wisc.pb.unizin.org/lctlresources/chapter/telling-time-in-hausa/ ("da rabi", "da
//! kwata", "saura kwata"), https://hausadictionary.com/time ("na safe" for the morning, "na rana"
//! from noon to 5 p.m., "na yamma" or "na dare" in the evening) and
//! https://elon.io/learn-hardcore-hausa/lexicon/569071 ("ƙarfe goma da rabi na dare"). Dates follow
//! the CLDR date format of Hausa ("d MMMM, y") and its month names
//! (https://www.localeplanet.com/icu/ha/index.html), read with "ga watan" (of the month).

use crate::language::{BASIC, Clock, ClockTime, Data, Language, strip_zeros};
use n2words::FormKind;

pub(crate) struct Hausa;

static DATA: Data = Data {
    basic: false,
    point: "digo",
    to: "zuwa",
    percent: "kashi",
    months: [
        "Janairu",
        "Faburairu",
        "Maris",
        "Afirilu",
        "Mayu",
        "Yuni",
        "Yuli",
        "Agusta",
        "Satumba",
        "Oktoba",
        "Nuwamba",
        "Disamba",
    ],
    time_words: &["ƙarfe", "karfe"],
    fractions: ["rabi", "", "", "kwata", ""],
    mixed_fractions: ["rabi", "", "", "kwata", ""],
    and: "da",
    scales: &["dubu", "miliyan", "biliyan"],
    // The naira and its kobo, https://en.wikipedia.org/wiki/Nigerian_naira.
    local_currencies: &[(&["₦", "NGN"], ["naira", "naira", "kobo", "kobo"])],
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

/// The words before which "10:30" is a time: the days of the week (CLDR), "daga" (from), "zuwa"
/// (to), "kafin" (before), "bayan" (after), "tun" (since), "misalin" and "wajen" (about).
const TIME_CUES: [&str; 13] = [
    "lahadi", "litinin", "talata", "laraba", "alhamis", "asabar", "daga", "zuwa", "kafin", "bayan",
    "tun", "misalin", "wajen",
];

/// Whether the part of the day "na {part}" may say the hour `hours` of the 24-hour clock, with the
/// hours around its edges that texts also give it ("ƙarfe ɗaya na safe", 1 a.m.).
fn fits(part: &str, hours: u64) -> bool {
    let h = hours % 24;
    match part {
        "safe" => h <= 11,
        "rana" => (11..=16).contains(&h),
        "yamma" => (15..=20).contains(&h),
        "dare" => h >= 18 || h <= 5,
        _ => false,
    }
}

/// Words after a time with which it is a duration ("3:45 minti").
const DURATION_WORDS: [&str; 4] = ["minti", "daƙiƙa", "dakika", "sakan"];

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

    /// "naira dubu biyar": the currency first.
    fn amount_main(&self, number: &str, unit: &str) -> String {
        format!("{unit} {number}")
    }

    /// "naira miliyan biyu".
    fn amount_scale(&self, number: &str, scale: &str, plural: &str) -> String {
        format!("{plural} {scale} {number}")
    }

    fn amount_cents(&self, main: &str, cents: &str, minor: &str) -> String {
        format!("{main} da {minor} {cents}")
    }

    /// "ashirin da biyar ga watan Disamba, dubu da ɗari tara da sittin da biyar".
    fn date(&self, day: u64, month: u64, year: &str, _: &str) -> Option<String> {
        Some(format!(
            "{} ga watan {}, {}",
            self.cardinal(&day.to_string())?,
            self.month_name(month)?,
            self.cardinal(year)?
        ))
    }

    /// The Hausa clock, see the module documentation.
    fn clock_time(&self, clock: &Clock) -> Option<(String, usize)> {
        let time = clock.time();
        let cue = |word: &str| {
            let word = word.to_lowercase();
            ["ƙarfe", "karfe"].contains(&word.as_str()) || TIME_CUES.contains(&word.as_str())
        };
        let karfe = |word: &str| ["ƙarfe", "karfe"].contains(&word.to_lowercase().as_str());
        if DURATION_WORDS.contains(&time.next_word().as_str()) {
            return None;
        }
        let hours: Vec<(u64, bool)> = clock
            .times
            .iter()
            .map(ClockTime::hours24)
            .collect::<Option<_>>()?;
        let sure = hours.iter().any(|(_, sure)| *sure);
        let parts = clock.written(|time| {
            let following = time.after.to_lowercase();
            ["safe", "rana", "yamma", "dare"].into_iter().find(|part| {
                following
                    .strip_prefix(" na ")
                    .and_then(|rest| rest.strip_prefix(part))
                    .is_some_and(|end| !end.starts_with(char::is_alphabetic))
            })
        });
        let written = parts.iter().any(Option::is_some);
        if !cue(clock.previous) && !cue(clock.first_previous) && time.half().is_none() && !written {
            return None;
        }
        // A part of the day that is written must fit every time of the range or list.
        let fit = hours.iter().zip(&parts).all(|((h, sure), part)| {
            part.is_none_or(|part| fits(part, *h) || (!sure && fits(part, h + 12)))
        });
        if !fit {
            return None;
        }
        let (h, _) = hours[clock.index];
        let hour = |h: u64| cardinal((h + 11) % 12 + 1);
        let spoken = match clock.minutes {
            0 => hour(h)?,
            15 => format!("{} da kwata", hour(h)?),
            30 => format!("{} da rabi", hour(h)?),
            m @ 1..=30 => format!("{} da minti {}", hour(h)?, cardinal(m)?),
            45 => format!("{} saura kwata", hour(h + 1)?),
            m => format!("{} saura minti {}", hour(h + 1)?, cardinal(60 - m)?),
        };
        let spoken = if sure && !written {
            let part = match h % 24 {
                5..=11 => "safe",
                12..=15 => "rana",
                16..=19 => "yamma",
                _ => "dare",
            };
            format!("{spoken} na {part}")
        } else {
            spoken
        };
        let spoken = if karfe(clock.previous) {
            spoken
        } else {
            format!("ƙarfe {spoken}")
        };
        Some((spoken, time.half().map_or(0, |(_, taken)| taken)))
    }
}
