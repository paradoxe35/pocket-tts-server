//! Dutch.

use crate::normalize::language::{BASIC, Data, Language, abbreviations, strip_zeros};

pub struct Dutch;

static DATA: Data = Data {
    n2words: "nl",
    basic: false,
    decimal: ',',
    groups: &['.', ' ', '\u{a0}', '\u{202f}'],
    point: "komma",
    fraction_by_digit: false,
    minus: "min",
    to: "tot",
    percent: "procent",
    months: [
        "januari",
        "februari",
        "maart",
        "april",
        "mei",
        "juni",
        "juli",
        "augustus",
        "september",
        "oktober",
        "november",
        "december",
    ],
    time_words: &[
        "om",
        "tot",
        "vanaf",
        "van",
        "rond",
        "en",
        "of",
        "tussen",
        "maandag",
        "dinsdag",
        "woensdag",
        "donderdag",
        "vrijdag",
        "zaterdag",
        "zondag",
    ],
    ordinal_suffixes: &["ste", "de", "e"],
    counting_nouns: &["hoofdstuk", "deel", "boek", "akte", "artikel", "psalm"],
    century: "eeuw",
    abbreviations: abbreviations![
        "dhr." => "de heer" Title, "Dhr." => "De heer" Title, "mevr." => "mevrouw" Title,
        "Mevr." => "Mevrouw" Title, "Dr." => "dokter" Title, "St." => "Sint" Title,
        "bijv." => "bijvoorbeeld" Phrase, "nr." => "nummer" Number, "Nr." => "nummer" Number,
        "o.a." => "onder andere" Phrase, "m.a.w." => "met andere woorden" Phrase,
        "v.Chr." => "voor Christus" PhraseEnd, "n.Chr." => "na Christus" PhraseEnd,
        "enz." => "enzovoort" PhraseEnd,
    ],
    currencies: [
        ["euro", "euro", "cent", "cent"],
        ["dollar", "dollar", "cent", "cent"],
        ["pond", "pond", "penny", "pence"],
        ["CFA-frank", "CFA-frank", "", ""],
    ],
    degrees: ["graad", "graden"],
    bare_degrees: true,
    units: [
        ["kilometer per uur", "kilometer per uur"],
        ["meter per seconde", "meter per seconde"],
        ["vierkante kilometer", "vierkante kilometer"],
        ["vierkante meter", "vierkante meter"],
        ["kilometer", "kilometer"],
        ["centimeter", "centimeter"],
        ["millimeter", "millimeter"],
        ["milligram", "milligram"],
        ["milliliter", "milliliter"],
        ["kilogram", "kilogram"],
        ["meter", "meter"],
        ["gram", "gram"],
        ["liter", "liter"],
    ],
    fractions: [
        "een half",
        "een derde",
        "twee derde",
        "een kwart",
        "drie kwart",
    ],
    and: "en",
    plus: "plus",
    equals: "is gelijk aan",
    number_word: "nummer",
    about: "ongeveer",
    section: ["paragraaf", "paragrafen"],
    ..BASIC
};

impl Language for Dutch {
    fn data(&self) -> &'static Data {
        &DATA
    }

    /// "1e", "2de", "8ste", "20ste".
    fn ordinal_with_suffix(&self, digits: &str, suffix: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        let ste = n == 1 || n == 8 || n >= 20;
        match suffix {
            "e" => self.ordinal(digits, false),
            "ste" if ste => self.ordinal(digits, false),
            "de" if !ste => self.ordinal(digits, false),
            _ => None,
        }
    }

    fn time(&self, hours: u64, minutes: u64, _: bool) -> Option<String> {
        let hour = self.cardinal(&hours.to_string())?;
        Some(match minutes {
            0 => format!("{hour} uur"),
            m => format!("{hour} uur {}", self.cardinal(&m.to_string())?),
        })
    }

    fn date(&self, day: u64, month: u64, year: &str, _: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = self.cardinal(&day.to_string())?;
        Some(format!("{day} {name} {}", self.year(year)?))
    }

    /// "Willem de derde".
    fn regnal(&self, value: u64) -> Option<String> {
        Some(format!("de {}", self.ordinal(&value.to_string(), false)?))
    }
}
