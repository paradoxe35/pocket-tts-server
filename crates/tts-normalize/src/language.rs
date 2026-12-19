//! What a language provides to the normalizer: a table of words and separators (`Data`) and a
//! `Language` trait whose default methods read numbers, amounts, units and Roman numerals from it.
//! A language module overrides only what its grammar needs (times, dates, gender, word order).

use n2words::FormKind;
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AbbreviationKind {
    /// Before a capitalized name: "Mr. Smith". The period goes.
    Title,
    /// Before a number: "No. 10".
    Number,
    /// A currency before an amount: "TSh 5,000".
    Currency,
    /// Inside a sentence: "e.g.". The period goes.
    Phrase,
    /// May end a sentence, whose period then stays: "etc.".
    PhraseEnd,
}

pub(crate) struct Abbreviation {
    pub(crate) written: &'static str,
    pub(crate) spoken: &'static str,
    pub(crate) kind: AbbreviationKind,
}

/// A list of abbreviations: `abbreviations!["Mr." => "Mister" Title, ...]`. Put the longer of two
/// abbreviations that start alike first ("Mrs." before "Mr").
macro_rules! abbreviations {
    ($($written:literal => $spoken:literal $kind:ident),* $(,)?) => {
        &[$($crate::language::Abbreviation {
            written: $written,
            spoken: $spoken,
            kind: $crate::language::AbbreviationKind::$kind,
        }),*]
    };
}
pub(crate) use abbreviations;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Currency {
    Euro,
    Dollar,
    Pound,
    Cfa,
    /// The Brazilian real, written "R$ 10".
    Real,
    /// The currency at this place in `Data::local_currencies`.
    Local(usize),
}

/// The table of a language. An empty word or list turns its pattern off: the text stays as written.
pub(crate) struct Data {
    /// The `n2words` language that spells numbers (`"en"`, `"pt-BR"`), or empty.
    pub(crate) n2words: &'static str,
    /// The largest number spelled out; larger ones stay digits.
    pub(crate) max: u64,
    /// Only numbers, decimals and percentages: no dates, times, amounts, units or symbols.
    pub(crate) basic: bool,

    pub(crate) decimal: char,
    /// Thousands separators, spaces included where the language groups digits with spaces.
    pub(crate) groups: &'static [char],
    /// The decimal point word ("point", "virgule").
    pub(crate) point: &'static str,
    /// Decimals read digit by digit ("three point one four") rather than as a number.
    pub(crate) fraction_by_digit: bool,
    pub(crate) minus: &'static str,
    /// The word of a range: "1-20" is "1 to 20".
    pub(crate) to: &'static str,
    pub(crate) percent: &'static str,

    pub(crate) months: [&'static str; 12],
    pub(crate) months_case_sensitive: bool,
    /// Abbreviated month names and the names they stand for ("Dec" for "December", "déc" for
    /// "décembre"), as written without their period; read only next to a day ("Dec. 25", "25 déc.
    /// 2024"), so that "Mar" or "Jan" alone stays a word or a name.
    pub(crate) short_months: &'static [(&'static str, &'static str)],
    /// Abbreviated weekday names and the names they stand for ("Mon" for "Monday"); read only
    /// before a date ("Mon, Jan 6", "lun. 6 janv.").
    pub(crate) short_weekdays: &'static [(&'static str, &'static str)],
    /// Abbreviated months that are also words of the language ("set" in Italian), lowercase: read
    /// only before a year, as those of `short_words` are.
    pub(crate) short_month_words: &'static [&'static str],
    /// Dates written day first (15/03/2024); otherwise only unambiguous dates are read.
    pub(crate) day_first: bool,
    /// A day next to a month name is an ordinal: "July 4" is "July fourth".
    pub(crate) day_ordinal: bool,
    /// The word between a day and its month ("3 de agosto"), or empty.
    pub(crate) day_of: &'static str,
    /// How "1" before a month name is read ("premier mai"), or empty.
    pub(crate) first_of_month: &'static str,

    /// Words before "3:16" that make it a time rather than a chapter and verse (lowercase).
    pub(crate) time_words: &'static [&'static str],
    /// The "12h30" notation.
    pub(crate) hours_word: bool,
    /// The word that may follow a time and belongs to it ("12:30 Uhr").
    pub(crate) hour_word_after: &'static str,

    /// Suffixes that make an ordinal of the digits before them ("1st", "2e"), longest first.
    pub(crate) ordinal_suffixes: &'static [&'static str],
    /// German ordinals: "25." before these words or a month name.
    pub(crate) ordinal_period_nouns: &'static [&'static str],
    /// Suffixes that make an ordinal of a Roman numeral ("XIXe"), longest first.
    pub(crate) roman_suffixes: &'static [&'static str],
    /// The period after a Roman numeral marks it as an ordinal ("Ludwig XIV. war"), and goes
    /// before a comma or a lowercase word.
    pub(crate) roman_period: bool,
    /// Books whose chapter and verse follow them ("Jean 3:16", "Jean 3.16"), as written.
    pub(crate) books: &'static [&'static str],
    /// Their usual abbreviations, as written, and the names read for them ("Jn", "Jean"; "Röm",
    /// "Römer"); they include the books of `book_first_names`. One written with its period is a
    /// book only before it ("Ro."): without it, it may be a name or a word.
    pub(crate) book_abbreviations: &'static [(&'static str, &'static str)],
    /// Those that are also first names or words ("Tim", "Jos", "Mat"): before "2,3" a decimal, and
    /// before "6:30" a time when a time marker follows or the minutes are "00"; before "10.7" a
    /// chapter and verse where the decimal point is a comma and verses follow no comma.
    pub(crate) book_first_names: &'static [&'static str],
    /// A first name of `book_first_names` before a time that may be a clock time is a name, the
    /// time read as one, even with minutes that are not "00" ("Zamu: Isa 10:30"; "Isa 40:31" is
    /// a chapter and verse), as names come before times in lists of turns; unless it opens a
    /// bracket or follows a semicolon, as the book of a reference in a list does ("(Mark 4:20)").
    pub(crate) first_names_before_times: bool,
    /// Words after which a first name of `book_first_names` names its book before a time ("cf.
    /// Mark 4:20", "Saint Luke 8:14"), lowercase.
    pub(crate) citing_words: &'static [&'static str],
    /// The articles, lowercase: after one, a first name or an abbreviation without a period that
    /// is also a common word is a word, not a book ("le Mal 10:30"); "le Ps 23:1" is a book.
    pub(crate) articles: &'static [&'static str],
    /// Chapters and verses are written with a comma ("Joh 3,16") and times with a colon: after a
    /// weekday that names a book ("1. Mo."), "19:30" is a time.
    pub(crate) comma_verses: bool,
    /// Words after "6:30" that make it a time after a first name that is also a book ("Phil 6:30
    /// pm"), lowercase.
    pub(crate) time_markers: &'static [&'static str],
    /// The book whose second and third books have one chapter, after which a verse comes alone
    /// ("3 John 4").
    pub(crate) one_chapter_books: &'static [&'static str],
    /// The books in numbered parts and how many there are ("Samuel", 2; "Jean", 3; "Mose", 5):
    /// "Am 2 Mo. 10:30" is a date, as "Mar." in "2 Mar. 10:30" names no such book.
    pub(crate) numbered_books: &'static [(&'static str, u64)],
    /// Abbreviations of numbered books that are also words, names or weekdays ("Roi", "Tim",
    /// "Sam"), and the names read for them: books only right after their number ("II Roi 2:11",
    /// not "Le Roi 10:30").
    pub(crate) numbered_book_abbreviations: &'static [(&'static str, &'static str)],
    /// Words after which a Roman numeral is a plain number ("chapitre III"), lowercase.
    pub(crate) counting_nouns: &'static [&'static str],
    /// The word before which a Roman numeral is an ordinal ("XIX secolo"), lowercase.
    pub(crate) century: &'static str,
    /// Words that are also Roman numerals, alone or with an ordinal suffix ("vi" in Italian, "vie"
    /// in French), lowercase: in capitals, they stay words unless a ruler's name comes before.
    pub(crate) roman_words: &'static [&'static str],

    pub(crate) abbreviations: &'static [Abbreviation],

    /// Words always written with a capital ("I"), lowercase.
    pub(crate) capitalized: &'static [&'static str],
    /// Words written in capitals after a number ("10 AM"), lowercase.
    pub(crate) capitals_after_number: &'static [&'static str],
    /// Words cut before an apostrophe that stay lowercase before a capitalized word
    /// ("l'Éternel", "dell'Uomo"), lowercase.
    pub(crate) elisions: &'static [&'static str],
    /// The common words of the language of two to four letters, as written inside a sentence
    /// ("God", "Gott", "não"), most frequent first. Selected by hand from the words of up to four
    /// letters among the 10,000 most frequent in the sentences of the language on Tatoeba
    /// (tatoeba.org, CC BY 2.0 FR), with the case they mostly have when they do not start a
    /// sentence, and the words of the shapes a short acronym has (two letters, three starting with
    /// a vowel, or four vowels) among the next 20,000; without the acronyms ("uk", "ok", "usa"),
    /// abbreviations, names and foreign words; then the frequent contractions of parts of up to
    /// four letters ("don't", "c'è"), with a straight apostrophe that matches a curly one. One or
    /// two of them alone in capitals in a normal sentence get this form ("ONE GOD" is "one God").
    /// In a clause in capitals for emphasis, a word of an acronym's shape that is not one stays as
    /// written: it may be an acronym ("US", "UE", "ESC").
    pub(crate) short_words: &'static [&'static str],
    /// Words of `short_words` that are mostly an acronym, read letter by letter, when one stands
    /// alone in capitals in a normal sentence ("the US economy", "the IT department"), lowercase.
    pub(crate) acronyms: &'static [&'static str],

    /// Singular, plural, minor unit singular and plural, for euro, dollar, pound and CFA franc.
    pub(crate) currencies: [[&'static str; 4]; 4],
    /// The same for the Brazilian real ("R$"), or empty.
    pub(crate) real: [&'static str; 4],
    /// Words after an amount that multiply it: "$1.5 million".
    pub(crate) scales: &'static [&'static str],
    /// The symbols of scales written after the number of an amount ("$1.2M", "1,2 M€", "R$ 3
    /// bi"), and the singular and plural of their words. Read only with a currency; a symbol of
    /// one letter only right after the number.
    pub(crate) scale_symbols: &'static [(&'static str, [&'static str; 2])],
    pub(crate) degrees: [&'static str; 2],
    /// "25°" alone is degrees (elsewhere "1°" may be an ordinal).
    pub(crate) bare_degrees: bool,
    /// The units read after a number: the symbol as written, and its singular and plural. The
    /// hour, minute and second are "h", "min" and "s", which durations need ("1h 20min"). A symbol
    /// that is also a common word of the language (the English "in") is a unit only after another
    /// unit ("6 ft 2 in", but "3 in the box").
    pub(crate) units: &'static [(&'static str, [&'static str; 2])],
    /// The symbols of `units` written as abbreviations, with a period that does not end a sentence
    /// before a lowercase word ("5 min. then", "3 ft. long"); other symbols take none ("km").
    pub(crate) abbreviated_units: &'static [&'static str],
    /// 1/2, 1/3, 2/3, 1/4 and 3/4.
    pub(crate) fractions: [&'static str; 5],
    /// The same after a whole number and `and`: "2 1/2" is "two and a half".
    pub(crate) mixed_fractions: [&'static str; 5],
    /// Tokens of digits read as a fixed expression ("24/7", "50/50").
    pub(crate) expressions: &'static [(&'static str, &'static str)],

    /// The parts of a duration are joined by `and` before the last ("duas horas e trinta minutos").
    pub(crate) duration_and: bool,
    /// The words for "&", "+" and "=" between numbers, "#1", "~50", and "§ 53" / "§ 53-55".
    pub(crate) and: &'static str,
    pub(crate) plus: &'static str,
    pub(crate) equals: &'static str,
    pub(crate) number_word: &'static str,
    pub(crate) about: &'static str,
    pub(crate) section: [&'static str; 2],
    /// The words for "×", "x" and "*" between numbers and "×2" before one; the singular and
    /// plural after one ("5x"); and "x" between sizes before a unit ("2 x 3 m"), or empty for the
    /// first.
    pub(crate) times: &'static str,
    pub(crate) times_after: [&'static str; 2],
    pub(crate) by: &'static str,
    /// The words for "<", ">", "≤", "≥" and "≠" between numbers, and "±" before one.
    pub(crate) comparisons: [&'static str; 5],
    pub(crate) plus_minus: &'static str,
    /// Words before or after a score that make "3-1" one ("won 3-1", "a 3-1 win"), lowercase, and
    /// the word between its numbers.
    pub(crate) score_words: &'static [&'static str],
    /// The verbs of winning after which a score with a colon is one even when it reads as a time,
    /// when its numbers have two digits ("gewann 21:19", not "won 1:30"), lowercase.
    pub(crate) score_verbs: &'static [&'static str],
    pub(crate) score_to: &'static str,
    /// Words before or after a ratio that make "16:9" one ("aspect ratio 16:9", "2:1 odds"), also
    /// before `of` ("a ratio of 3:1"), lowercase, and the word between its numbers.
    pub(crate) ratio_words: &'static [&'static str],
    pub(crate) ratio_to: &'static str,
    pub(crate) of: &'static str,
    /// Phone numbers read by pairs ("zéro six, douze") rather than digit by digit.
    pub(crate) phone_pairs: bool,

    /// The words after an hour that say the half of the day ("am", "p.m."), lowercase, longest
    /// first: read glued to the time ("10:30pm") and in a range ("9 a.m.-5 p.m.").
    pub(crate) day_halves: &'static [&'static str],
    /// Words that name a time of day ("noon"), lowercase: read in a range ("noon-2 p.m.").
    pub(crate) time_names: &'static [&'static str],
    /// The letters written before the number of a quarter and a year ("Q3 2024", "T3 2024").
    pub(crate) quarters: &'static [&'static str],
    /// The noun of a quarter and the word between it and its year ("quarter", "of"), or empty.
    pub(crate) quarter: [&'static str; 2],
    /// The endings of a decade after its number ("1960s", "60er"), longest first.
    pub(crate) decade_suffixes: &'static [&'static str],
    /// The words before a decade of two digits ("the 90s", "in her 30s"), lowercase; those of
    /// them joined to it by a hyphen are read before it ("mid-60s").
    pub(crate) decade_words: &'static [&'static str],
    /// Words before a time with seconds that make it a duration ("ran it in 1:30:45"), lowercase.
    pub(crate) duration_words: &'static [&'static str],
    /// Words after a time with seconds that make it a duration ("1:02:33 long"), lowercase.
    pub(crate) durations_after: &'static [&'static str],
    /// The indefinite articles, lowercase: a quarter after one is a name ("un T3 2024").
    pub(crate) indefinite_articles: &'static [&'static str],
    /// The shapes of the postal codes, "#" for a digit and "A" for a capital ("#####", "#### AA"),
    /// longest first: read after a word of `postcode_words`, after a region of `regions`, or, in
    /// a language without regions, before a city at the start of a line or after a comma ("75001
    /// Paris", "1012 AB Amsterdam").
    pub(crate) postcodes: &'static [&'static str],
    /// Words before a postal code ("zip code", "code postal"), lowercase.
    pub(crate) postcode_words: &'static [&'static str],
    /// The abbreviations of the regions written after a comma and before a postal code
    /// ("Jeffersonville, IN 47130"), in capitals.
    pub(crate) regions: &'static [&'static str],
    /// Words before an identifier read digit by digit ("ID 12345", "ref. 2024-00123"), lowercase;
    /// one that is also a verb before a count is written with its capital and is one only with it
    /// ("Order 12345 shipped", not "order 12345 units"; "Compte 12345678", not "La commune compte
    /// 12345 habitants").
    pub(crate) id_words: &'static [&'static str],
    /// The words for "number" ("No.", "n°", "Nr."), lowercase: after one, a number of five digits
    /// or more is an identifier when it has six digits or more, a leading zero or a hyphen, or
    /// when a word of `id_words` in any case comes before the word ("commande n° 12345"); else a
    /// cardinal ("au numéro 13104", "cantique numéro 125").
    pub(crate) number_words: &'static [&'static str],
    /// Words before a code of capitals and digits ("flight UA123", "Gate B12", "Room 4B"),
    /// lowercase.
    pub(crate) code_words: &'static [&'static str],
    /// Words other than `and` and `to` that join the numbers of a list ("No. 12A or 12B",
    /// "No. 12A through 12C"), lowercase.
    pub(crate) list_words: &'static [&'static str],
    /// Words before a phone number of any shape ("phone", "tél"), lowercase.
    pub(crate) phone_words: &'static [&'static str],
    /// The abbreviations of the extension after a phone number ("ext.", "x"), longest first, and
    /// its word.
    pub(crate) extensions: &'static [&'static str],
    pub(crate) extension: &'static str,

    /// The words of "@", ".", "/", "_" and "-" in an email address, a link, a handle or a file name
    /// ("user at mail dot com"), or empty to leave those as written.
    pub(crate) link_words: [&'static str; 5],
    /// The word before a hashtag ("#Paris" is "hashtag Paris").
    pub(crate) hashtag: &'static str,
    /// The word of a version ("v2.3.1", and the word before "version 2.3.1") and the word between
    /// its numbers ("version two point three point one").
    pub(crate) version: [&'static str; 2],
    /// Street types written after the name, without their period, and their words ("Main St." is
    /// "Main Street", "5th Ave." is "fifth Avenue").
    pub(crate) streets_after: &'static [(&'static str, &'static str)],
    /// Street types written at the end of the name before a period, lowercase, and their words
    /// ("Hauptstr. 5" is "Hauptstraße fünf").
    pub(crate) street_suffixes: &'static [(&'static str, &'static str)],
    /// Street types written before the name, as written, and their words ("12 av. Foch", "C/
    /// Mayor", "P.zza della Repubblica").
    pub(crate) streets_before: &'static [(&'static str, &'static str)],
    /// The lowercase words that may start a street name after its type ("av. de la Gare").
    pub(crate) street_links: &'static [&'static str],
    /// The words after which a street type before the name is another abbreviation ("63 av.
    /// Jésus-Christ", "av. Pâques"), as written.
    pub(crate) street_stops: &'static [&'static str],
    /// Numbers are written both the English and the French way: a comma before three digits
    /// separates thousands ("1,000") and before other counts is the decimal point ("2,5"); a point
    /// separates thousands only where it cannot be one, before more groups ("1.000.000"), a decimal
    /// comma ("10.000,50") or a group that ends in "00" ("1.000", "2.500"), and is the decimal
    /// point otherwise ("2.375", "42.195 km"). The groups of a number take one separator.
    pub(crate) decimal_comma: bool,
    /// The currencies of the language: their symbols and codes, read before the number ("₦500",
    /// "NGN 500") or after it ("5000 FC"), and their four words, as in `currencies`.
    pub(crate) local_currencies: &'static [(&'static [&'static str], [&'static str; 4])],
    /// The word that joins two chapters and verses after a book ("Yohana 3:16 na 4:12"), or empty.
    pub(crate) verse_and: &'static str,
}

/// A language that only reads numbers: start from this and fill what is known.
pub(crate) const BASIC: Data = Data {
    n2words: "",
    max: 999_999_999_999,
    basic: true,
    decimal: '.',
    groups: &[','],
    point: "",
    fraction_by_digit: true,
    minus: "",
    to: "",
    percent: "",
    months: [""; 12],
    months_case_sensitive: false,
    short_months: &[],
    short_weekdays: &[],
    short_month_words: &[],
    day_first: true,
    day_ordinal: false,
    day_of: "",
    first_of_month: "",
    time_words: &[],
    hours_word: false,
    hour_word_after: "",
    ordinal_suffixes: &[],
    ordinal_period_nouns: &[],
    roman_suffixes: &[],
    roman_period: false,
    books: &[],
    book_abbreviations: &[],
    book_first_names: &[],
    first_names_before_times: false,
    citing_words: &[],
    articles: &[],
    comma_verses: false,
    one_chapter_books: &[],
    numbered_books: &[],
    numbered_book_abbreviations: &[],
    time_markers: &[],
    counting_nouns: &[],
    century: "",
    roman_words: &[],
    abbreviations: &[],
    capitalized: &[],
    capitals_after_number: &[],
    elisions: &[],
    short_words: &[],
    acronyms: &[],
    currencies: [[""; 4]; 4],
    real: [""; 4],
    scales: &[],
    scale_symbols: &[],
    degrees: ["", ""],
    bare_degrees: false,
    units: &[],
    abbreviated_units: &[],
    fractions: [""; 5],
    mixed_fractions: [""; 5],
    expressions: &[],
    duration_and: false,
    and: "",
    plus: "",
    equals: "",
    number_word: "",
    about: "",
    section: ["", ""],
    times: "",
    times_after: ["", ""],
    by: "",
    comparisons: [""; 5],
    plus_minus: "",
    score_words: &[],
    score_verbs: &[],
    score_to: "",
    ratio_words: &[],
    ratio_to: "",
    of: "",
    phone_pairs: false,
    day_halves: &[],
    time_names: &[],
    quarters: &[],
    quarter: ["", ""],
    decade_suffixes: &[],
    decade_words: &[],
    duration_words: &[],
    durations_after: &[],
    indefinite_articles: &[],
    postcodes: &[],
    postcode_words: &[],
    regions: &[],
    id_words: &[],
    number_words: &[],
    code_words: &[],
    list_words: &[],
    phone_words: &[],
    extensions: &[],
    extension: "",
    link_words: [""; 5],
    hashtag: "",
    version: ["", ""],
    streets_after: &[],
    street_suffixes: &[],
    streets_before: &[],
    street_links: &[],
    street_stops: &[],
    decimal_comma: false,
    local_currencies: &[],
    verse_and: "",
};

impl Data {
    /// Singular, plural, minor unit singular and plural of a currency.
    pub(crate) fn currency(&self, currency: Currency) -> [&'static str; 4] {
        match currency {
            Currency::Real => self.real,
            Currency::Local(index) => self.local_currencies[index].1,
            Currency::Euro => self.currencies[0],
            Currency::Dollar => self.currencies[1],
            Currency::Pound => self.currencies[2],
            Currency::Cfa => self.currencies[3],
        }
    }

    /// The singular and plural of the unit written `symbol`.
    pub(crate) fn unit(&self, symbol: &str) -> Option<[&'static str; 2]> {
        self.units
            .iter()
            .find(|(written, _)| *written == symbol)
            .map(|(_, words)| *words)
    }
}

/// The place of 1/2, 1/3, 2/3, 1/4 and 3/4 in `Data::fractions`.
pub(crate) fn fraction_index(numerator: u32, denominator: u32) -> Option<usize> {
    match (numerator, denominator) {
        (1, 2) => Some(0),
        (1, 3) => Some(1),
        (2, 3) => Some(2),
        (1, 4) => Some(3),
        (3, 4) => Some(4),
        _ => None,
    }
}

pub(crate) fn strip_zeros(digits: &str) -> &str {
    let trimmed = digits.trim_start_matches('0');
    if trimmed.is_empty() { "0" } else { trimmed }
}

/// Whether `word`, of two letters or more, starts one of `names`, without accents ("Rom" and
/// "Röm" for "Römer").
pub(crate) fn starts_name(word: &str, names: &[&str]) -> bool {
    let start: Vec<char> = crate::case::unaccented(word).collect();
    start.len() >= 2
        && names.iter().any(|name| {
            let mut name = crate::case::unaccented(name);
            start.iter().all(|c| name.next() == Some(*c))
        })
}

/// `text` with its last word `from` replaced by `to` ("vingt et un" → "vingt et une").
pub(crate) fn replace_last_word(text: &str, from: &str, to: &str) -> String {
    match text.strip_suffix(from) {
        Some(head) if head.is_empty() || head.ends_with([' ', '-']) => format!("{head}{to}"),
        _ => text.to_string(),
    }
}

/// `word` with its first letter in capitals ("éternel" → "Éternel"), in titlecase for the letters
/// that have one ("ǆemal" → "ǅemal").
pub(crate) fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let title = match first {
        'Ǆ' | 'ǅ' | 'ǆ' => Some('ǅ'),
        'Ǉ' | 'ǈ' | 'ǉ' => Some('ǈ'),
        'Ǌ' | 'ǋ' | 'ǌ' => Some('ǋ'),
        'Ǳ' | 'ǲ' | 'ǳ' => Some('ǲ'),
        _ => None,
    };
    match title {
        Some(title) => std::iter::once(title).chain(chars).collect(),
        None => first.to_uppercase().chain(chars).collect(),
    }
}

/// Spells `digits` with the `n2words` language `code`.
pub(crate) fn n2words(
    code: &str,
    kind: FormKind,
    digits: &str,
    options: &[(&str, &str)],
) -> Option<String> {
    static LANGUAGES: OnceLock<HashMap<String, &'static n2words::Language>> = OnceLock::new();
    let languages = LANGUAGES.get_or_init(|| {
        n2words::languages()
            .iter()
            .map(|l| (l.code.to_ascii_lowercase(), *l))
            .collect()
    });
    let language = languages.get(&code.to_ascii_lowercase())?;
    language.convert(kind, strip_zeros(digits), options).ok()
}

pub(crate) trait Language: Sync {
    fn data(&self) -> &'static Data;

    /// Spells a number; `digits` has no separators. The default uses `n2words`.
    fn spell(&self, kind: FormKind, digits: &str) -> Option<String> {
        let data = self.data();
        if data.n2words.is_empty()
            || strip_zeros(digits)
                .parse::<u64>()
                .map_or(true, |n| n > data.max)
        {
            return None;
        }
        n2words(data.n2words, kind, digits, &[])
    }

    fn cardinal(&self, digits: &str) -> Option<String> {
        self.spell(FormKind::Cardinal, digits)
    }

    /// The feminine form, for hours and feminine nouns ("vingt et une heures").
    fn cardinal_feminine(&self, digits: &str) -> Option<String> {
        self.cardinal(digits)
    }

    /// The form before a noun: "un euro", "veintiún dólares", "ein Euro".
    fn cardinal_before_noun(&self, digits: &str, feminine: bool) -> Option<String> {
        if feminine {
            self.cardinal_feminine(digits)
        } else {
            self.cardinal(digits)
        }
    }

    fn ordinal(&self, digits: &str, feminine: bool) -> Option<String> {
        let _ = feminine;
        if strip_zeros(digits) == "0" {
            return None;
        }
        self.spell(FormKind::Ordinal, digits)
    }

    /// The ordinal written with one of `Data::ordinal_suffixes` ("1st", "2e"), or `None` when the
    /// suffix does not fit the number ("1th").
    fn ordinal_with_suffix(&self, digits: &str, suffix: &str) -> Option<String> {
        let _ = (digits, suffix);
        None
    }

    /// An ordinal before the noun `noun`, declined after the word before it and the noun's gender
    /// (German "am fünfzehnten", "fünfte Klasse").
    fn ordinal_before_noun(&self, digits: &str, previous: &str, noun: &str) -> Option<String> {
        let _ = (previous, noun);
        self.ordinal(digits, false)
    }

    fn digits(&self, digits: &str) -> Option<String> {
        digits
            .chars()
            .map(|c| self.cardinal(&c.to_string()))
            .collect::<Option<Vec<_>>>()
            .map(|w| w.join(" "))
    }

    /// A postal code of `Data::postcodes`, its digits one by one and its letters as written.
    fn postcode(&self, code: &str) -> Option<String> {
        self.spell_code(code)
    }

    /// A code of digits and capitals ("FR76", "47130-1234"): its digits one by one and its
    /// letters as written, a pause between the groups apart by hyphens.
    fn spell_code(&self, code: &str) -> Option<String> {
        let group = |group: &str| {
            let mut words = Vec::new();
            let mut rest = group.trim();
            while let Some(c) = rest.chars().next() {
                let run = rest
                    .find(|n: char| n.is_ascii_digit() != c.is_ascii_digit() || n == ' ')
                    .unwrap_or(rest.len());
                let (part, after) = rest.split_at(run);
                if c.is_ascii_digit() {
                    words.push(self.digits(part)?);
                } else {
                    words.push(part.to_string());
                }
                rest = after.trim_start();
            }
            Some(words.join(" "))
        };
        code.split('-')
            .map(group)
            .collect::<Option<Vec<_>>>()
            .map(|groups| groups.join(", "))
    }

    /// An integer as written: digit by digit after a leading zero or in long ids.
    fn integer(&self, digits: &str) -> Option<String> {
        if (digits.len() > 1 && digits.starts_with('0')) || digits.len() > 9 {
            self.digits(digits)
        } else {
            self.cardinal(digits)
        }
    }

    /// An integer before the word `next` and the word `after` it, agreeing with them ("vingt et
    /// une personnes", "una casa", "eine Person", "primeiro de janeiro"); `None` reads it as usual.
    fn integer_before_word(&self, digits: &str, next: &str, after: &str) -> Option<String> {
        let _ = (digits, next, after);
        None
    }

    /// A range of two spoken numbers after the word `previous`: "one to twenty".
    fn range_words(&self, start: &str, end: &str, previous: &str) -> String {
        let _ = previous;
        format!("{start} {} {end}", self.data().to)
    }

    fn year(&self, digits: &str) -> Option<String> {
        self.cardinal(digits)
    }

    /// Whether a bare 4-digit number is read as a year (when years differ from numbers).
    fn reads_as_year(&self, digits: &str) -> bool {
        let _ = digits;
        false
    }

    fn decimal(&self, int: &str, fraction: &str) -> Option<String> {
        let data = self.data();
        if data.point.is_empty() {
            return None;
        }
        let int = self.cardinal(int)?;
        let rest = fraction.trim_start_matches('0');
        let zeros = fraction.len() - rest.len();
        let fraction = if data.fraction_by_digit || rest.len() > 3 {
            self.digits(fraction)?
        } else {
            let mut words = vec![self.cardinal("0")?; zeros];
            if !rest.is_empty() {
                words.push(self.cardinal(rest)?);
            }
            words.join(" ")
        };
        Some(format!("{int} {} {fraction}", data.point))
    }

    fn percent(&self, spoken: &str) -> Option<String> {
        let word = self.data().percent;
        (!word.is_empty()).then(|| format!("{spoken} {word}"))
    }

    fn degrees(&self, spoken: &str, one: bool, unit: Option<&str>) -> Option<String> {
        let word = self.data().degrees[usize::from(!one)];
        if word.is_empty() {
            return None;
        }
        let unit = match unit {
            Some("C") => " Celsius",
            Some("F") => " Fahrenheit",
            _ => "",
        };
        Some(format!("{spoken} {word}{unit}"))
    }

    /// Whether a currency is a feminine noun ("une livre").
    fn feminine_currency(&self, currency: Currency) -> bool {
        let _ = currency;
        false
    }

    /// The number and the currency: "forty-five dollars", "un million d'euros".
    fn amount_main(&self, number: &str, unit: &str) -> String {
        format!("{number} {unit}")
    }

    /// An amount with a scale word: "two point five million dollars", "dola milioni moja".
    fn amount_scale(&self, number: &str, scale: &str, plural: &str) -> String {
        self.amount_main(&format!("{number} {scale}"), plural)
    }

    /// The amount with its cents: "… and ninety-nine cents", "… cinquante".
    fn amount_cents(&self, main: &str, cents: &str, minor: &str) -> String {
        let _ = minor;
        format!("{main} {cents}")
    }

    fn amount(&self, currency: Currency, int: &str, cents: Option<&str>) -> Option<String> {
        let [one, many, minor_one, minor_many] = self.data().currency(currency);
        if one.is_empty() {
            return None;
        }
        if let Some(fraction) = cents.filter(|c| c.len() != 2) {
            return Some(self.amount_main(&self.decimal(int, fraction)?, many));
        }
        let unit = if strip_zeros(int) == "1" { one } else { many };
        let number = self.cardinal_before_noun(int, self.feminine_currency(currency))?;
        let main = self.amount_main(&number, unit);
        let Some(cents) = cents.filter(|c| strip_zeros(c) != "0") else {
            return Some(main);
        };
        let minor = if strip_zeros(cents) == "1" {
            minor_one
        } else {
            minor_many
        };
        Some(self.amount_cents(&main, &self.cardinal_before_noun(cents, false)?, minor))
    }

    /// A number followed by a unit of `Data::units` whose singular and plural are `words`, the
    /// number agreeing with it ("une heure", "eine Stunde"); plural after a decimal ("1.5 hours").
    fn unit(&self, words: [&'static str; 2], int: &str, fraction: Option<&str>) -> Option<String> {
        let [one, many] = words;
        if let Some(fraction) = fraction {
            return Some(format!("{} {many}", self.decimal(int, fraction)?));
        }
        let word = if strip_zeros(int) == "1" { one } else { many };
        Some(format!("{} {word}", self.integer_before_unit(int, word)?))
    }

    /// An integer before the unit word `word`, agreeing with its first word.
    fn integer_before_unit(&self, int: &str, word: &str) -> Option<String> {
        let noun = word.split(' ').next().unwrap_or(word);
        self.integer_before_word(int, noun, "")
            .or_else(|| self.cardinal_before_noun(int, false))
    }

    /// "1/2", "3/4": halves, thirds and quarters.
    fn fraction(&self, numerator: u32, denominator: u32) -> Option<&'static str> {
        Some(self.data().fractions[fraction_index(numerator, denominator)?])
            .filter(|f| !f.is_empty())
    }

    /// A whole number and the fraction of `Data::mixed_fractions` at `index`, with the noun
    /// `noun` between them in French ("3 ans 1/2"), before the word `next`: "two and a half".
    fn mixed_number(
        &self,
        whole: &str,
        index: usize,
        noun: Option<&str>,
        next: &str,
    ) -> Option<String> {
        let _ = next;
        let data = self.data();
        let fraction = data.mixed_fractions[index];
        if noun.is_some() || fraction.is_empty() {
            return None;
        }
        Some(format!("{} {} {fraction}", self.cardinal(whole)?, data.and))
    }

    /// A time; `hours_word` is the "12h30" notation. `None`: times stay as written.
    fn time(&self, hours: u64, minutes: u64, hours_word: bool) -> Option<String> {
        let _ = (hours, minutes, hours_word);
        None
    }

    /// A date written with digits; `previous` is the word before it.
    fn date(&self, day: u64, month: u64, year: &str, previous: &str) -> Option<String> {
        let _ = (day, month, year, previous);
        None
    }

    /// Whether `word`, in any case, is the name of a ruler whose number follows it ("FELIPE VI").
    fn is_regnal_name(&self, word: &str) -> bool {
        let _ = word;
        false
    }

    /// A Roman numeral after a name ("Louis XIV", "Henry VIII"), 2 to 39. `None` leaves it.
    fn regnal(&self, value: u64) -> Option<String> {
        let _ = value;
        None
    }

    /// A Roman numeral after `previous`: a number after a counting noun ("chapitre III"), a regnal
    /// number after a name of two or more letters, `None` otherwise.
    fn roman(&self, value: u64, previous: &str, letters: usize) -> Option<String> {
        let lower = previous.to_lowercase();
        if self.data().counting_nouns.contains(&lower.as_str()) {
            return self.cardinal(&value.to_string());
        }
        let is_name = previous.chars().next().is_some_and(char::is_uppercase);
        if !is_name || letters < 2 || value > 39 {
            return None;
        }
        self.regnal(value)
    }

    /// A book numbered before its name ("1 Jean", "I Jean", "1. Kor"), 1 to 3: "premier Jean".
    fn numbered_book(&self, number: u64, book: &str) -> Option<String> {
        Some(format!(
            "{} {book}",
            self.ordinal(&number.to_string(), false)?
        ))
    }

    /// `word` with its first letter in capitals.
    fn capitalize(&self, word: &str) -> String {
        capitalize(word)
    }

    fn is_time_word(&self, word: &str) -> bool {
        self.data()
            .time_words
            .contains(&word.to_lowercase().as_str())
    }

    /// The month a word names, 1 to 12.
    fn month(&self, word: &str) -> Option<usize> {
        let data = self.data();
        if word.is_empty() {
            return None;
        }
        let found = data.months.iter().position(|m| {
            if data.months_case_sensitive {
                *m == word
            } else {
                m.to_lowercase() == word.to_lowercase()
            }
        })?;
        Some(found + 1)
    }

    fn month_name(&self, month: u64) -> Option<&'static str> {
        let name = *self
            .data()
            .months
            .get(usize::try_from(month).ok()?.checked_sub(1)?)?;
        (!name.is_empty()).then_some(name)
    }

    /// A month and a year written with digits ("12/2024"): "December twenty twenty-four".
    fn month_year(&self, month: u64, year: &str) -> Option<String> {
        Some(format!("{} {}", self.month_name(month)?, self.year(year)?))
    }

    /// A time with seconds after a word of time ("at 13:30:45"): the time, then its seconds
    /// after `Data::and` ("one thirty and forty-five seconds"), or, where `Data::duration_and`
    /// joins the parts of a duration, the hour, then its minutes and seconds as a duration ("las
    /// trece, treinta minutos y cuarenta y cinco segundos").
    fn time_seconds(&self, hours: u64, minutes: u64, seconds: u64) -> Option<String> {
        let data = self.data();
        let read = |symbol: &str, n: u64| self.unit(data.unit(symbol)?, &n.to_string(), None);
        let seconds = read("s", seconds)?;
        if !data.duration_and {
            let time = self.time(hours, minutes, false)?;
            return Some(format!("{time} {} {seconds}", data.and));
        }
        let hour = self.time(hours, 0, false)?;
        Some(match minutes {
            0 => format!("{hour}, {seconds}"),
            m => format!("{hour}, {} {} {seconds}", read("min", m)?, data.and),
        })
    }

    /// The last year of a range written with its last two digits ("1965-66"), from the whole
    /// year `year` and those two digits.
    fn short_year(&self, year: &str, digits: &str) -> Option<String> {
        let _ = digits;
        self.year(year)
    }

    /// A quarter of a year ("Q3 2024"), 1 to 4, after the word `previous`: "third quarter of
    /// twenty twenty-four", "drittes Quartal".
    fn quarter(&self, number: u64, year: &str, previous: &str) -> Option<String> {
        let [noun, of] = self.data().quarter;
        if noun.is_empty() {
            return None;
        }
        let ordinal = self.ordinal_before_noun(&number.to_string(), previous, noun)?;
        let year = self.year(year)?;
        Some(match of {
            "" => format!("{ordinal} {noun} {year}"),
            of => format!("{ordinal} {noun} {of} {year}"),
        })
    }

    /// A decade or a number with one of `Data::decade_suffixes` ("1960s", "60er"), after the word
    /// `previous`; `sure` when an apostrophe ("'60s") or another decade ("the 50s and 60s") makes
    /// it one. `None` leaves it.
    fn decade(&self, digits: &str, suffix: &str, previous: &str, sure: bool) -> Option<String> {
        let _ = (digits, suffix, previous, sure);
        None
    }

    /// A clock time with the text around it: the reading, and how many characters of
    /// `Clock::after` it takes along ("10:30 pm"). The default reads `time`.
    fn clock_time(&self, clock: &Clock) -> Option<(String, usize)> {
        let hours = clock.time().hours;
        Some((self.time(hours, clock.minutes, clock.hours_word)?, 0))
    }

    /// The ordinal written with one of `Data::ordinal_suffixes` after the word `previous`.
    fn ordinal_after(&self, digits: &str, suffix: &str, previous: &str) -> Option<String> {
        let _ = previous;
        self.ordinal_with_suffix(digits, suffix)
    }

    /// "1/2" after the word `previous`; `None` leaves it as written.
    fn fraction_after(&self, numerator: u32, denominator: u32, previous: &str) -> Option<String> {
        let _ = previous;
        self.fraction(numerator, denominator).map(str::to_string)
    }
}

/// One time of a range or a list of clock times as written: its hours, whether they have a
/// leading zero ("08:00"), and the text after it, up to two words.
pub(crate) struct ClockTime {
    pub(crate) hours: u64,
    pub(crate) padded: bool,
    pub(crate) after: String,
}

impl ClockTime {
    /// The word after it, after a space, lowercase and without a period at its end.
    pub(crate) fn next_word(&self) -> String {
        self.after
            .strip_prefix(' ')
            .map(|rest| {
                rest.chars()
                    .take_while(|c| c.is_alphabetic() || *c == '.' || *c == '\'')
                    .collect::<String>()
                    .trim_end_matches('.')
                    .to_lowercase()
            })
            .unwrap_or_default()
    }

    /// "am", "a.m.", "pm" or "p.m." glued to it or after a space: whether it is "pm", and how
    /// many characters of `after` it takes. The period at the end of "p.m." stays where it may
    /// end a sentence, at the end or before a capital, as that of "etc." does.
    pub(crate) fn half(&self) -> Option<(bool, usize)> {
        let space = usize::from(self.after.starts_with(' '));
        let rest = &self.after[space..];
        ["a.m.", "p.m.", "am", "pm"].into_iter().find_map(|half| {
            let written = rest.get(..half.len())?;
            let end = &rest[half.len()..];
            if !written.eq_ignore_ascii_case(half) || end.starts_with(char::is_alphanumeric) {
                return None;
            }
            let keeps_period = half.ends_with('.')
                && (end.is_empty()
                    || (end.starts_with(char::is_whitespace)
                        && end.trim_start().starts_with(char::is_uppercase)));
            let taken = space + half.len() - usize::from(keeps_period);
            Some((half.starts_with('p'), taken))
        })
    }

    /// Its hour on the 24-hour clock, after "am" or "pm", and whether that clock is sure: a
    /// leading zero, an hour of 0 or 13 to 24, "am" or "pm". `None` for "14:00 pm".
    pub(crate) fn hours24(&self) -> Option<(u64, bool)> {
        match self.half() {
            Some(_) if !(1..=12).contains(&self.hours) => None,
            Some((pm, _)) => Some((self.hours % 12 + if pm { 12 } else { 0 }, true)),
            None => Some((
                self.hours,
                self.padded || self.hours == 0 || self.hours > 12,
            )),
        }
    }
}

/// A clock time and the text around it.
pub(crate) struct Clock<'a> {
    pub(crate) minutes: u64,
    /// The "12h30" notation.
    pub(crate) hours_word: bool,
    /// The word before it, and the word before the first time of its range or list.
    pub(crate) previous: &'a str,
    pub(crate) first_previous: &'a str,
    /// The times of its range or list ("9:00-17:00", "8:00, 10:00 na 14:00", "3:00 usiku hadi
    /// 5:00"), or itself alone, and its place among them.
    pub(crate) times: &'a [ClockTime],
    pub(crate) index: usize,
}

impl Clock<'_> {
    pub(crate) fn time(&self) -> &ClockTime {
        &self.times[self.index]
    }

    /// What `find` reads after each time ("asubuhi"), or else after the nearest time after it,
    /// or before it: a part of the day written once for a range ("2:00-4:00 asubuhi") or after
    /// its first time ("3:00 usiku hadi 5:00").
    pub(crate) fn written<T: Copy>(
        &self,
        find: impl Fn(&ClockTime) -> Option<T>,
    ) -> Vec<Option<T>> {
        let found: Vec<Option<T>> = self.times.iter().map(&find).collect();
        (0..found.len())
            .map(|k| {
                found[k..]
                    .iter()
                    .chain(found[..k].iter().rev())
                    .find_map(|f| *f)
            })
            .collect()
    }
}
