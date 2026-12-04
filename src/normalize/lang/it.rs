//! Italian.

use crate::normalize::language::{
    BASIC, Currency, Data, Language, abbreviations, replace_last_word, strip_zeros,
};

pub struct Italian;

static DATA: Data = Data {
    n2words: "it",
    basic: false,
    decimal: ',',
    groups: &['.', ' ', '\u{a0}', '\u{202f}'],
    point: "virgola",
    fraction_by_digit: false,
    minus: "meno",
    to: "a",
    percent: "per cento",
    months: [
        "gennaio",
        "febbraio",
        "marzo",
        "aprile",
        "maggio",
        "giugno",
        "luglio",
        "agosto",
        "settembre",
        "ottobre",
        "novembre",
        "dicembre",
    ],
    first_of_month: "primo",
    time_words: &[
        "alle",
        "all",
        "le",
        "dalle",
        "verso",
        "fino",
        "entro",
        "l",
        "e",
        "o",
        "tra",
        "fra",
        "ore",
        "lunedì",
        "martedì",
        "mercoledì",
        "giovedì",
        "venerdì",
        "sabato",
        "domenica",
    ],
    ordinal_suffixes: &["º", "ª"],
    counting_nouns: &[
        "capitolo", "tomo", "parte", "libro", "atto", "volume", "titolo", "articolo", "salmo",
        "canto",
    ],
    century: "secolo",
    abbreviations: abbreviations![
        "Sig.ra" => "signora" Title, "Sig.na" => "signorina" Title, "Sig." => "signor" Title,
        "Dott.ssa" => "dottoressa" Title, "Dott." => "dottor" Title, "Dr." => "dottor" Title,
        "Prof." => "professor" Title, "S." => "San" Title, "n." => "numero" Number,
        "a.C." => "avanti Cristo" PhraseEnd, "d.C." => "dopo Cristo" PhraseEnd,
        "ecc." => "eccetera" PhraseEnd,
    ],
    currencies: [
        ["euro", "euro", "centesimo", "centesimi"],
        ["dollaro", "dollari", "centesimo", "centesimi"],
        ["sterlina", "sterline", "penny", "pence"],
        ["franco CFA", "franchi CFA", "", ""],
    ],
    degrees: ["grado", "gradi"],
    units: [
        ["chilometro all'ora", "chilometri all'ora"],
        ["metro al secondo", "metri al secondo"],
        ["chilometro quadrato", "chilometri quadrati"],
        ["metro quadrato", "metri quadrati"],
        ["chilometro", "chilometri"],
        ["centimetro", "centimetri"],
        ["millimetro", "millimetri"],
        ["milligrammo", "milligrammi"],
        ["millilitro", "millilitri"],
        ["chilogrammo", "chilogrammi"],
        ["metro", "metri"],
        ["grammo", "grammi"],
        ["litro", "litri"],
    ],
    fractions: [
        "un mezzo",
        "un terzo",
        "due terzi",
        "un quarto",
        "tre quarti",
    ],
    and: "e",
    plus: "più",
    equals: "uguale a",
    number_word: "numero",
    about: "circa",
    section: ["paragrafo", "paragrafi"],
    ..BASIC
};

/// "primo" → "prima", "ventunesimo" → "ventunesima".
pub fn feminine_ordinal(masculine: &str) -> String {
    masculine
        .split(' ')
        .map(|w| match w.strip_suffix('o') {
            Some(stem) => format!("{stem}a"),
            None => w.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl Language for Italian {
    fn data(&self) -> &'static Data {
        &DATA
    }

    fn cardinal_feminine(&self, digits: &str) -> Option<String> {
        Some(replace_last_word(&self.cardinal(digits)?, "uno", "una"))
    }

    fn cardinal_before_noun(&self, digits: &str, feminine: bool) -> Option<String> {
        match (strip_zeros(digits), feminine) {
            (_, true) => self.cardinal_feminine(digits),
            ("1", false) => Some("un".into()),
            _ => self.cardinal(digits),
        }
    }

    fn ordinal(&self, digits: &str, feminine: bool) -> Option<String> {
        if strip_zeros(digits) == "0" {
            return None;
        }
        let masculine = self.spell(n2words::FormKind::Ordinal, digits)?;
        Some(if feminine {
            feminine_ordinal(&masculine)
        } else {
            masculine
        })
    }

    fn ordinal_with_suffix(&self, digits: &str, suffix: &str) -> Option<String> {
        match suffix {
            "º" => self.ordinal(digits, false),
            "ª" => self.ordinal(digits, true),
            _ => None,
        }
    }

    fn feminine_currency(&self, currency: Currency) -> bool {
        currency == Currency::Pound
    }

    fn amount_cents(&self, main: &str, cents: &str, _: &str) -> String {
        format!("{main} e {cents}")
    }

    fn time(&self, hours: u64, minutes: u64, _: bool) -> Option<String> {
        let hour = self.cardinal_feminine(&hours.to_string())?;
        Some(match minutes {
            0 => hour,
            m => format!("{hour} e {}", self.cardinal(&m.to_string())?),
        })
    }

    fn date(&self, day: u64, month: u64, year: &str, _: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = if day == 1 {
            "primo".into()
        } else {
            self.cardinal(&day.to_string())?
        };
        Some(format!("{day} {name} {}", self.year(year)?))
    }

    /// "Pio dodicesimo".
    fn regnal(&self, value: u64) -> Option<String> {
        self.ordinal(&value.to_string(), false)
    }
}
