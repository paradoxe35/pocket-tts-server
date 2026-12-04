//! German.

use crate::normalize::language::{BASIC, Data, Language, abbreviations, strip_zeros};

pub struct German;

static DATA: Data = Data {
    n2words: "de",
    basic: false,
    decimal: ',',
    groups: &['.', ' ', '\u{a0}', '\u{202f}'],
    point: "Komma",
    fraction_by_digit: false,
    minus: "minus",
    to: "bis",
    percent: "Prozent",
    months: [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ],
    months_case_sensitive: true,
    time_words: &[
        "um",
        "ab",
        "bis",
        "gegen",
        "von",
        "seit",
        "nach",
        "vor",
        "und",
        "oder",
        "zwischen",
        "montag",
        "dienstag",
        "mittwoch",
        "donnerstag",
        "freitag",
        "samstag",
        "sonntag",
    ],
    hour_word_after: "Uhr",
    ordinal_period_nouns: &["Jahrhundert", "Jahrtausend"],
    counting_nouns: &[
        "kapitel",
        "teil",
        "band",
        "akt",
        "buch",
        "artikel",
        "abschnitt",
        "psalm",
    ],
    abbreviations: abbreviations![
        "Nr." => "Nummer" Number, "z. B." => "zum Beispiel" Phrase,
        "z.B." => "zum Beispiel" Phrase, "d. h." => "das heißt" Phrase,
        "d.h." => "das heißt" Phrase, "bzw." => "beziehungsweise" Phrase,
        "ca." => "circa" Phrase, "u. a." => "unter anderem" Phrase,
        "Dr." => "Doktor" Title, "Prof." => "Professor" Title, "Hrn." => "Herrn" Title,
        "Hr." => "Herr" Title, "St." => "Sankt" Title, "v. Chr." => "vor Christus" PhraseEnd,
        "n. Chr." => "nach Christus" PhraseEnd, "usw." => "und so weiter" PhraseEnd,
    ],
    currencies: [
        ["Euro", "Euro", "Cent", "Cent"],
        ["Dollar", "Dollar", "Cent", "Cent"],
        ["Pfund", "Pfund", "Penny", "Pence"],
        ["CFA-Franc", "CFA-Franc", "", ""],
    ],
    degrees: ["Grad", "Grad"],
    bare_degrees: true,
    units: [
        ["Kilometer pro Stunde", "Kilometer pro Stunde"],
        ["Meter pro Sekunde", "Meter pro Sekunde"],
        ["Quadratkilometer", "Quadratkilometer"],
        ["Quadratmeter", "Quadratmeter"],
        ["Kilometer", "Kilometer"],
        ["Zentimeter", "Zentimeter"],
        ["Millimeter", "Millimeter"],
        ["Milligramm", "Milligramm"],
        ["Milliliter", "Milliliter"],
        ["Kilogramm", "Kilogramm"],
        ["Meter", "Meter"],
        ["Gramm", "Gramm"],
        ["Liter", "Liter"],
    ],
    fractions: [
        "ein halb",
        "ein Drittel",
        "zwei Drittel",
        "ein Viertel",
        "drei Viertel",
    ],
    and: "und",
    plus: "plus",
    equals: "gleich",
    number_word: "Nummer",
    about: "etwa",
    section: ["Paragraf", "Paragrafen"],
    ..BASIC
};

impl Language for German {
    fn data(&self) -> &'static Data {
        &DATA
    }

    fn cardinal_before_noun(&self, digits: &str, _: bool) -> Option<String> {
        if strip_zeros(digits) == "1" {
            return Some("ein".into());
        }
        self.cardinal(digits)
    }

    /// "am fünfzehnten März", "der fünfzehnte März", "fünfzehnter März".
    fn ordinal_before_noun(&self, digits: &str, previous: &str) -> Option<String> {
        let base = self.ordinal(digits, false)?;
        let ending = match previous.to_lowercase().as_str() {
            "am" | "im" | "vom" | "zum" | "beim" | "dem" | "den" | "des" | "seit" | "bis" => "n",
            "der" | "die" | "das" => "",
            _ => "r",
        };
        Some(format!("{base}{ending}"))
    }

    /// "neunzehnhundertfünfundsechzig".
    fn year(&self, digits: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        if !(1100..=1999).contains(&n) {
            return self.cardinal(digits);
        }
        let high = self.cardinal(&(n / 100).to_string())?;
        let low = match n % 100 {
            0 => String::new(),
            low => self.cardinal(&low.to_string())?,
        };
        Some(format!("{high}hundert{low}"))
    }

    fn reads_as_year(&self, digits: &str) -> bool {
        digits.len() == 4
            && digits
                .parse()
                .is_ok_and(|n: u64| (1100..=1999).contains(&n))
    }

    fn time(&self, hours: u64, minutes: u64, _: bool) -> Option<String> {
        let hour = self.cardinal_before_noun(&hours.to_string(), false)?;
        Some(match minutes {
            0 => format!("{hour} Uhr"),
            m => format!("{hour} Uhr {}", self.cardinal(&m.to_string())?),
        })
    }

    fn date(&self, day: u64, month: u64, year: &str, previous: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = self.ordinal_before_noun(&day.to_string(), previous)?;
        Some(format!("{day} {name} {}", self.year(year)?))
    }

    /// "Ludwig der Vierzehnte".
    fn regnal(&self, value: u64) -> Option<String> {
        let ordinal = self.ordinal(&value.to_string(), false)?;
        let mut chars = ordinal.chars();
        let first = chars.next()?.to_uppercase();
        Some(format!("der {first}{}", chars.as_str()))
    }
}
