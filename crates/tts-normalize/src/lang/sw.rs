//! Swahili (Africa TTS): numbers, decimals ("nukta"; "2,5", and "1.000" where the point can only
//! separate thousands, see `Data::decimal_comma`), percentages ("asilimia"), amounts (the currency
//! first: "dola tano", "shilingi za Kenya elfu tano", "faranga za Kongo elfu tano"), units
//! ("kilomita tano"), fractions ("nusu", "robo tatu"), ranges ("hadi"), dates ("tarehe ishirini na
//! tano Julai …"), ordinals ("wa saba", "Kidato cha nne"), Roman numerals after a name ("Louis wa
//! kumi na nne"), clock times and abbreviations.
//!
//! Clock times are read the Swahili way, whose hours count from 6 o'clock: 07:00 is "saa moja
//! asubuhi", 13:00 "saa saba mchana", 19:30 "saa moja na nusu usiku", 00:00 "saa sita usiku". The
//! minutes follow the hour: "na dakika kumi", "na robo" (:15), "na nusu" (:30), and past the half
//! the next hour less the rest: "saa tatu kasorobo" (8:45), "saa tatu kasoro dakika tano" (8:55).
//! The part of the day follows the time of the 24-hour clock: alfajiri from 4 to 6, asubuhi from 7
//! to 11, mchana from 12 to 15, jioni from 16 to 18, usiku from 19 to 3. It is said only where the
//! clock is sure: a leading zero ("08:00"), an hour of 0 or 13 to 24, "am" or "pm" ("10:30 pm"; the
//! period at the end of "p.m." stays only where it may end a sentence, as that of "etc." does), or
//! a range or a list of times, which a timetable writes on the 24-hour clock ("9:00-17:00", "8:00,
//! 10:00 na 14:00"). "1:00" alone is "saa saba", without the part of the day.
//! A text writes clock times in either system. "saa" before an hour of 1 to 12 that is not sure
//! ("saa 6:10", "saa 12:30") says the text already counts the Swahili way: the hour is read as
//! written ("saa sita na dakika kumi"). A part of the day after the time is kept and not added
//! again: the hour is read as written when that part fits it on the Swahili clock ("saa 2:00
//! asubuhi" is "saa mbili asubuhi", 8 a.m.), converted when it fits the 24-hour clock ("5:00
//! alfajiri", "saa 12:00 mchana" are "saa kumi na moja alfajiri", "saa sita mchana"), and left as
//! written when it fits neither ("14:00 asubuhi"). "saa 2" alone is a number ("saa mbili", which is
//! also two hours), and a time with seconds stays as written.
//! Sources: lesson 17 of the Kiswahili course of the University of Kansas
//! (https://kiswahili.ku.edu/sites/kiswahili/files/documents/lessons/lesson_17.pdf: the table of
//! the 24 hours with their parts of the day, "saa kumi na dakika kumi jioni", "na robo", "na nusu",
//! and "kasororobo", written here the common way, "kasorobo"),
//! https://en.wikiversity.org/wiki/Swahili_I/Numbers_and_Time ("saa mbili kasorobo asubuhi",
//! 7:45) and https://elon.io/grammar/swahili/numbers/clock-east-african-time ("kasoro" with the
//! next hour, "saa nne kasoro dakika tano asubuhi", 9:55).

use crate::language::{BASIC, Clock, Data, Language, abbreviations, n2words, strip_zeros};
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
    groups: &[',', '.'],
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
    // "Saa 12:30" and "Jumatatu 9:00" are times, not chapter and verse.
    time_words: &[
        "saa", "kuanzia", "tangu", "hadi", "mpaka", "kabla", "baada", "jumatatu", "jumanne",
        "jumatano", "alhamisi", "ijumaa", "jumamosi", "jumapili",
    ],
    hours_word: true,
    // "7e" and "7th", as French and English texts write them.
    ordinal_suffixes: &["ème", "ère", "er", "e", "th", "st", "nd", "rd"],
    counting_nouns: &["sura", "sehemu", "kifungu", "ibara", "juzuu"],
    // Bw., Bi., S.L.P., n.k., k.v. and mf.: the list of abbreviations of the Rwanda Education
    // Board's Swahili course, https://elearning.reb.rw/mod/resource/view.php?id=6832. The shilling
    // symbols are those of the Wikipedia articles on the Tanzanian, Kenyan and Ugandan shillings;
    // they are only read before a number ("TSh 5,000" is "shilingi za Tanzania elfu tano", as
    // "dola za Marekani" names the dollar). Dr., Mch., Mhe. and Mwl. are the usual abbreviations
    // of Daktari, Mchungaji, Mheshimiwa and Mwalimu in Tanzanian and Kenyan texts.
    abbreviations: abbreviations![
        "Bw." => "Bwana" Title, "Bi." => "Bibi" Title, "Dkt." => "Daktari" Title,
        "Dr." => "Daktari" Title, "Prof." => "Profesa" Title, "Mch." => "Mchungaji" Title,
        "Mhe." => "Mheshimiwa" Title, "Mwl." => "Mwalimu" Title,
        "k.m." => "kwa mfano" Phrase, "k.v." => "kama vile" Phrase, "mf." => "mfano" Phrase,
        "S.L.P." => "Sanduku la Posta" Phrase, "n.k." => "na kadhalika" PhraseEnd,
        "TSh." => "shilingi za Tanzania" Number, "Tsh." => "shilingi za Tanzania" Number,
        "KSh." => "shilingi za Kenya" Number, "Ksh." => "shilingi za Kenya" Number,
        "USh." => "shilingi za Uganda" Number,
        "TSh" => "shilingi za Tanzania" Number, "Tsh" => "shilingi za Tanzania" Number,
        "TZS" => "shilingi za Tanzania" Number, "KSh" => "shilingi za Kenya" Number,
        "Ksh" => "shilingi za Kenya" Number, "KES" => "shilingi za Kenya" Number,
        "USh" => "shilingi za Uganda" Number, "UGX" => "shilingi za Uganda" Number,
        "Sh." => "shilingi" Number, "Sh" => "shilingi" Number,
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
    fractions: ["nusu", "theluthi", "theluthi mbili", "robo", "robo tatu"],
    mixed_fractions: ["nusu", "theluthi", "theluthi mbili", "robo", "robo tatu"],
    phone_words: &["simu", "tel", "piga"],
    decimal_comma: true,
    // The Congolese franc, https://en.wikipedia.org/wiki/Congolese_franc ("FC", "CDF"), and its
    // centime ("santimu").
    local_currencies: &[(
        &["FC", "CDF"],
        ["faranga ya Kongo", "faranga za Kongo", "santimu", "santimu"],
    )],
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

/// The parts of the day, after which an hour is in Swahili time already.
const DAY_PARTS: [&str; 8] = [
    "alfajiri",
    "asubuhi",
    "adhuhuri",
    "mchana",
    "alasiri",
    "jioni",
    "magharibi",
    "usiku",
];

/// Nouns before an ordinal and the connective of their class: "Kidato cha nne", "Darasa la saba".
/// Source: https://elon.io/grammar/swahili/agreement/ordinal-concord ("kitabu cha tatu", "gari la
/// pili", the connective of each class before the ordinal).
const NOUNS: [(&str, &str); 7] = [
    ("kidato", "cha"),
    ("darasa", "la"),
    ("toleo", "la"),
    ("hatua", "ya"),
    ("awamu", "ya"),
    ("kitabu", "cha"),
    ("mkutano", "wa"),
];

/// Capitalized words after which a Roman numeral is no ruler's number ("Vita vya Dunia II").
const NOT_NAMES: [&str; 1] = ["dunia"];

/// The words of a connective before an ordinal ("wa", "ya": "karne ya 19th").
const CONNECTIVES: [&str; 10] = [
    "wa", "ya", "la", "cha", "vya", "za", "kwa", "pa", "mwa", "ka",
];

/// The part of the day of an hour of the 24-hour clock.
fn day_part(hours: u64) -> &'static str {
    match hours % 24 {
        4..=6 => "alfajiri",
        7..=11 => "asubuhi",
        12..=15 => "mchana",
        16..=18 => "jioni",
        _ => "usiku",
    }
}

/// Whether the part of the day `part` may say the hour `hours` of the 24-hour clock, with the
/// hours around its edges that texts also give it ("saa kumi mchana", 4 p.m.; "saa moja jioni",
/// 7 p.m.; "saa kumi usiku", 4 a.m.).
fn fits(part: &str, hours: u64) -> bool {
    let h = hours % 24;
    match part {
        "alfajiri" => (4..=6).contains(&h),
        "asubuhi" => (6..=11).contains(&h),
        "adhuhuri" => (12..=13).contains(&h),
        "mchana" => (12..=16).contains(&h),
        "alasiri" => (15..=17).contains(&h),
        "jioni" => (16..=19).contains(&h),
        "magharibi" => (18..=19).contains(&h),
        "usiku" => h >= 19 || h <= 4,
        _ => false,
    }
}

/// An hour of the Swahili clock, 1 to 12, and its minutes: "saa nne na nusu", "saa tatu
/// kasorobo" (the hour before less a quarter), "saa tatu kasoro dakika tano".
fn swahili_time(hour: u64, minutes: u64) -> Option<String> {
    let next = hour % 12 + 1;
    let name = |h: u64| cardinal(h);
    Some(match minutes {
        0 => format!("saa {}", name(hour)?),
        15 => format!("saa {} na robo", name(hour)?),
        30 => format!("saa {} na nusu", name(hour)?),
        1..=30 => format!("saa {} na dakika {}", name(hour)?, name(minutes)?),
        45 => format!("saa {} kasorobo", name(next)?),
        _ => format!("saa {} kasoro dakika {}", name(next)?, name(60 - minutes)?),
    })
}

impl Swahili {
    /// The ordinal `n` after a connective, without one: "kwanza", "pili", "saba".
    fn connected(&self, n: u64, previous: &str) -> Option<String> {
        if !CONNECTIVES.contains(&previous) {
            return None;
        }
        Some(match n {
            1 => "kwanza".into(),
            2 => "pili".into(),
            n => self.cardinal(&n.to_string())?,
        })
    }

    /// The ordinal `n` after a noun of `NOUNS`, with its connective: "cha nne".
    fn agreeing(&self, n: u64, previous: &str) -> Option<String> {
        let (_, connective) = NOUNS.iter().find(|(noun, _)| *noun == previous)?;
        Some(format!("{connective} {}", self.connected(n, connective)?))
    }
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
            .chain(DATA.local_currencies.iter().map(|(_, c)| c[1]))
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

    /// "wa kwanza", "wa pili", then "wa" and the number: "wa saba", "wa kumi na nne".
    /// Source: https://elon.io/grammar/swahili/agreement/ordinal-concord ("mtoto wa kwanza").
    fn ordinal(&self, digits: &str, _: bool) -> Option<String> {
        Some(match strip_zeros(digits) {
            "0" => return None,
            "1" => "wa kwanza".into(),
            "2" => "wa pili".into(),
            _ => format!("wa {}", self.cardinal(digits)?),
        })
    }

    /// "7e", "7th": "wa saba", and "saba" after a connective that is written ("karne ya 19th").
    fn ordinal_after(&self, digits: &str, suffix: &str, previous: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        let fits = match suffix {
            "er" | "ère" => n == 1,
            "st" => n % 10 == 1 && n % 100 != 11,
            "nd" => n % 10 == 2 && n % 100 != 12,
            "rd" => n % 10 == 3 && n % 100 != 13,
            "th" => !matches!(n % 10, 1..=3) || (11..=13).contains(&(n % 100)),
            _ => n > 1,
        };
        if !fits {
            return None;
        }
        let lower = previous.to_lowercase();
        self.agreeing(n, &lower)
            .or_else(|| self.connected(n, &lower))
            .or_else(|| self.ordinal(digits, false))
    }

    /// "Louis wa kumi na nne", "Yohane Paulo wa pili".
    fn regnal(&self, value: u64) -> Option<String> {
        self.ordinal(&value.to_string(), false)
    }

    /// A Roman numeral after a counting noun ("sura III" is "sura tatu"), a noun of `NOUNS` ("Kidato
    /// IV" is "Kidato cha nne"), a connective ("Kidato cha IV") or a name ("Louis XIV" is "Louis wa
    /// kumi na nne"); after a word of `NOT_NAMES` ("Vita vya Dunia II") it stays as written.
    fn roman(&self, value: u64, previous: &str, letters: usize) -> Option<String> {
        let lower = previous.to_lowercase();
        if DATA.counting_nouns.contains(&lower.as_str()) {
            return self.cardinal(&value.to_string());
        }
        if value > 39 || NOT_NAMES.contains(&lower.as_str()) {
            return None;
        }
        if let Some(spoken) = self.agreeing(value, &lower) {
            return Some(spoken);
        }
        if letters < 2 {
            return None;
        }
        if let Some(spoken) = self.connected(value, &lower) {
            return Some(spoken);
        }
        previous
            .starts_with(char::is_uppercase)
            .then(|| self.regnal(value))?
    }

    /// "1/2" after "tarehe" is a date ("tarehe moja Februari"), and after "ukurasa" (page) a
    /// page; elsewhere a fraction.
    fn fraction_after(&self, numerator: u32, denominator: u32, previous: &str) -> Option<String> {
        match previous.to_lowercase().as_str() {
            "tarehe" => Some(format!(
                "{} {}",
                self.cardinal(&numerator.to_string())?,
                self.month_name(denominator.into())?
            )),
            "ukurasa" | "kurasa" => None,
            _ => self.fraction(numerator, denominator).map(str::to_string),
        }
    }

    /// The Swahili clock, see the module documentation.
    fn clock_time(&self, clock: &Clock) -> Option<(String, usize)> {
        let half = clock.half();
        let next = clock.next_word();
        let written_part = DAY_PARTS.contains(&next.as_str()).then_some(next.as_str());
        let hours = match half {
            Some(_) if !(1..=12).contains(&clock.hours) => return None,
            Some((pm, _)) => clock.hours % 12 + if pm { 12 } else { 0 },
            None => clock.hours,
        };
        let clear = half.is_some() || clock.padded || hours == 0 || hours > 12;
        let sure = clear || clock.listed;
        let saa = |word: &str| word.eq_ignore_ascii_case("saa");
        let as_written = match written_part {
            Some(part) if !clear && (fits(part, hours + 6) || fits(part, hours + 18)) => true,
            Some(part) if fits(part, hours) => false,
            Some(_) => return None,
            None => !sure && saa(clock.first_previous),
        };
        let time = if as_written {
            swahili_time(hours, clock.minutes)?
        } else {
            let hour = (hours + 6) % 12;
            swahili_time(if hour == 0 { 12 } else { hour }, clock.minutes)?
        };
        let time = match written_part {
            None if sure => format!("{time} {}", day_part(hours)),
            _ => time,
        };
        let time = match time.strip_prefix("saa ") {
            Some(rest) if saa(clock.previous) => rest.to_string(),
            _ => time,
        };
        Some((time, half.map_or(0, |(_, taken)| taken)))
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
