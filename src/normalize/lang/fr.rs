//! French.

use crate::normalize::language::{
    BASIC, Currency, Data, Language, abbreviations, replace_last_word, strip_zeros,
};

pub struct French;

static DATA: Data = Data {
    n2words: "fr",
    basic: false,
    decimal: ',',
    groups: &[' ', '\u{a0}', '\u{202f}', '.'],
    point: "virgule",
    fraction_by_digit: false,
    minus: "moins",
    to: "à",
    percent: "pour cent",
    months: [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ],
    first_of_month: "premier",
    time_words: &[
        "à", "a", "vers", "dès", "de", "jusqu", "avant", "après", "entre", "et", "ou", "depuis",
        "pour", "sur", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
    ],
    hours_word: true,
    ordinal_suffixes: &[
        "ᵉʳ", "ʳᵉ", "ème", "eme", "ère", "nde", "er", "re", "nd", "ᵉ", "e",
    ],
    roman_suffixes: &["ᵉʳ", "ème", "ère", "er", "re", "ᵉ", "e"],
    counting_nouns: &[
        "chapitre", "tome", "acte", "livre", "partie", "volume", "titre", "article", "scène",
        "chant", "psaume", "section",
    ],
    century: "siècle",
    abbreviations: abbreviations![
        "Mmes" => "Mesdames" Title, "Mme." => "Madame" Title, "Mme" => "Madame" Title,
        "Mlles" => "Mesdemoiselles" Title, "Mlle" => "Mademoiselle" Title,
        "MM." => "Messieurs" Title, "M." => "Monsieur" Title, "Dr." => "Docteur" Title,
        "Dr" => "Docteur" Title, "Pr" => "Professeur" Title, "Ste" => "Sainte" Title,
        "St" => "Saint" Title, "n°" => "numéro" Number, "N°" => "numéro" Number,
        "nº" => "numéro" Number, "Nº" => "numéro" Number, "c.-à-d." => "c'est-à-dire" Phrase,
        "p. ex." => "par exemple" Phrase, "env." => "environ" Phrase,
        "av. J.-C." => "avant Jésus-Christ" PhraseEnd,
        "apr. J.-C." => "après Jésus-Christ" PhraseEnd, "J.-C." => "Jésus-Christ" PhraseEnd,
        "etc." => "et cetera" PhraseEnd,
    ],
    currencies: [
        ["euro", "euros", "centime", "centimes"],
        ["dollar", "dollars", "cent", "cents"],
        ["livre", "livres", "penny", "pence"],
        ["franc CFA", "francs CFA", "", ""],
    ],
    degrees: ["degré", "degrés"],
    bare_degrees: true,
    units: [
        ["kilomètre par heure", "kilomètres par heure"],
        ["mètre par seconde", "mètres par seconde"],
        ["kilomètre carré", "kilomètres carrés"],
        ["mètre carré", "mètres carrés"],
        ["kilomètre", "kilomètres"],
        ["centimètre", "centimètres"],
        ["millimètre", "millimètres"],
        ["milligramme", "milligrammes"],
        ["millilitre", "millilitres"],
        ["kilogramme", "kilogrammes"],
        ["mètre", "mètres"],
        ["gramme", "grammes"],
        ["litre", "litres"],
    ],
    fractions: [
        "un demi",
        "un tiers",
        "deux tiers",
        "un quart",
        "trois quarts",
    ],
    and: "et",
    plus: "plus",
    equals: "égale",
    number_word: "numéro",
    about: "environ",
    section: ["paragraphe", "paragraphes"],
    phone_pairs: true,
    ..BASIC
};

impl Language for French {
    fn data(&self) -> &'static Data {
        &DATA
    }

    fn cardinal_feminine(&self, digits: &str) -> Option<String> {
        Some(replace_last_word(&self.cardinal(digits)?, "un", "une"))
    }

    fn ordinal(&self, digits: &str, feminine: bool) -> Option<String> {
        if feminine && strip_zeros(digits) == "1" {
            return Some("première".into());
        }
        if strip_zeros(digits) == "0" {
            return None;
        }
        self.spell(n2words::FormKind::Ordinal, digits)
    }

    fn ordinal_with_suffix(&self, digits: &str, suffix: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        match suffix {
            "er" | "ᵉʳ" if n == 1 => Some("premier".into()),
            "re" | "ère" | "ʳᵉ" if n == 1 => Some("première".into()),
            "nd" if n == 2 => Some("second".into()),
            "nde" if n == 2 => Some("seconde".into()),
            "e" | "ᵉ" | "ème" | "eme" if n > 1 => self.ordinal(digits, false),
            _ => None,
        }
    }

    fn feminine_currency(&self, currency: Currency) -> bool {
        currency == Currency::Pound
    }

    /// "un million d'euros", "deux milliards de dollars".
    fn amount_main(&self, number: &str, unit: &str) -> String {
        let large = ["million", "millions", "milliard", "milliards"]
            .iter()
            .any(|w| number.ends_with(w));
        match large {
            true if unit.starts_with(['a', 'e', 'i', 'o', 'u', 'é']) => {
                format!("{number} d'{unit}")
            }
            true => format!("{number} de {unit}"),
            false => format!("{number} {unit}"),
        }
    }

    fn time(&self, hours: u64, minutes: u64, _: bool) -> Option<String> {
        let word = if hours >= 2 { "heures" } else { "heure" };
        let hour = self.cardinal_feminine(&hours.to_string())?;
        Some(match minutes {
            0 => format!("{hour} {word}"),
            m => format!("{hour} {word} {}", self.cardinal(&m.to_string())?),
        })
    }

    fn date(&self, day: u64, month: u64, year: &str, _: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = if day == 1 {
            "premier".into()
        } else {
            self.cardinal(&day.to_string())?
        };
        Some(format!("{day} {name} {}", self.year(year)?))
    }

    /// "Louis quatorze", "François premier".
    fn regnal(&self, value: u64) -> Option<String> {
        if value == 1 {
            return Some("premier".into());
        }
        self.cardinal(&value.to_string())
    }
}
