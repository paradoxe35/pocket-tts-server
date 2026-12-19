//! Swahili (Africa TTS): numbers, decimals ("nukta"), percentages ("asilimia"), amounts (the
//! currency first: "dola tano", "shilingi elfu tano"), units ("kilomita tano"), ranges ("hadi"),
//! dates ("tarehe ishirini na tano Julai …") and abbreviations.
//!
//! Times stay as written. Swahili counts the hours from 6 a.m. ("saa saba" is 1 p.m.), and texts
//! write clock times in either system: "saa 2:00 asubuhi" usually means 8 a.m. (Swahili time),
//! while a timetable's "14:00" is the international clock. The time hook sees neither the "saa"
//! before the digits nor the "asubuhi" after them, so neither reading the digits as written nor
//! converting them is sure to be right.
//! Source: https://en.wikiversity.org/wiki/Swahili_I/Numbers_and_Time.

use crate::language::{BASIC, Data, Language, abbreviations, n2words, strip_zeros};
use n2words::FormKind;

pub(crate) struct Swahili;

/// The books of the Bible, for "Yohana 3:16".
const BIBLE_BOOKS: &[&str] = &[
    "Mwanzo",
    "Kutoka",
    "Walawi",
    "Hesabu",
    "Kumbukumbu",
    "Yoshua",
    "Waamuzi",
    "Ruthu",
    "Samweli",
    "Wafalme",
    "Nyakati",
    "Ezra",
    "Nehemia",
    "Esta",
    "Ayubu",
    "Zaburi",
    "Mithali",
    "Mhubiri",
    "Wimbo",
    "Isaya",
    "Yeremia",
    "Maombolezo",
    "Ezekieli",
    "Danieli",
    "Hosea",
    "Yoeli",
    "Amosi",
    "Obadia",
    "Yona",
    "Mika",
    "Nahumu",
    "Habakuki",
    "Sefania",
    "Hagai",
    "Zekaria",
    "Malaki",
    "Mathayo",
    "Marko",
    "Luka",
    "Yohana",
    "Matendo",
    "Warumi",
    "Wakorintho",
    "Wagalatia",
    "Waefeso",
    "Wafilipi",
    "Wakolosai",
    "Wathesalonike",
    "Timotheo",
    "Tito",
    "Filemoni",
    "Waebrania",
    "Yakobo",
    "Petro",
    "Yuda",
    "Ufunuo",
];

static DATA: Data = Data {
    basic: false,
    point: "nukta",
    minus: "hasi",
    to: "hadi",
    percent: "asilimia",
    months: [
        "Januari", "Februari", "Machi", "Aprili", "Mei", "Juni", "Julai", "Agosti", "Septemba",
        "Oktoba", "Novemba", "Desemba",
    ],
    short_months: &[
        ("Jan", "Januari"),
        ("Feb", "Februari"),
        ("Mac", "Machi"),
        ("Apr", "Aprili"),
        ("Jun", "Juni"),
        ("Jul", "Julai"),
        ("Ago", "Agosti"),
        ("Sep", "Septemba"),
        ("Okt", "Oktoba"),
        ("Nov", "Novemba"),
        ("Des", "Desemba"),
    ],
    // "Saa 12:30" and "Jumatatu 9:00" are times (left as written), not chapter and verse.
    time_words: &[
        "saa", "kuanzia", "tangu", "hadi", "mpaka", "kabla", "baada", "jumatatu", "jumanne",
        "jumatano", "alhamisi", "ijumaa", "jumamosi", "jumapili",
    ],
    // Bw., Bi., S.L.P., n.k., k.v. and mf.: the list of abbreviations of the Rwanda Education
    // Board's Swahili course, https://elearning.reb.rw/mod/resource/view.php?id=6832. The shilling
    // symbols are those of the Wikipedia articles on the Tanzanian, Kenyan and Ugandan shillings;
    // they are only read before a number ("TSh 5,000" is "shilingi elfu tano").
    abbreviations: abbreviations![
        "Bw." => "Bwana" Title, "Bi." => "Bibi" Title, "Dkt." => "Daktari" Title,
        "Prof." => "Profesa" Title,
        "k.m." => "kwa mfano" Phrase, "k.v." => "kama vile" Phrase, "mf." => "mfano" Phrase,
        "S.L.P." => "Sanduku la Posta" Phrase, "n.k." => "na kadhalika" PhraseEnd,
        "TSh" => "shilingi" Number, "Tsh" => "shilingi" Number, "KSh" => "shilingi" Number,
        "Ksh" => "shilingi" Number, "USh" => "shilingi" Number, "Sh." => "shilingi" Number,
        "Sh" => "shilingi" Number, "TZS" => "shilingi" Number, "KES" => "shilingi" Number,
        "UGX" => "shilingi" Number,
    ],
    currencies: [
        ["yuro", "yuro", "senti", "senti"],
        ["dola", "dola", "senti", "senti"],
        ["pauni", "pauni", "peni", "peni"],
        ["faranga CFA", "faranga CFA", "", ""],
    ],
    // The noun comes first: "kilomita tano", "kilomita za mraba mia tano".
    units: &[
        ("km/h", ["kilomita kwa saa", "kilomita kwa saa"]),
        ("m/s", ["mita kwa sekunde", "mita kwa sekunde"]),
        ("km²", ["kilomita ya mraba", "kilomita za mraba"]),
        ("m²", ["mita ya mraba", "mita za mraba"]),
        ("km", ["kilomita", "kilomita"]),
        ("cm", ["sentimita", "sentimita"]),
        ("mm", ["milimita", "milimita"]),
        ("mg", ["miligramu", "miligramu"]),
        ("ml", ["mililita", "mililita"]),
        ("kg", ["kilogramu", "kilogramu"]),
        ("m", ["mita", "mita"]),
        ("g", ["gramu", "gramu"]),
        ("l", ["lita", "lita"]),
        ("min", ["dakika", "dakika"]),
        ("s", ["sekunde", "sekunde"]),
    ],
    abbreviated_units: &["min"],
    and: "na",
    number_word: "namba",
    books: BIBLE_BOOKS,
    one_chapter_books: &["Yohana"],
    scales: &["elfu", "milioni", "bilioni"],
    scale_symbols: &[
        ("k", ["", ""]),
        ("K", ["", ""]),
        ("M", ["milioni", "milioni"]),
        ("B", ["bilioni", "bilioni"]),
        ("bn", ["bilioni", "bilioni"]),
    ],
    mixed_fractions: ["nusu", "theluthi", "theluthi mbili", "robo", "robo tatu"],
    phone_words: &["simu", "tel", "piga"],
    ..BASIC
};

const ONES: [&str; 10] = [
    "sifuri", "moja", "mbili", "tatu", "nne", "tano", "sita", "saba", "nane", "tisa",
];
const TENS: [&str; 10] = [
    "",
    "kumi",
    "ishirini",
    "thelathini",
    "arobaini",
    "hamsini",
    "sitini",
    "sabini",
    "themanini",
    "tisini",
];

fn below_hundred(n: u64) -> String {
    let (tens, units) = ((n / 10) as usize, (n % 10) as usize);
    match (tens, units) {
        (0, u) => ONES[u].to_string(),
        (t, 0) => TENS[t].to_string(),
        (t, u) => format!("{} na {}", TENS[t], ONES[u]),
    }
}

/// 0 to 999: "mia tano sabini na mbili", "mia nane na tano".
fn below_thousand(n: u64) -> String {
    let rest = n % 100;
    match n / 100 {
        0 => below_hundred(rest),
        h if rest == 0 => format!("mia {}", ONES[h as usize]),
        h if rest < 10 => format!("mia {} na {}", ONES[h as usize], ONES[rest as usize]),
        h => format!("mia {} {}", ONES[h as usize], below_hundred(rest)),
    }
}

/// The word for hundred, thousand, million and billion before its multiplier ("mia mbili", "elfu
/// tano", "milioni mbili", "elfu mia moja"). "na" joins tens to units, and joins a hundred or a
/// larger scale to what follows when the hundreds are empty ("mia nane na tano", "elfu moja na
/// tano", "elfu mbili na ishirini na nne"); a hundreds group follows a scale without "na" ("elfu
/// moja mia mbili", "elfu moja mia tisa sitini na tano").
/// Sources: https://elon.io/grammar/swahili/numbers/hundreds-thousands-millions and
/// https://www.languagesandnumbers.com/how-to-count-in-swahili/en/swa/ (whose "elfu moja na mia
/// nne na thelathini", "na" before every group, is the other accepted style).
/// n2words is not used: it reads 1100 "elfu moja mia" and 1,000,100 "milioni moja mia".
pub(crate) fn cardinal(n: u64) -> Option<String> {
    if n < 1000 {
        return Some(below_thousand(n));
    }
    if n >= 1_000_000_000_000 {
        return None;
    }
    let mut parts = Vec::new();
    for (scale, word) in [
        (1_000_000_000, "bilioni"),
        (1_000_000, "milioni"),
        (1_000, "elfu"),
    ] {
        let count = n / scale % 1000;
        if count > 0 {
            parts.push(format!("{word} {}", below_thousand(count)));
        }
    }
    match n % 1000 {
        0 => {}
        rest if rest < 100 => parts.push(format!("na {}", below_hundred(rest))),
        rest => parts.push(below_thousand(rest)),
    }
    Some(parts.join(" "))
}

impl Language for Swahili {
    fn data(&self) -> &'static Data {
        &DATA
    }

    /// "Yohana wa kwanza", "Wakorintho wa pili": the number follows the book.
    fn numbered_book(&self, number: u64, book: &str) -> Option<String> {
        Some(format!(
            "{book} {}",
            self.ordinal(&number.to_string(), false)?
        ))
    }

    /// "tano hadi kumi", and the currency of an amount first: "dola tano hadi milioni mbili".
    fn range_words(&self, start: &str, end: &str, _: &str) -> String {
        let currency = DATA
            .currencies
            .iter()
            .map(|c| c[1])
            .chain([DATA.real[1]])
            .filter(|c| !c.is_empty())
            .find(|c| end.starts_with(&format!("{c} ")));
        match currency {
            Some(c) => format!("{c} {start} hadi {}", &end[c.len() + 1..]),
            None => format!("{start} hadi {end}"),
        }
    }

    /// The currency, the scale, then the number: "dola milioni moja nukta tano".
    fn amount_scale(&self, number: &str, scale: &str, plural: &str) -> String {
        format!("{plural} {scale} {number}")
    }

    fn spell(&self, kind: FormKind, digits: &str) -> Option<String> {
        match kind {
            FormKind::Cardinal => cardinal(strip_zeros(digits).parse().ok()?),
            _ => n2words("sw", kind, digits, &[]),
        }
    }

    /// "asilimia ishirini na tano".
    fn percent(&self, spoken: &str) -> Option<String> {
        Some(format!("asilimia {spoken}"))
    }

    /// "dola arobaini na tano".
    fn amount_main(&self, number: &str, unit: &str) -> String {
        format!("{unit} {number}")
    }

    fn amount_cents(&self, main: &str, cents: &str, minor: &str) -> String {
        format!("{main} na {minor} {cents}")
    }

    /// "kilomita tano", "mita mbili nukta tano", "kilomita ya mraba moja".
    fn unit(&self, words: [&'static str; 2], int: &str, fraction: Option<&str>) -> Option<String> {
        let [one, many] = words;
        let (name, number) = match fraction {
            Some(fraction) => (many, self.decimal(int, fraction)?),
            None if strip_zeros(int) == "1" => (one, self.cardinal(int)?),
            None => (many, self.cardinal(int)?),
        };
        Some(format!("{name} {number}"))
    }

    /// "tarehe ishirini na tano Julai elfu moja mia tisa sitini na tano", as a date written in
    /// full ("tarehe 25 Julai 1965") is read; "tarehe" is not repeated after "tarehe".
    fn date(&self, day: u64, month: u64, year: &str, previous: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let date = format!(
            "{} {name} {}",
            self.cardinal(&day.to_string())?,
            self.cardinal(year)?
        );
        Some(if previous.eq_ignore_ascii_case("tarehe") {
            date
        } else {
            format!("tarehe {date}")
        })
    }
}
