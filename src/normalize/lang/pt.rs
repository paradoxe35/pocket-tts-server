//! Portuguese, spelled the Brazilian way (`dezesseis`, `dezenove`).

use crate::normalize::lang::it::feminine_ordinal;
use crate::normalize::language::{
    BASIC, Currency, Data, Language, abbreviations, replace_last_word, strip_zeros,
};

pub struct Portuguese;

static DATA: Data = Data {
    n2words: "pt-BR",
    basic: false,
    decimal: ',',
    groups: &['.', ' ', '\u{a0}', '\u{202f}'],
    point: "vírgula",
    fraction_by_digit: false,
    minus: "menos",
    to: "a",
    percent: "por cento",
    months: [
        "janeiro",
        "fevereiro",
        "março",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ],
    first_of_month: "primeiro",
    time_words: &[
        "às", "as", "a", "das", "até", "desde", "pelas", "e", "ou", "entre", "segunda", "terça",
        "quarta", "quinta", "sexta", "sábado", "domingo",
    ],
    hours_word: true,
    ordinal_suffixes: &[".º", ".ª", "º", "ª"],
    counting_nouns: &[
        "capítulo",
        "tomo",
        "parte",
        "livro",
        "ato",
        "volume",
        "título",
        "artigo",
        "salmo",
        "século",
    ],
    abbreviations: abbreviations![
        "Sra." => "senhora" Title, "Sr." => "senhor" Title, "Dra." => "doutora" Title,
        "Dr." => "doutor" Title, "Prof." => "professor" Title, "Sta." => "santa" Title,
        "Sto." => "santo" Title, "n.º" => "número" Number, "nº" => "número" Number,
        "Nº" => "número" Number, "a.C." => "antes de Cristo" PhraseEnd,
        "d.C." => "depois de Cristo" PhraseEnd, "etc." => "etcétera" PhraseEnd,
    ],
    currencies: [
        ["euro", "euros", "cêntimo", "cêntimos"],
        ["dólar", "dólares", "centavo", "centavos"],
        ["libra", "libras", "pêni", "pence"],
        ["franco CFA", "francos CFA", "", ""],
    ],
    degrees: ["grau", "graus"],
    units: [
        ["quilômetro por hora", "quilômetros por hora"],
        ["metro por segundo", "metros por segundo"],
        ["quilômetro quadrado", "quilômetros quadrados"],
        ["metro quadrado", "metros quadrados"],
        ["quilômetro", "quilômetros"],
        ["centímetro", "centímetros"],
        ["milímetro", "milímetros"],
        ["miligrama", "miligramas"],
        ["mililitro", "mililitros"],
        ["quilograma", "quilogramas"],
        ["metro", "metros"],
        ["grama", "gramas"],
        ["litro", "litros"],
    ],
    fractions: [
        "um meio",
        "um terço",
        "dois terços",
        "um quarto",
        "três quartos",
    ],
    and: "e",
    plus: "mais",
    equals: "igual a",
    number_word: "número",
    about: "cerca de",
    section: ["parágrafo", "parágrafos"],
    ..BASIC
};

impl Language for Portuguese {
    fn data(&self) -> &'static Data {
        &DATA
    }

    fn cardinal_feminine(&self, digits: &str) -> Option<String> {
        let masculine = self.cardinal(digits)?;
        Some(replace_last_word(
            &replace_last_word(&masculine, "um", "uma"),
            "dois",
            "duas",
        ))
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
            "º" | ".º" => self.ordinal(digits, false),
            "ª" | ".ª" => self.ordinal(digits, true),
            _ => None,
        }
    }

    fn feminine_currency(&self, currency: Currency) -> bool {
        currency == Currency::Pound
    }

    fn amount_cents(&self, main: &str, cents: &str, _: &str) -> String {
        format!("{main} e {cents}")
    }

    /// "doze e trinta", and "doze horas e trinta" for "12h30".
    fn time(&self, hours: u64, minutes: u64, hours_word: bool) -> Option<String> {
        let hour = self.cardinal_feminine(&hours.to_string())?;
        let hour = match (hours_word, hours >= 2) {
            (true, true) => format!("{hour} horas"),
            (true, false) => format!("{hour} hora"),
            (false, _) => hour,
        };
        Some(match minutes {
            0 => hour,
            m => format!("{hour} e {}", self.cardinal(&m.to_string())?),
        })
    }

    fn date(&self, day: u64, month: u64, year: &str, _: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = if day == 1 {
            "primeiro".into()
        } else {
            self.cardinal(&day.to_string())?
        };
        Some(format!("{day} de {name} de {}", self.year(year)?))
    }

    /// "João Paulo segundo", "Luís catorze": ordinals up to ten.
    fn regnal(&self, value: u64) -> Option<String> {
        if value > 10 {
            self.cardinal(&value.to_string())
        } else {
            self.ordinal(&value.to_string(), false)
        }
    }
}
