//! German.

use crate::normalize::language::{
    BASIC, Currency, Data, Language, abbreviations, n2words, strip_zeros,
};
use n2words::FormKind;

pub struct German;

static DATA: Data = Data {
    n2words: "de",
    basic: false,
    decimal: ',',
    groups: &['.', ' ', '\u{a0}', '\u{202f}'],
    point: "Komma",
    fraction_by_digit: true,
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
    ordinal_period_nouns: &[
        "Jahrhundert",
        "Jahrhunderts",
        "Jahrtausend",
        "Jahrtausends",
        "Jh",
        "Jhd",
        "Mal",
        "Platz",
        "Rang",
        "Stelle",
        "Tag",
        "Tages",
        "Woche",
        "Monat",
        "Jahr",
        "Jahres",
        "Geburtstag",
        "Jahrestag",
        "Todestag",
        "Hochzeitstag",
        "Jubiläum",
        "Weltkrieg",
        "Weltkriegs",
        "Klasse",
        "Liga",
        "Runde",
        "Spieltag",
        "Etappe",
        "Stock",
        "Stockwerk",
        "Etage",
        "Auflage",
        "Ausgabe",
        "Kapitel",
        "Akt",
        "Satz",
        "Strophe",
        "Vers",
        "Sinfonie",
        "Symphonie",
        "Advent",
        "Sonntag",
        "Mose",
        "Buch",
        "Brief",
        "Korinther",
        "Petrus",
        "Johannes",
        "Könige",
        "Chronik",
        "Samuel",
        "Thessalonicher",
        "Timotheus",
    ],
    counting_nouns: &[
        "kapitel",
        "kap",
        "teil",
        "band",
        "bd",
        "akt",
        "szene",
        "buch",
        "artikel",
        "art",
        "abschnitt",
        "absatz",
        "abs",
        "anlage",
        "anhang",
        "psalm",
        "klasse",
        "stufe",
        "phase",
        "typ",
        "staffel",
        "folge",
        "ebene",
        "liga",
        "gruppe",
    ],
    abbreviations: abbreviations![
        "Nr." => "Nummer" Number, "S." => "Seite" Number, "Abs." => "Absatz" Number,
        "Bd." => "Band" Number, "Kap." => "Kapitel" Number, "Art." => "Artikel" Number,
        "z. B." => "zum Beispiel" Phrase, "z.B." => "zum Beispiel" Phrase,
        "Z. B." => "Zum Beispiel" Phrase, "Z.B." => "Zum Beispiel" Phrase,
        "d. h." => "das heißt" Phrase, "d.h." => "das heißt" Phrase,
        "D. h." => "Das heißt" Phrase, "D.h." => "Das heißt" Phrase,
        "z. T." => "zum Teil" Phrase, "z.T." => "zum Teil" Phrase,
        "u. a." => "unter anderem" Phrase, "u.a." => "unter anderem" Phrase,
        "v. a." => "vor allem" Phrase, "v.a." => "vor allem" Phrase,
        "i. d. R." => "in der Regel" Phrase, "i.d.R." => "in der Regel" Phrase,
        "bzw." => "beziehungsweise" Phrase, "ca." => "circa" Phrase, "Ca." => "Circa" Phrase,
        "evtl." => "eventuell" Phrase, "ggf." => "gegebenenfalls" Phrase,
        "inkl." => "inklusive" Phrase, "zzgl." => "zuzüglich" Phrase,
        "vgl." => "vergleiche" Phrase, "Vgl." => "Vergleiche" Phrase,
        "bspw." => "beispielsweise" Phrase, "Mio. €" => "Millionen Euro" Phrase,
        "Mio. Euro" => "Millionen Euro" Phrase, "Mio. $" => "Millionen Dollar" Phrase,
        "Mio. Dollar" => "Millionen Dollar" Phrase, "Mrd. €" => "Milliarden Euro" Phrase,
        "Mrd. Euro" => "Milliarden Euro" Phrase, "Mrd. $" => "Milliarden Dollar" Phrase,
        "Mrd. Dollar" => "Milliarden Dollar" Phrase, "Mio." => "Millionen" PhraseEnd,
        "Mrd." => "Milliarden" PhraseEnd, "Jhd." => "Jahrhundert" PhraseEnd,
        "Jh." => "Jahrhundert" PhraseEnd, "Dr." => "Doktor" Title,
        "Prof." => "Professor" Title, "Hrn." => "Herrn" Title, "Hr." => "Herr" Title,
        "Frl." => "Fräulein" Title, "Fr." => "Frau" Title, "St." => "Sankt" Title,
        "v. Chr." => "vor Christus" PhraseEnd, "v.Chr." => "vor Christus" PhraseEnd,
        "n. Chr." => "nach Christus" PhraseEnd, "n.Chr." => "nach Christus" PhraseEnd,
        "o. Ä." => "oder Ähnliches" PhraseEnd, "o.Ä." => "oder Ähnliches" PhraseEnd,
        "u. Ä." => "und Ähnliches" PhraseEnd, "u.Ä." => "und Ähnliches" PhraseEnd,
        "usw." => "und so weiter" PhraseEnd, "etc." => "et cetera" PhraseEnd,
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

/// "ein" for a trailing "eins" in a cardinal that is not a decimal ("ein Grad", not "eins Komma
/// fünf Grad").
fn one_before_noun(spoken: &str) -> String {
    match spoken.strip_suffix("eins") {
        Some(head) if !spoken.contains(' ') => format!("{head}ein"),
        _ => spoken.into(),
    }
}

/// The ending of an ordinal before a noun after `previous`: weak "-n" after a dative or
/// genitive article or contraction, none after "der", "die", "das", strong "-r" otherwise.
fn ordinal_ending(previous: &str) -> &'static str {
    match previous.to_lowercase().as_str() {
        "am" | "im" | "vom" | "zum" | "zur" | "beim" | "dem" | "den" | "des" | "seit" | "bis"
        | "ab" | "diesem" | "diesen" | "dieses" | "einem" | "einen" | "eines" | "einer"
        | "jedem" | "jeden" | "seinem" | "seinen" | "seines" | "seiner" | "ihrem" | "ihren"
        | "ihres" | "ihrer" | "unserem" | "unseren" | "meinem" | "meinen" => "n",
        "der" | "die" | "das" | "diese" | "dieser" | "jede" | "jeder" | "jedes" | "eine"
        | "seine" | "ihre" | "meine" | "unsere" => "",
        _ => "r",
    }
}

/// "einhundert" and "eintausend" at the start are said "hundert" and "tausend".
fn drop_leading_ein(words: String) -> String {
    match words.strip_prefix("ein") {
        Some(rest) if rest.starts_with("hundert") || rest.starts_with("tausend") => rest.into(),
        _ => words,
    }
}

impl Language for German {
    fn data(&self) -> &'static Data {
        &DATA
    }

    /// "hundert", "tausendzweihundert": as said, without a leading "ein".
    fn spell(&self, kind: FormKind, digits: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        if n > DATA.max {
            return None;
        }
        n2words(DATA.n2words, kind, digits, &[]).map(drop_leading_ein)
    }

    /// "ein Euro", "hundertein Euro": "eins" is "ein" before a noun.
    fn cardinal_before_noun(&self, digits: &str, _: bool) -> Option<String> {
        let words = self.cardinal(digits)?;
        Some(match words.strip_suffix("eins") {
            Some(head) => format!("{head}ein"),
            None => words,
        })
    }

    /// "am fünfzehnten März", "der fünfzehnte März", "fünfzehnter März".
    fn ordinal_before_noun(&self, digits: &str, previous: &str) -> Option<String> {
        let base = self.ordinal(digits, false)?;
        Some(format!("{base}{}", ordinal_ending(previous)))
    }

    fn percent(&self, spoken: &str) -> Option<String> {
        Some(format!("{} Prozent", one_before_noun(spoken)))
    }

    fn degrees(&self, spoken: &str, _: bool, unit: Option<&str>) -> Option<String> {
        let unit = match unit {
            Some("C") => " Celsius",
            Some("F") => " Fahrenheit",
            _ => "",
        };
        Some(format!("{} Grad{unit}", one_before_noun(spoken)))
    }

    /// "neunundneunzig Cent" for less than a euro.
    fn amount(&self, currency: Currency, int: &str, cents: Option<&str>) -> Option<String> {
        let [one, many, minor_one, minor_many] = DATA.currencies[currency as usize];
        match cents {
            Some(c) if c.len() == 2 && strip_zeros(int) == "0" && strip_zeros(c) != "0" => {
                let minor = if strip_zeros(c) == "1" {
                    minor_one
                } else {
                    minor_many
                };
                Some(format!("{} {minor}", self.cardinal_before_noun(c, false)?))
            }
            Some(fraction) if fraction.len() != 2 => {
                Some(format!("{} {many}", self.decimal(int, fraction)?))
            }
            _ => {
                let unit = if strip_zeros(int) == "1" { one } else { many };
                let main = format!("{} {unit}", self.cardinal_before_noun(int, false)?);
                match cents.filter(|c| strip_zeros(c) != "0") {
                    Some(c) => Some(format!("{main} {}", self.cardinal(c)?)),
                    None => Some(main),
                }
            }
        }
    }

    /// "neunzehnhundertfünfundsechzig", "tausendsechsundsechzig".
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
                .is_ok_and(|n: u64| (1000..=1999).contains(&n))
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
