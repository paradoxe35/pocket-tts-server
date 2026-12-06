//! Italian.

use crate::lang::es::{amount, is_regnal_name, regnal_gender};
use crate::language::{
    BASIC, Currency, Data, Language, abbreviations, replace_last_word, strip_zeros,
};

pub(crate) struct Italian;

/// The books of the Bible, for "Giovanni 3:16".
const BIBLE_BOOKS: &[&str] = &[
    "Genesi",
    "Esodo",
    "Levitico",
    "Numeri",
    "Deuteronomio",
    "Giosuè",
    "Giudici",
    "Rut",
    "Samuele",
    "Re",
    "Cronache",
    "Esdra",
    "Neemia",
    "Ester",
    "Giobbe",
    "Salmo",
    "Salmi",
    "Proverbi",
    "Ecclesiaste",
    "Qoèlet",
    "Cantico",
    "Isaia",
    "Geremia",
    "Lamentazioni",
    "Ezechiele",
    "Daniele",
    "Osea",
    "Gioele",
    "Amos",
    "Abdia",
    "Giona",
    "Michea",
    "Naum",
    "Abacuc",
    "Sofonia",
    "Aggeo",
    "Zaccaria",
    "Malachia",
    "Matteo",
    "Marco",
    "Luca",
    "Giovanni",
    "Atti",
    "Romani",
    "Corinzi",
    "Galati",
    "Efesini",
    "Filippesi",
    "Colossesi",
    "Tessalonicesi",
    "Timoteo",
    "Tito",
    "Filemone",
    "Ebrei",
    "Giacomo",
    "Pietro",
    "Giuda",
    "Apocalisse",
];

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
    ordinal_suffixes: &["º", "ª", "°"],
    counting_nouns: &[
        "capitolo", "tomo", "parte", "libro", "atto", "volume", "titolo", "articolo", "salmo",
        "canto", "fase", "tipo", "gruppo", "classe", "livello", "allegato", "sezione", "stagione",
        "episodio", "lezione", "vol",
    ],
    century: "secolo",
    abbreviations: abbreviations![
        "Sig.ra" => "signora" Title, "Sig.na" => "signorina" Title, "Sig.ri" => "signori" Title,
        "Sig." => "signor" Title, "Dott.ssa" => "dottoressa" Title, "Dott." => "dottor" Title,
        "Dr." => "dottor" Title, "Prof.ssa" => "professoressa" Title,
        "Prof." => "professor" Title, "Ing." => "ingegner" Title, "Avv." => "avvocato" Title,
        "Arch." => "architetto" Title, "Egr." => "egregio" Title, "S." => "San" Title,
        "n." => "numero" Number, "nr." => "numero" Number, "pagg." => "pagine" Number,
        "pag." => "pagina" Number, "art." => "articolo" Number, "cap." => "capitolo" Number,
        "vol." => "volume" Number, "p. es." => "per esempio" Phrase, "e/o" => "e o" Phrase,
        "a.C." => "avanti Cristo" PhraseEnd, "d.C." => "dopo Cristo" PhraseEnd,
        "a. C." => "avanti Cristo" PhraseEnd, "d. C." => "dopo Cristo" PhraseEnd,
        "ecc." => "eccetera" PhraseEnd,
    ],
    currencies: [
        ["euro", "euro", "centesimo", "centesimi"],
        ["dollaro", "dollari", "centesimo", "centesimi"],
        ["sterlina", "sterline", "penny", "pence"],
        ["franco CFA", "franchi CFA", "", ""],
    ],
    scales: &["mila", "milione", "milioni", "miliardo", "miliardi"],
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
    books: BIBLE_BOOKS,
    roman_words: &["vi"],
    elisions: &[
        "l", "d", "c", "m", "t", "s", "v", "n", "un", "dell", "dall", "nell", "sull", "all",
        "coll", "quell", "quest", "bell", "sant",
    ],
    short_words: &[
        "di", "in", "la", "il", "un", "ha", "le", "una", "io", "mi", "ho", "si", "da", "lo", "era",
        "ci", "al", "ti", "me", "va", "se", "tu", "ma", "ora", "vi", "ne", "ad", "te", "fa", "po",
        "so", "su", "uno", "li", "sa", "ero", "lì", "ai", "amo", "no", "fu", "tè", "ama", "là",
        "ce", "sì", "ore", "eri", "ed", "età", "sé", "né", "dà", "ve", "re", "uso", "oro", "ami",
        "oh", "ehi", "do", "ex", "odi", "usi", "ah", "ali", "eh", "uva", "usò", "ape", "oca",
        "unì", "osa", "ira", "ago", "oso", "eco", "dì", "alt", "dò", "ala", "be",
    ],
    ..BASIC
};

/// "primo" → "prima", "ventunesimo" → "ventunesima".
pub(crate) fn feminine_ordinal(masculine: &str) -> String {
    masculine
        .split(' ')
        .map(|w| match w.strip_suffix('o') {
            Some(stem) => format!("{stem}a"),
            None => w.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Kings, queens and popes whose single-letter numeral is read too ("Carlo V", "Leone X").
const REGNAL_NAMES: &[&str] = &[
    "Luigi",
    "Carlo",
    "Enrico",
    "Federico",
    "Filippo",
    "Vittorio",
    "Emanuele",
    "Umberto",
    "Pio",
    "Leone",
    "Gregorio",
    "Benedetto",
    "Clemente",
    "Giovanni",
    "Paolo",
    "Innocenzo",
    "Bonifacio",
    "Urbano",
    "Alessandro",
    "Sisto",
    "Giulio",
    "Pietro",
    "Ferdinando",
    "Francesco",
    "Giorgio",
    "Edoardo",
    "Guglielmo",
    "Napoleone",
    "Riccardo",
    "Ottone",
    "Berengario",
];

/// Queens: "Elisabetta seconda".
const FEMININE_NAMES: &[&str] = &[
    "Elisabetta",
    "Maria",
    "Caterina",
    "Giovanna",
    "Vittoria",
    "Anna",
    "Isabella",
    "Margherita",
    "Cristina",
];

/// Common feminine nouns, singular and plural: "una casa".
const FEMININE_NOUNS: &[&str] = &[
    "casa",
    "case",
    "persona",
    "persone",
    "volta",
    "volte",
    "ora",
    "ore",
    "settimana",
    "settimane",
    "pagina",
    "pagine",
    "donna",
    "donne",
    "cosa",
    "cose",
    "vita",
    "vite",
    "parte",
    "parti",
    "parola",
    "parole",
    "notte",
    "notti",
    "città",
    "strada",
    "strade",
    "domanda",
    "domande",
    "risposta",
    "risposte",
    "ragione",
    "ragioni",
    "linea",
    "linee",
    "azienda",
    "aziende",
    "famiglia",
    "famiglie",
    "lettera",
    "lettere",
    "bottiglia",
    "bottiglie",
    "tonnellata",
    "tonnellate",
    "unità",
    "edizione",
    "edizioni",
    "vittoria",
    "vittorie",
    "stella",
    "stelle",
    "canzone",
    "canzoni",
    "classe",
    "classi",
    "scuola",
    "scuole",
    "madre",
    "madri",
    "figlia",
    "figlie",
    "ragazza",
    "ragazze",
    "giornata",
    "giornate",
    "camera",
    "camere",
];

/// Common masculine nouns that take "un": "un anno", "un libro".
const MASCULINE_NOUNS: &[&str] = &[
    "anno", "giorno", "libro", "uomo", "minuto", "secondo", "punto", "voto", "figlio", "mese",
    "secolo", "passo", "caso", "paese", "abitante", "morto", "ferito", "gol", "posto", "bambino",
    "ragazzo", "chilo", "padre", "fratello", "amico", "milione", "miliardo",
];

/// Words after which a range needs no "da": "dal 10-20".
const RANGE_STARTS: &[&str] = &["da", "dal", "dallo", "dalla", "dai", "dagli", "dalle"];

impl Language for Italian {
    fn data(&self) -> &'static Data {
        &DATA
    }

    fn is_regnal_name(&self, word: &str) -> bool {
        is_regnal_name(word, REGNAL_NAMES, FEMININE_NAMES)
    }

    /// "ventunmila", "trentunmila": "uno" loses its vowel before "mila".
    fn cardinal(&self, digits: &str) -> Option<String> {
        let spelled = self.spell(n2words::FormKind::Cardinal, digits)?;
        Some(spelled.replace("unomila", "unmila"))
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
            "°" if strip_zeros(digits) == "1" => Some("primo".into()),
            _ => None,
        }
    }

    fn feminine_currency(&self, currency: Currency) -> bool {
        currency == Currency::Pound
    }

    /// "un milione di euro".
    fn amount_main(&self, number: &str, unit: &str) -> String {
        let large = ["milione", "milioni", "miliardo", "miliardi"]
            .iter()
            .any(|w| number.ends_with(w));
        if large {
            let number = match number.rsplit_once(' ') {
                Some(("uno", scale)) => format!("un {scale}"),
                _ => number.to_string(),
            };
            format!("{number} di {unit}")
        } else {
            format!("{number} {unit}")
        }
    }

    fn amount_cents(&self, main: &str, cents: &str, minor: &str) -> String {
        format!("{main} e {cents} {minor}").trim_end().to_string()
    }

    fn amount(&self, currency: Currency, int: &str, cents: Option<&str>) -> Option<String> {
        amount(self, currency, int, cents)
    }

    /// "un grado", "ventun gradi".
    fn degrees(&self, spoken: &str, one: bool, unit: Option<&str>) -> Option<String> {
        let word = DATA.degrees[usize::from(!one)];
        let spoken = if spoken.contains(" virgola ") {
            spoken.to_string()
        } else {
            replace_last_word(spoken, "uno", "un")
        };
        let unit = match unit {
            Some("C") => " Celsius",
            Some("F") => " Fahrenheit",
            _ => "",
        };
        Some(format!("{spoken} {word}{unit}"))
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

    fn integer_before_word(&self, digits: &str, next: &str, _: &str) -> Option<String> {
        let next = next.to_lowercase();
        if digits.len() > 1 && digits.starts_with('0') {
            return None;
        }
        if FEMININE_NOUNS.contains(&next.as_str()) {
            return self.cardinal_feminine(digits);
        }
        if MASCULINE_NOUNS.contains(&next.as_str()) {
            return self.cardinal_before_noun(digits, false);
        }
        None
    }

    /// "da uno a venti", "dal dieci a venti", "tra uno e venti".
    fn range_words(&self, start: &str, end: &str, previous: &str) -> String {
        let previous = previous.to_lowercase();
        if previous == "tra" || previous == "fra" {
            format!("{start} e {end}")
        } else if RANGE_STARTS.contains(&previous.as_str()) {
            format!("{start} a {end}")
        } else {
            format!("da {start} a {end}")
        }
    }

    /// "Pio dodicesimo", "Elisabetta seconda", and "secolo diciannovesimo".
    fn roman(&self, value: u64, previous: &str, letters: usize) -> Option<String> {
        let lower = previous.to_lowercase();
        if lower == DATA.century {
            return self.ordinal(&value.to_string(), false);
        }
        if DATA.counting_nouns.contains(&lower.as_str()) {
            return self.cardinal(&value.to_string());
        }
        let feminine = regnal_gender(value, previous, letters, REGNAL_NAMES, FEMININE_NAMES)?;
        self.ordinal(&value.to_string(), feminine)
    }
}
