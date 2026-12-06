//! Dutch.

use crate::language::{
    BASIC, Currency, Data, Language, abbreviations, capitalize, n2words, strip_zeros,
};
use n2words::FormKind;

pub(crate) struct Dutch;

/// The books of the Bible, for "Johannes 3:16".
const BIBLE_BOOKS: &[&str] = &[
    "Genesis",
    "Exodus",
    "Leviticus",
    "Numeri",
    "Deuteronomium",
    "Jozua",
    "Richteren",
    "Rechters",
    "Ruth",
    "Samuël",
    "Samuel",
    "Koningen",
    "Kronieken",
    "Ezra",
    "Nehemia",
    "Ester",
    "Esther",
    "Job",
    "Psalm",
    "Psalmen",
    "Spreuken",
    "Prediker",
    "Hooglied",
    "Jesaja",
    "Jeremia",
    "Klaagliederen",
    "Ezechiël",
    "Ezechiel",
    "Daniël",
    "Daniel",
    "Hosea",
    "Joël",
    "Amos",
    "Obadja",
    "Jona",
    "Micha",
    "Nahum",
    "Habakuk",
    "Sefanja",
    "Zefanja",
    "Haggai",
    "Zacharia",
    "Maleachi",
    "Matteüs",
    "Mattheüs",
    "Markus",
    "Lucas",
    "Lukas",
    "Johannes",
    "Handelingen",
    "Romeinen",
    "Korintiërs",
    "Korinthiërs",
    "Galaten",
    "Efeziërs",
    "Filippenzen",
    "Kolossenzen",
    "Tessalonicenzen",
    "Thessalonicenzen",
    "Timoteüs",
    "Timotheüs",
    "Titus",
    "Filemon",
    "Hebreeën",
    "Jakobus",
    "Petrus",
    "Judas",
    "Openbaring",
];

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
    hour_word_after: "uur",
    ordinal_suffixes: &["ste", "de", "e"],
    roman_suffixes: &["ste", "de", "e"],
    counting_nouns: &[
        "hoofdstuk",
        "deel",
        "boek",
        "akte",
        "artikel",
        "psalm",
        "bijlage",
        "band",
        "fase",
        "klasse",
        "type",
        "sectie",
        "niveau",
        "seizoen",
        "aflevering",
        "jaargang",
        "titel",
        "groep",
    ],
    century: "eeuw",
    abbreviations: abbreviations![
        "dhr." => "de heer" Phrase, "Dhr." => "De heer" Phrase, "mevr." => "mevrouw" Phrase,
        "Mevr." => "Mevrouw" Phrase, "dr." => "doctor" Phrase, "Dr." => "doctor" Title,
        "drs." => "doctorandus" Phrase, "ir." => "ingenieur" Phrase,
        "prof." => "professor" Phrase, "Prof." => "professor" Title, "mr." => "meester" Title,
        "St." => "Sint" Title, "nr." => "nummer" Number, "Nr." => "nummer" Number,
        "blz." => "bladzijde" Number, "art." => "artikel" Number, "Art." => "artikel" Number,
        "bijv." => "bijvoorbeeld" Phrase, "Bijv." => "Bijvoorbeeld" Phrase,
        "d.w.z." => "dat wil zeggen" Phrase, "D.w.z." => "Dat wil zeggen" Phrase,
        "o.a." => "onder andere" Phrase, "m.a.w." => "met andere woorden" Phrase,
        "i.p.v." => "in plaats van" Phrase, "m.b.t." => "met betrekking tot" Phrase,
        "t.a.v." => "ten aanzien van" Phrase, "t.o.v." => "ten opzichte van" Phrase,
        "t/m" => "tot en met" Phrase, "ca." => "circa" Phrase, "Ca." => "Circa" Phrase,
        "evt." => "eventueel" Phrase, "incl." => "inclusief" Phrase,
        "excl." => "exclusief" Phrase, "resp." => "respectievelijk" Phrase,
        "vgl." => "vergelijk" Phrase, "a.s." => "aanstaande" PhraseEnd,
        "mln." => "miljoen" PhraseEnd, "mld." => "miljard" PhraseEnd,
        "v. Chr." => "voor Christus" PhraseEnd, "v.Chr." => "voor Christus" PhraseEnd,
        "n. Chr." => "na Christus" PhraseEnd, "n.Chr." => "na Christus" PhraseEnd,
        "e.d." => "en dergelijke" PhraseEnd, "enz." => "enzovoort" PhraseEnd,
        "etc." => "et cetera" PhraseEnd,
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
    books: BIBLE_BOOKS,
    short_words: &[
        "ik", "de", "is", "een", "je", "in", "te", "ze", "op", "we", "en", "er", "om", "aan", "me",
        "als", "uit", "zo", "al", "ons", "of", "ga", "nu", "erg", "uw", "ook", "af", "uur", "ge",
        "na", "eet", "één", "oud", "ja", "elk", "arm", "at", "oom", "ijs", "oog", "hè", "oké",
        "oma", "ene", "opa", "hé", "oh", "ei", "elf", "oor", "ie", "eer", "aap", "eng", "la", "as",
        "ah", "ach", "uwe", "oei", "uil", "eis", "pa", "da", "zó", "ui", "ho", "ha", "erf", "ma",
        "oke", "eik", "óf", "eh", "au", "aas", "ers",
    ],
    ..BASIC
};

/// "honderdvierendertig" and "honderdeerste" as one word, where `n2words` puts a space after
/// "honderd" ("twaalfhonderd vierendertig"); "honderd miljoen" keeps it.
fn join_hundreds(words: &str) -> String {
    let mut out = String::with_capacity(words.len());
    let mut rest = words;
    while let Some(at) = rest.find("honderd ") {
        let (head, tail) = rest.split_at(at + "honderd".len());
        out.push_str(head);
        let next = &tail[1..];
        let scale = ["duizend", "miljoen", "miljard"]
            .iter()
            .any(|s| next.starts_with(s));
        if scale {
            out.push(' ');
        }
        rest = next;
    }
    out.push_str(rest);
    out
}

impl Language for Dutch {
    fn data(&self) -> &'static Data {
        &DATA
    }

    /// "IJssel", "IJsland": the digraph "ij" is one letter.
    fn capitalize(&self, word: &str) -> String {
        match word.strip_prefix("ij") {
            Some(rest) => format!("IJ{rest}"),
            None => capitalize(word),
        }
    }

    /// "duizend tweehonderdvierendertig", "honderdeerste", "miljoenste". Only years say
    /// "twaalfhonderd".
    fn spell(&self, kind: FormKind, digits: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        if n > DATA.max {
            return None;
        }
        if matches!(kind, FormKind::Cardinal) && (1100..=1999).contains(&n) {
            return Some(format!(
                "duizend {}",
                self.spell(kind, &(n - 1000).to_string())?
            ));
        }
        let words = join_hundreds(&n2words(DATA.n2words, kind, digits, &[])?);
        Some(match kind {
            FormKind::Ordinal => words.strip_prefix("een ").unwrap_or(&words).into(),
            _ => words,
        })
    }

    /// "1e", "2de", "8ste", "20ste", "102de".
    fn ordinal_with_suffix(&self, digits: &str, suffix: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        let last = n % 100;
        let ste = matches!(last, 0 | 1 | 8) || last >= 20;
        match suffix {
            "e" => self.ordinal(digits, false),
            "ste" if ste => self.ordinal(digits, false),
            "de" if !ste => self.ordinal(digits, false),
            _ => None,
        }
    }

    /// "negenennegentig cent" for less than a euro.
    fn amount(&self, currency: Currency, int: &str, cents: Option<&str>) -> Option<String> {
        let [one, many, minor_one, minor_many] = DATA.currencies[currency as usize];
        match cents {
            Some(c) if c.len() == 2 && strip_zeros(int) == "0" && strip_zeros(c) != "0" => {
                let minor = if strip_zeros(c) == "1" {
                    minor_one
                } else {
                    minor_many
                };
                Some(format!("{} {minor}", self.cardinal(c)?))
            }
            Some(fraction) if fraction.len() != 2 => {
                Some(format!("{} {many}", self.decimal(int, fraction)?))
            }
            _ => {
                let unit = if strip_zeros(int) == "1" { one } else { many };
                let main = format!("{} {unit}", self.cardinal(int)?);
                match cents.filter(|c| strip_zeros(c) != "0") {
                    Some(c) => Some(format!("{main} {}", self.cardinal(c)?)),
                    None => Some(main),
                }
            }
        }
    }

    /// "negentienvijfenzestig", "negentienhonderdvijf", "tweeduizend vierentwintig".
    fn year(&self, digits: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        if !(1100..=1999).contains(&n) {
            return self.cardinal(digits);
        }
        let high = self.cardinal(&(n / 100).to_string())?;
        Some(match n % 100 {
            0 => format!("{high}honderd"),
            low @ 1..=9 => format!("{high}honderd{}", self.cardinal(&low.to_string())?),
            low => format!("{high}{}", self.cardinal(&low.to_string())?),
        })
    }

    fn reads_as_year(&self, digits: &str) -> bool {
        digits.len() == 4
            && digits
                .parse()
                .is_ok_and(|n: u64| (1100..=1999).contains(&n))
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

    /// "Willem de Derde".
    fn regnal(&self, value: u64) -> Option<String> {
        let ordinal = self.ordinal(&value.to_string(), false)?;
        let mut chars = ordinal.chars();
        let first = chars.next()?.to_uppercase();
        Some(format!("de {first}{}", chars.as_str()))
    }
}
