//! Spanish.

use crate::normalize::language::{
    BASIC, Currency, Data, Language, abbreviations, n2words, replace_last_word, strip_zeros,
};
use n2words::FormKind;

pub struct Spanish;

static DATA: Data = Data {
    n2words: "es",
    basic: false,
    decimal: ',',
    groups: &['.', ' ', '\u{a0}', '\u{202f}'],
    point: "coma",
    fraction_by_digit: false,
    minus: "menos",
    to: "a",
    percent: "por ciento",
    months: [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ],
    time_words: &[
        "a",
        "las",
        "la",
        "desde",
        "hasta",
        "de",
        "sobre",
        "y",
        "o",
        "entre",
        "hacia",
        "lunes",
        "martes",
        "miércoles",
        "jueves",
        "viernes",
        "sábado",
        "domingo",
    ],
    ordinal_suffixes: &[".º", ".ª", "º", "ª", "er"],
    counting_nouns: &[
        "capítulo",
        "tomo",
        "parte",
        "libro",
        "acto",
        "volumen",
        "título",
        "artículo",
        "salmo",
        "siglo",
    ],
    abbreviations: abbreviations![
        "Srta." => "señorita" Title, "Sra." => "señora" Title, "Sr." => "señor" Title,
        "Dra." => "doctora" Title, "Dr." => "doctor" Title, "Sta." => "santa" Title,
        "Sto." => "santo" Title, "Uds." => "ustedes" Phrase, "Ud." => "usted" Phrase,
        "núm." => "número" Number, "n.º" => "número" Number, "nº" => "número" Number,
        "a. C." => "antes de Cristo" PhraseEnd, "d. C." => "después de Cristo" PhraseEnd,
        "etc." => "etcétera" PhraseEnd,
    ],
    currencies: [
        ["euro", "euros", "céntimo", "céntimos"],
        ["dólar", "dólares", "centavo", "centavos"],
        ["libra", "libras", "penique", "peniques"],
        ["franco CFA", "francos CFA", "", ""],
    ],
    degrees: ["grado", "grados"],
    units: [
        ["kilómetro por hora", "kilómetros por hora"],
        ["metro por segundo", "metros por segundo"],
        ["kilómetro cuadrado", "kilómetros cuadrados"],
        ["metro cuadrado", "metros cuadrados"],
        ["kilómetro", "kilómetros"],
        ["centímetro", "centímetros"],
        ["milímetro", "milímetros"],
        ["miligramo", "miligramos"],
        ["mililitro", "mililitros"],
        ["kilogramo", "kilogramos"],
        ["metro", "metros"],
        ["gramo", "gramos"],
        ["litro", "litros"],
    ],
    fractions: [
        "un medio",
        "un tercio",
        "dos tercios",
        "un cuarto",
        "tres cuartos",
    ],
    and: "y",
    plus: "más",
    equals: "igual a",
    number_word: "número",
    about: "aproximadamente",
    section: ["párrafo", "párrafos"],
    ..BASIC
};

const FEMININE: [(&str, &str); 1] = [("gender", "feminine")];

impl Language for Spanish {
    fn data(&self) -> &'static Data {
        &DATA
    }

    fn cardinal_feminine(&self, digits: &str) -> Option<String> {
        n2words("es", FormKind::Cardinal, digits, &FEMININE)
    }

    /// "un euro", "veintiún dólares".
    fn cardinal_before_noun(&self, digits: &str, feminine: bool) -> Option<String> {
        if feminine {
            return self.cardinal_feminine(digits);
        }
        let n = replace_last_word(&self.cardinal(digits)?, "uno", "un");
        Some(match n.strip_suffix("veintiuno") {
            Some(head) => format!("{head}veintiún"),
            None => n,
        })
    }

    fn ordinal(&self, digits: &str, feminine: bool) -> Option<String> {
        if strip_zeros(digits) == "0" {
            return None;
        }
        let options: &[(&str, &str)] = if feminine { &FEMININE } else { &[] };
        n2words("es", FormKind::Ordinal, digits, options)
    }

    fn ordinal_with_suffix(&self, digits: &str, suffix: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        match suffix {
            "er" if n == 1 => Some("primer".into()),
            "er" if n == 3 => Some("tercer".into()),
            "º" | ".º" => self.ordinal(digits, false),
            "ª" | ".ª" => self.ordinal(digits, true),
            _ => None,
        }
    }

    fn feminine_currency(&self, currency: Currency) -> bool {
        currency == Currency::Pound
    }

    /// "un millón de euros".
    fn amount_main(&self, number: &str, unit: &str) -> String {
        if number.ends_with("millón") || number.ends_with("millones") {
            format!("{number} de {unit}")
        } else {
            format!("{number} {unit}")
        }
    }

    fn amount_cents(&self, main: &str, cents: &str, _: &str) -> String {
        format!("{main} con {cents}")
    }

    fn time(&self, hours: u64, minutes: u64, _: bool) -> Option<String> {
        let hour = self.cardinal_feminine(&hours.to_string())?;
        Some(match minutes {
            0 => hour,
            m => format!("{hour} y {}", self.cardinal(&m.to_string())?),
        })
    }

    fn date(&self, day: u64, month: u64, year: &str, _: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = self.cardinal(&day.to_string())?;
        Some(format!("{day} de {name} de {}", self.year(year)?))
    }

    /// "Felipe segundo", "Alfonso trece": ordinals up to ten.
    fn regnal(&self, value: u64) -> Option<String> {
        if value > 10 {
            self.cardinal(&value.to_string())
        } else {
            self.ordinal(&value.to_string(), false)
        }
    }
}
