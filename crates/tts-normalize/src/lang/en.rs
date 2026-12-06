//! English: the reference language.

use crate::language::{BASIC, Data, Language, abbreviations, strip_zeros};

pub(crate) struct English;

/// The books of the Bible, for "John 3:16".
const BIBLE_BOOKS: &[&str] = &[
    "Genesis",
    "Exodus",
    "Leviticus",
    "Numbers",
    "Deuteronomy",
    "Joshua",
    "Judges",
    "Ruth",
    "Samuel",
    "Kings",
    "Chronicles",
    "Ezra",
    "Nehemiah",
    "Esther",
    "Job",
    "Psalm",
    "Psalms",
    "Proverbs",
    "Ecclesiastes",
    "Song",
    "Songs",
    "Solomon",
    "Isaiah",
    "Jeremiah",
    "Lamentations",
    "Ezekiel",
    "Daniel",
    "Hosea",
    "Joel",
    "Amos",
    "Obadiah",
    "Jonah",
    "Micah",
    "Nahum",
    "Habakkuk",
    "Zephaniah",
    "Haggai",
    "Zechariah",
    "Malachi",
    "Matthew",
    "Mark",
    "Luke",
    "John",
    "Acts",
    "Romans",
    "Corinthians",
    "Galatians",
    "Ephesians",
    "Philippians",
    "Colossians",
    "Thessalonians",
    "Timothy",
    "Titus",
    "Philemon",
    "Hebrews",
    "James",
    "Peter",
    "Jude",
    "Revelation",
    "Revelations",
];

static DATA: Data = Data {
    n2words: "en",
    basic: false,
    decimal: '.',
    groups: &[','],
    point: "point",
    fraction_by_digit: true,
    minus: "minus",
    to: "to",
    percent: "percent",
    months: [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    months_case_sensitive: true,
    day_first: false,
    day_ordinal: true,
    time_words: &[
        "at",
        "by",
        "from",
        "until",
        "till",
        "to",
        "before",
        "after",
        "around",
        "about",
        "since",
        "and",
        "or",
        "between",
        "past",
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
    ],
    ordinal_suffixes: &["st", "nd", "rd", "th"],
    counting_nouns: &[
        "chapter", "part", "volume", "vol", "act", "book", "phase", "section", "article", "title",
        "type", "class", "stage", "level", "episode", "season", "psalm", "war",
    ],
    century: "century",
    abbreviations: abbreviations![
        "Mrs." => "Missus" Title, "Mrs" => "Missus" Title, "Mr." => "Mister" Title,
        "Mr" => "Mister" Title, "Ms." => "Miz" Title, "Dr." => "Doctor" Title,
        "Prof." => "Professor" Title, "St." => "Saint" Title, "Nos." => "numbers" Number,
        "No." => "number" Number, "vs." => "versus" Phrase, "e.g." => "for example" Phrase,
        "i.e." => "that is" Phrase, "etc." => "et cetera" PhraseEnd,
    ],
    currencies: [
        ["euro", "euros", "cent", "cents"],
        ["dollar", "dollars", "cent", "cents"],
        ["pound", "pounds", "penny", "pence"],
        ["CFA franc", "CFA francs", "", ""],
    ],
    scales: &["thousand", "million", "billion", "trillion"],
    degrees: ["degree", "degrees"],
    bare_degrees: true,
    units: [
        ["kilometer per hour", "kilometers per hour"],
        ["meter per second", "meters per second"],
        ["square kilometer", "square kilometers"],
        ["square meter", "square meters"],
        ["kilometer", "kilometers"],
        ["centimeter", "centimeters"],
        ["millimeter", "millimeters"],
        ["milligram", "milligrams"],
        ["milliliter", "milliliters"],
        ["kilogram", "kilograms"],
        ["meter", "meters"],
        ["gram", "grams"],
        ["liter", "liters"],
    ],
    fractions: [
        "one half",
        "one third",
        "two thirds",
        "one quarter",
        "three quarters",
    ],
    and: "and",
    plus: "plus",
    equals: "equals",
    number_word: "number",
    about: "about",
    section: ["section", "sections"],
    books: BIBLE_BOOKS,
    capitalized: &["i"],
    capitals_after_number: &["am", "pm"],
    short_words: &[
        "to", "you", "is", "he", "in", "of", "and", "do", "it", "be", "we", "me", "are", "on",
        "my", "at", "as", "all", "go", "by", "one", "if", "out", "an", "up", "no", "so", "us",
        "our", "or", "any", "off", "am", "eat", "old", "yet", "ask", "its", "own", "use", "ago",
        "end", "ate", "age", "air", "yes", "ice", "eye", "oh", "art", "oil", "ill", "act", "arm",
        "add", "ivy", "owe", "ear", "egg", "ass", "hi", "odd", "aid", "ah", "aim", "eve", "era",
        "ewe", "ink", "ye", "oak", "icy", "apt", "owl", "oat", "ha", "ego", "axe", "ox", "ash",
        "uh", "eh", "ant", "ax", "ma", "inn", "awe", "lo", "elf", "um", "err", "yo", "ark", "ace",
        "eel", "ugh", "ow", "arc", "yep", "ape", "elk", "ion", "oft", "oar", "opt", "ore", "aha",
        "ere", "yea", "aye", "pa", "aw", "elm", "aah", "ooh", "ado", "orb", "ebb", "oaf", "ire",
    ],
    ..BASIC
};

impl Language for English {
    fn data(&self) -> &'static Data {
        &DATA
    }

    fn ordinal_with_suffix(&self, digits: &str, suffix: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        let expected = match (n % 10, n % 100) {
            (_, 11..=13) => "th",
            (1, _) => "st",
            (2, _) => "nd",
            (3, _) => "rd",
            _ => "th",
        };
        (suffix == expected).then(|| self.ordinal(digits, false))?
    }

    /// "nineteen sixty-five", "nineteen oh five", "twenty twenty-four"; 2000 to 2009 are
    /// "two thousand eight".
    fn year(&self, digits: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        if !((1100..=1999).contains(&n) || (2010..=2099).contains(&n)) {
            return self.cardinal(digits);
        }
        let high = self.cardinal(&(n / 100).to_string())?;
        let low = n % 100;
        Some(match low {
            0 => format!("{high} hundred"),
            1..=9 => format!("{high} oh {}", self.cardinal(&low.to_string())?),
            _ => format!("{high} {}", self.cardinal(&low.to_string())?),
        })
    }

    fn reads_as_year(&self, digits: &str) -> bool {
        digits.len() == 4
            && digits
                .parse()
                .is_ok_and(|n: u64| (1100..=2099).contains(&n))
    }

    fn amount_cents(&self, main: &str, cents: &str, minor: &str) -> String {
        format!("{main} and {cents} {minor}")
    }

    fn time(&self, hours: u64, minutes: u64, _: bool) -> Option<String> {
        let hour = self.cardinal(&hours.to_string())?;
        let m = minutes.to_string();
        Some(match minutes {
            0 if hours <= 12 => format!("{hour} o'clock"),
            0 => format!("{hour} hundred"),
            1..=9 => format!("{hour} oh {}", self.cardinal(&m)?),
            _ => format!("{hour} {}", self.cardinal(&m)?),
        })
    }

    fn date(&self, day: u64, month: u64, year: &str, _: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = self.ordinal(&day.to_string(), false)?;
        Some(format!("{name} {day}, {}", self.year(year)?))
    }

    /// "Henry the eighth". "I" alone is never a number in English.
    fn roman(&self, value: u64, previous: &str, letters: usize) -> Option<String> {
        if letters == 1 && value == 1 {
            return None;
        }
        let lower = previous.to_lowercase();
        if DATA.counting_nouns.contains(&lower.as_str()) {
            return self.cardinal(&value.to_string());
        }
        let is_name = previous.chars().next().is_some_and(char::is_uppercase);
        if !is_name || letters < 2 || value > 39 {
            return None;
        }
        Some(format!("the {}", self.ordinal(&value.to_string(), false)?))
    }
}
