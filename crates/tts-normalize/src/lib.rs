//! Text normalization for text-to-speech: numbers, dates, times, amounts and abbreviations
//! written out as words in the text's language, and words in capitals written as normal text,
//! since a TTS model reads text as written ("1965", "12h30", "2,5 %", "JÉSUS EST LE SEIGNEUR").
//!
//! It only rewrites what it recognizes, and leaves any token it is unsure of exactly as written:
//! a pattern that does not end on a word boundary ("v1.2.3-beta", "COVID-19", "x86_64") or that
//! is ambiguous (an English date such as 03/04/2024) is copied unchanged. It never adds or removes
//! a sentence end: words replace digits, and the period of an abbreviation that ends a sentence
//! ("etc.") stays.
//!
//! ```
//! assert_eq!(
//!     tts_normalize::normalize("Le 25 juillet 1965, à 12h30.", "fr"),
//!     "Le vingt-cinq juillet mille neuf cent soixante-cinq, à douze heures trente."
//! );
//! assert_eq!(tts_normalize::normalize("Hello world.", "en"), "Hello world.");
//! ```

#![warn(missing_docs, unreachable_pub)]

mod case;
mod lang;
mod language;
mod link;
mod street;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;

use language::{
    AbbreviationKind, Clock, ClockTime, Currency, Data, Language, fraction_index, starts_name,
    strip_zeros,
};
use std::borrow::Cow;
use std::cell::Cell;

/// The text with its words in capitals as normal text and its numbers, dates, times, amounts and
/// abbreviations as words in `language`, a code matched on its base (`"fr"`, `"fr-FR"`, `"FR"`,
/// `"swh"`). The text is borrowed back when nothing changes, which includes every language
/// without a normalizer.
pub fn normalize<'a>(text: &'a str, language: &str) -> Cow<'a, str> {
    let Some(lang) = lang::get(language).map(|entry| entry.language) else {
        return Cow::Borrowed(text);
    };
    let restored = case::restore(text, lang);
    let chars: Vec<char> = restored.chars().collect();
    let mut scanner = Scanner {
        lang,
        data: lang.data(),
        chars: &chars,
        out: String::with_capacity(text.len() + text.len() / 2),
        range_end: Cell::new(false),
        lettered_end: Cell::new(None),
    };
    scanner.run();
    if scanner.out == text {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(scanner.out)
    }
}

/// The ISO 639-1 codes of the languages with a normalizer, those with full support first:
/// `en`, `fr`, `de`, `es`, `it`, `pt`, `nl`, then `sw`, `am`, `ha`, `yo`, `ti`. [`normalize`]
/// also takes their ISO 639-3 codes (`swh`, `amh`, `hau`, `yor`, `tir`) and regional variants.
pub fn supported_languages() -> &'static [&'static str] {
    &lang::CODES
}

/// How much of a language the normalizer reads, or `None` when it leaves its text as written.
pub fn support_level(language: &str) -> Option<SupportLevel> {
    lang::get(language).map(|entry| entry.level)
}

/// How much of a language [`normalize`] reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SupportLevel {
    /// Numbers, decimals, percentages, ordinals, years, dates, times, amounts, units, durations,
    /// ranges, symbols, signs between numbers, scores and ratios, Roman numerals, Bible
    /// references, postal codes, identifiers, codes, phone numbers, abbreviations, email
    /// addresses, links, handles, hashtags, versions, file names and street types.
    Full,
    /// Some of those: numbers, decimals and percentages, and more for Swahili (amounts, units,
    /// fractions, ordinals, Roman numerals after a name, clock times the Swahili way, minutes and
    /// seconds, dates, ranges, abbreviations) and Hausa (naira amounts, halves and quarters,
    /// clock times, dates, ranges). The rest stays as written.
    Partial,
}

impl SupportLevel {
    /// `"full"` or `"partial"`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Partial => "partial",
        }
    }
}

const OPENERS: [char; 10] = ['(', '[', '"', '«', '“', '‘', '„', '‚', '¿', '¡'];
const HYPHENS: [char; 2] = ['-', '–'];
/// The most digits of an identifier, a payment card or a phone number in groups.
const LONGEST_GROUPS: usize = 34;
/// The characters after which a link starts even inside a word, and the apostrophe of a quote that
/// starts a word, not of an elision ("d'exemple.fr" stays).
const LINK_OPENERS: [char; 3] = ['(', '[', '<'];

struct Match {
    end: usize,
    spoken: String,
    /// The next position starts a token even though it follows no space ("n°12").
    forced: bool,
}

impl Match {
    fn new(end: usize, spoken: String) -> Option<Self> {
        Some(Self {
            end,
            spoken,
            forced: false,
        })
    }
}

/// A number as written: its digits without separators and its decimals.
struct Number {
    int: String,
    fraction: Option<String>,
    grouped: bool,
    end: usize,
}

/// How a word names a book of the Bible.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Book {
    /// Its name ("Jean", "Markus"), which may also be a first name.
    Name,
    /// One of its usual abbreviations ("Jn", "Röm", "Hi"); `distinct` when it is no common word
    /// of the language and has three letters or no vowel, so not a word ("Joh", "Jn", not "Hi").
    Abbreviation { distinct: bool },
    /// The start of its name before a period ("Rom.", "Klage.").
    Start,
    /// An abbreviation that is also a first name, without a period ("Tim", "Jos"): a book after a
    /// number or before a chapter and verse that is no time ("Phil 4:13", not "Phil 6:30 pm"),
    /// never before a decimal ("Tim 2,3").
    FirstName,
}

const SPACES: [char; 3] = [' ', '\u{a0}', '\u{202f}'];

fn is_space(c: char) -> bool {
    SPACES.contains(&c)
}

struct Scanner<'a> {
    lang: &'static dyn Language,
    data: &'static Data,
    chars: &'a [char],
    out: String,
    /// The end of a range of times is being read: it starts no other range ("9:00-17:00-…").
    range_end: Cell<bool>,
    /// Where the last number of `lettered_number` starts and its match ends: one more in a list
    /// after it is one too.
    lettered_end: Cell<Option<(usize, usize)>>,
}

impl Scanner<'_> {
    fn run(&mut self) {
        let mut i = 0;
        let mut forced = false;
        while i < self.chars.len() {
            let c = self.chars[i];
            if forced || self.word_start(i) {
                forced = false;
                if let Some(m) = self.token(i) {
                    self.out.push_str(&m.spoken);
                    i = m.end;
                    forced = m.forced;
                    continue;
                }
                if c.is_ascii_digit() {
                    // Not a pattern: keep the whole token so that no part of it is read alone.
                    while i < self.chars.len() && !self.chars[i].is_whitespace() {
                        self.out.push(self.chars[i]);
                        i += 1;
                    }
                    continue;
                }
            } else if i > 0
                && (LINK_OPENERS.contains(&self.chars[i - 1])
                    || (self.chars[i - 1] == '\'' && self.word_start(i - 1)))
                && let Some(m) = self.link(i)
            {
                // "[text](https://example.com)", "<user@mail.com>".
                self.out.push_str(&m.spoken);
                i = m.end;
                continue;
            }
            self.out.push(c);
            i += 1;
        }
    }

    fn char(&self, i: usize) -> Option<char> {
        self.chars.get(i).copied()
    }

    fn digit(&self, i: usize) -> bool {
        self.char(i).is_some_and(|c| c.is_ascii_digit())
    }

    /// Whether position `i` starts a word: after a space, or after an opening bracket or quote
    /// that itself starts a word ("(1965)", but not "f(42)").
    fn word_start(&self, i: usize) -> bool {
        let mut j = i;
        while j > 0 && OPENERS.contains(&self.chars[j - 1]) {
            j -= 1;
        }
        j == 0 || self.chars[j - 1].is_whitespace()
    }

    /// Whether a token may end before position `j`: at a space, the end, or punctuation that is
    /// not inside a word or number ("1965." but not "1.5" or "2.0.1").
    fn is_end(&self, j: usize) -> bool {
        let Some(c) = self.char(j) else {
            return true;
        };
        match c {
            c if c.is_whitespace() => true,
            '!' | '?' | ')' | ']' | '}' | '"' | '»' | '”' | '“' | '…' => true,
            '.' | ',' | ';' | ':' | '\'' | '’' | '‘' => {
                !self.char(j + 1).is_some_and(|n| n.is_alphanumeric())
            }
            _ => false,
        }
    }

    fn starts_with(&self, i: usize, text: &str) -> bool {
        (i..)
            .zip(text.chars())
            .all(|(j, c)| self.char(j) == Some(c))
    }

    fn digit_count(&self, i: usize) -> usize {
        self.chars[i.min(self.chars.len())..]
            .iter()
            .take_while(|c| c.is_ascii_digit())
            .count()
    }

    fn digits_at(&self, i: usize) -> String {
        self.chars[i.min(self.chars.len())..]
            .iter()
            .take_while(|c| c.is_ascii_digit())
            .collect()
    }

    /// The word before position `i`, past spaces and an abbreviation's period.
    fn previous_word(&self, i: usize) -> String {
        let mut j = i;
        while j > 0 && self.chars[j - 1].is_whitespace() {
            j -= 1;
        }
        if j > 0 && self.chars[j - 1] == '.' {
            j -= 1;
        }
        let end = j;
        while j > 0 && self.chars[j - 1].is_alphabetic() {
            j -= 1;
        }
        self.chars[j..end].iter().collect()
    }

    /// The word before the day at `i`, past a weekday and its comma ("am" in "am Mo., 6. Jan.").
    fn word_before_day(&self, i: usize) -> String {
        let mut j = i;
        while j > 0 && self.chars[j - 1].is_whitespace() {
            j -= 1;
        }
        j -= usize::from(j > 0 && self.chars[j - 1] == ',');
        let period = usize::from(j > 0 && self.chars[j - 1] == '.');
        let word = self.previous_word(j);
        let weekday = self
            .data
            .short_weekdays
            .iter()
            .any(|(short, name)| word == *short || word == *name);
        if word.is_empty() || !weekday {
            return self.previous_word(i);
        }
        self.previous_word(j - period - word.chars().count())
    }

    /// The word right after one space at `j`.
    fn next_word(&self, j: usize) -> String {
        if !self.char(j).is_some_and(is_space) {
            return String::new();
        }
        self.chars[j + 1..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .collect()
    }

    fn skip_space(&self, j: usize) -> usize {
        if self.char(j).is_some_and(is_space) {
            j + 1
        } else {
            j
        }
    }

    fn token(&self, i: usize) -> Option<Match> {
        let c = self.chars[i];
        if self.data.basic {
            if !c.is_ascii_digit() {
                return None;
            }
            let (end, spoken) = self.quantity(i)?;
            return Match::new(end, spoken);
        }
        if let Some(m) = self.link(i) {
            return Some(m);
        }
        if c == 'R' && self.char(i + 1) == Some('$') {
            return self.prefixed_amount(i + 2, Currency::Real);
        }
        // "3 x 5": a sign before a letter.
        if c == 'x'
            && let Some(m) = self.symbol(i)
        {
            return Some(m);
        }
        if c.is_alphabetic() {
            return self
                .numbered_book(i)
                .or_else(|| self.book_reference(i))
                .or_else(|| self.code_amount(i))
                .or_else(|| self.local_amount(i))
                .or_else(|| self.region_postcode(i))
                .or_else(|| self.code(i))
                .or_else(|| self.iban(i))
                .or_else(|| self.short_name(i))
                .or_else(|| self.abbreviation(i))
                .or_else(|| self.street(i))
                .or_else(|| self.roman(i))
                .or_else(|| self.slash_words(i))
                .or_else(|| self.quarter_year(i))
                .or_else(|| self.time_name_range(i))
                .or_else(|| self.prefixed_decade(i));
        }
        if matches!(c, '\'' | '’') && self.digit(i + 1) {
            return self.decade(i);
        }
        if let Some(m) = self.symbol(i) {
            return Some(m);
        }
        if c == '.' && self.data.decimal == '.' && self.digit(i + 1) {
            return self.bare_decimal(i);
        }
        if (c == '-' || c == '−') && self.digit(i + 1) && !self.data.minus.is_empty() {
            let (end, spoken) = self.quantity(i + 1)?;
            return Match::new(end, format!("{} {spoken}", self.data.minus));
        }
        if c == '+' && self.digit(i + 1) {
            let Some((end, spoken)) = self.phone(i + 1, true) else {
                // "+5" and "+1 000" stay as written, whole.
                let number = self.parse_number(i + 1)?;
                let end = number.end;
                return (number.grouped && self.is_end(end))
                    .then(|| self.chars[i..end].iter().collect())
                    .and_then(|written| Match::new(end, written));
            };
            let plus = if self.data.plus.is_empty() {
                "+"
            } else {
                self.data.plus
            };
            return Match::new(end, format!("{plus} {spoken}"));
        }
        if let Some(currency) = currency_symbol(c) {
            return self.prefixed_amount(i + 1, currency);
        }
        if let Some(m) = self.local_amount(i) {
            return Some(m);
        }
        if c == '(' && self.digit(i + 1) {
            let (end, spoken) = self.phone(i, false)?;
            return Match::new(end, spoken);
        }
        if c.is_ascii_digit() {
            return self.number(i);
        }
        None
    }

    fn abbreviation(&self, i: usize) -> Option<Match> {
        for abbreviation in self.data.abbreviations {
            let written = abbreviation.written;
            if !self.starts_with(i, written) {
                continue;
            }
            let end = i + written.chars().count();
            let last = written.chars().last()?;
            if last.is_alphanumeric() && self.char(end).is_some_and(char::is_alphanumeric) {
                continue;
            }
            let spoken = abbreviation.spoken.to_string();
            match abbreviation.kind {
                AbbreviationKind::Title => {
                    // "Mr. Smith", and "St-Denis" for a title without a period.
                    let joins = |c: char| c.is_whitespace() || (c == '-' && last != '.');
                    let before_name = self.char(end).is_some_and(joins)
                        && self.char(end + 1).is_some_and(char::is_uppercase);
                    // "J. M. Dupont": a single letter after an initial is an initial too.
                    let previous = self.previous_word(i);
                    let initial = written.chars().count() == 2
                        && previous.chars().count() == 1
                        && previous.chars().all(char::is_uppercase);
                    if before_name && !initial {
                        return Match::new(end, spoken);
                    }
                }
                AbbreviationKind::Number | AbbreviationKind::Currency => {
                    let next = self.skip_space(end);
                    if self.digit(next) {
                        return Some(Match {
                            end: next,
                            spoken: format!("{spoken} "),
                            forced: true,
                        });
                    }
                }
                AbbreviationKind::Phrase => {
                    if self.is_end(end) {
                        return Match::new(end, spoken);
                    }
                }
                AbbreviationKind::PhraseEnd => {
                    if self.is_end(end) {
                        let mut next = end;
                        while self.char(next).is_some_and(char::is_whitespace) {
                            next += 1;
                        }
                        let ends_sentence = next >= self.chars.len()
                            || (next > end && self.chars[next].is_uppercase());
                        let period = if last == '.' && ends_sentence {
                            "."
                        } else {
                            ""
                        };
                        return Match::new(end, format!("{spoken}{period}"));
                    }
                }
            }
        }
        None
    }

    /// An abbreviated weekday before a date ("Mon, Jan 6", "lun. 6 janv.", "mar. 5 nov.", where
    /// "mar." is no month), or month next to a day ("Dec. 25", "25 déc. 2024", "25. Dez."), read
    /// as its name. Its period goes, unless it ends the sentence after a month.
    fn short_name(&self, i: usize) -> Option<Match> {
        if let Some((end, name)) = self.short_word(self.data.short_weekdays, i) {
            let stop = end + usize::from(self.char(end) == Some('.'));
            let gap = stop + usize::from(self.char(stop) == Some(','));
            let next = gap + 1;
            let date = self.char(gap).is_some_and(is_space)
                && (self.month_at(next)
                    || self.day_at(next).is_some_and(|day| self.month_after(day)));
            if date {
                return Match::new(stop, name);
            }
        }
        let (end, name) = self.short_month(i)?;
        if self.char(end) != Some('.') {
            return Match::new(end, name);
        }
        let mut next = end + 1;
        while self.char(next).is_some_and(char::is_whitespace) {
            next += 1;
        }
        let ends_sentence =
            next >= self.chars.len() || (next > end + 1 && self.chars[next].is_uppercase());
        let period = if ends_sentence { "." } else { "" };
        Match::new(end + 1, format!("{name}{period}"))
    }

    /// Whether position `i` starts a sentence: at the start of the text or after a sentence end,
    /// past spaces and opening brackets or quotes.
    fn sentence_start(&self, i: usize) -> bool {
        let mut j = i;
        while j > 0 && (self.chars[j - 1].is_whitespace() || OPENERS.contains(&self.chars[j - 1])) {
            j -= 1;
        }
        j == 0 || matches!(self.chars[j - 1], '.' | '!' | '?' | '…' | ':')
    }

    /// The name of an abbreviation of `table` written at `i`, as written or with a capital at the
    /// start of a sentence ("Lun.", but "Jan" inside one is a name), and where the abbreviation
    /// ends, before its period.
    fn short_word(&self, table: &[(&str, &str)], i: usize) -> Option<(usize, String)> {
        let letters = self.chars[i..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .count();
        let end = i + letters;
        if !(2..=5).contains(&letters) || !self.is_end(end) || !self.by_date(i, end) {
            return None;
        }
        let word = &self.chars[i..end];
        let name = table.iter().find_map(|(short, name)| {
            let mut written = short.chars();
            let first = written.next()?;
            if !written.eq(word[1..].iter().copied()) {
                return None;
            }
            if first == word[0] {
                Some(name.to_string())
            } else if first.is_lowercase()
                && first.to_uppercase().eq([word[0]])
                && self.sentence_start(i)
            {
                Some(self.lang.capitalize(name))
            } else {
                None
            }
        })?;
        Some((end, name))
    }

    /// Whether the word from `i` to `end` is where a date may be: before a period, a comma, a
    /// number or a capital, or after a word that starts with a number.
    fn by_date(&self, i: usize, end: usize) -> bool {
        let after_number = || {
            let mut start = i - 1;
            while start > 0 && !self.chars[start - 1].is_whitespace() {
                start -= 1;
            }
            self.digit(start)
        };
        matches!(self.char(end), Some('.' | ','))
            || (self.char(end).is_some_and(is_space)
                && self
                    .char(end + 1)
                    .is_some_and(|c| c.is_ascii_digit() || c.is_uppercase()))
            || (i > 1 && is_space(self.chars[i - 1]) && after_number())
    }

    /// An abbreviated month at `i` before a year ("Dec 2024") or next to a day, its name, and
    /// where it ends before its period. Before a day, the date must end there or a year follow
    /// ("Dec. 25, 2024", "Dec 25.", not "Jan. 3 of us agreed", where a sentence may start); after
    /// a day, its period is enough unless a number follows ("25 déc.", "6 Jan. Then", not "5 Dec.
    /// 3 people stayed"), and so are the date ending there, a lowercase word or a year ("25 Dec,
    /// we", "on 5 Dec we met", "5 Dec. 2024"). One that is also a word ("mar", "set", "sept" in
    /// French) needs a year: "7 sept 2024", not "j'en ai 7 sept" or "Fuimos al mar. 3 niños".
    fn short_month(&self, i: usize) -> Option<(usize, String)> {
        let (end, name) = self.short_word(self.data.short_months, i)?;
        let word: String = self.chars[i..end].iter().collect();
        let period = self.char(end) == Some('.');
        let after = end + usize::from(period);
        let loose = !self.common_word(&word)
            && !self
                .data
                .short_month_words
                .contains(&word.to_lowercase().as_str());
        let day_after = self.char(after).is_some_and(is_space)
            && self
                .day_at(after + 1)
                .is_some_and(|day| self.year_after(day) || (loose && self.date_ends(day)));
        let lowercase = self.char(after).is_some_and(is_space)
            && self.char(after + 1).is_some_and(char::is_lowercase);
        let before_number = self.char(after).is_some_and(is_space) && self.digit(after + 1);
        let day_before = self.day_before(i)
            && (self.year_after(after)
                || (loose && ((period && !before_number) || lowercase || self.date_ends(after))));
        (day_after || day_before || self.year_after(after)).then_some((end, name))
    }

    /// Where a day of the month written at `j` ends: "25", "06", "1st", "1er", and "25." in
    /// German.
    fn day_at(&self, j: usize) -> Option<usize> {
        let digits = self.digits_at(j);
        let day = digits.len() <= 2 && digits.parse::<u64>().is_ok_and(|d| (1..=31).contains(&d));
        let mut end = j + digits.len();
        if self.char(end) == Some('.') && !self.data.ordinal_period_nouns.is_empty() {
            end += 1;
        } else if let Some(suffix) = self.data.ordinal_suffixes.iter().find(|s| {
            self.starts_with(end, s) && self.lang.ordinal_with_suffix(&digits, s).is_some()
        }) {
            end += suffix.chars().count();
        }
        (day && self.is_end(end)).then_some(end)
    }

    /// Whether a day of the month ends one space before the word at `i` ("25 Dec", "1er janv.",
    /// "25. Dez."), or before the word of `Data::day_of` before it ("3 de ago.").
    fn day_before(&self, i: usize) -> bool {
        if i == 0 || !is_space(self.chars[i - 1]) {
            return false;
        }
        let mut start = i - 1;
        while start > 0 && !self.chars[start - 1].is_whitespace() {
            start -= 1;
        }
        let word: String = self.chars[start..i - 1].iter().collect();
        if !self.data.day_of.is_empty() && word == self.data.day_of {
            return self.day_before(start);
        }
        self.word_start(start) && self.day_at(start) == Some(i - 1)
    }

    /// Whether a date may end at `k`: at the end, before punctuation, or before a year.
    fn date_ends(&self, k: usize) -> bool {
        match self.char(k) {
            None => true,
            Some(c) if is_space(c) => self.year_after(k),
            Some(_) => self.is_end(k),
        }
    }

    /// Whether a year, 1000 to 2099, follows position `k` after one space.
    fn year_after(&self, k: usize) -> bool {
        let year = self.digits_at(k + 1);
        self.char(k).is_some_and(is_space)
            && year.len() == 4
            && year
                .parse::<u64>()
                .is_ok_and(|y| (1000..=2099).contains(&y))
            && self.is_end(k + 5)
    }

    /// Whether `word` is a common word of the language, in any case.
    fn common_word(&self, word: &str) -> bool {
        case::common_words(self.data).is_some_and(|words| words.contains_key(&word.to_lowercase()))
    }

    /// Whether the word at `j` is a month, in full or abbreviated next to a day.
    fn month_at(&self, j: usize) -> bool {
        let word: String = self.chars[j.min(self.chars.len())..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .collect();
        self.lang.month(&word).is_some() || self.short_month(j).is_some()
    }

    /// Whether a month follows the number that ends at `end`, after one space.
    fn month_after(&self, end: usize) -> bool {
        self.char(end).is_some_and(is_space) && self.month_at(end + 1)
    }

    /// Whether the word before position `i`, past spaces and a period, is a month.
    fn month_before(&self, i: usize) -> bool {
        let word = self.previous_word(i);
        if self.lang.month(&word).is_some() {
            return true;
        }
        let mut j = i;
        while j > 0 && self.chars[j - 1].is_whitespace() {
            j -= 1;
        }
        j -= usize::from(j > 0 && self.chars[j - 1] == '.');
        let start = j - word.chars().count();
        !word.is_empty() && self.short_month(start).is_some()
    }

    /// A Roman numeral where it is sure to be a number: with a French ordinal suffix ("XIXe",
    /// "Ier"), before "siècle" or "century", after a counting noun ("chapitre III") or after a
    /// name ("Louis XIV", "Jean-Paul II"). Never "I", "L" or "C" alone.
    fn roman(&self, i: usize) -> Option<Match> {
        let numeral: String = self.chars[i..]
            .iter()
            .take_while(|c| matches!(c, 'I' | 'V' | 'X' | 'L' | 'C'))
            .collect();
        if numeral.is_empty() || matches!(numeral.as_str(), "L" | "C") {
            return None;
        }
        let value = roman_value(&numeral)?;
        let letters = numeral.chars().count();
        let start = i + letters;
        if let Some(suffix) = self
            .data
            .roman_suffixes
            .iter()
            .find(|s| self.starts_with(start, s))
        {
            let end = start + suffix.chars().count();
            if self.is_end(end) {
                return Match::new(
                    end,
                    self.lang.ordinal_with_suffix(&value.to_string(), suffix)?,
                );
            }
        }
        if !self.is_end(start) {
            return None;
        }
        let next = self.next_word(start).to_lowercase();
        if !self.data.century.is_empty() && next == self.data.century {
            return Match::new(start, self.lang.ordinal(&value.to_string(), false)?);
        }
        let spoken = self.lang.roman(value, &self.previous_word(i), letters)?;
        // "Ludwig XIV. war", "Ludwig XIV., der": the period marks the numeral, not an end.
        let marks_numeral = self.char(start) == Some('.')
            && (self.char(start + 1) == Some(',')
                || (self.char(start + 1).is_some_and(is_space)
                    && self.char(start + 2).is_some_and(char::is_lowercase)));
        if self.data.roman_period && marks_numeral {
            return Match::new(start + 1, spoken);
        }
        Match::new(start, spoken)
    }

    /// "et/ou", "and/or": two words joined by a slash, read as two words.
    fn slash_words(&self, i: usize) -> Option<Match> {
        let first = self.chars[i..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .count();
        let slash = i + first;
        if self.char(slash) != Some('/') {
            return None;
        }
        let second = self.chars[slash + 1..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .count();
        let end = slash + 1 + second;
        let token: String = self.chars[i..end].iter().collect();
        if first < 2 || second < 2 || !self.is_end(end) || self.data.unit(&token).is_some() {
            return None;
        }
        Match::new(end, token.replace('/', " "))
    }

    /// "§ 53", "A & B", "2 + 2 = 4", "3 × 5", "10 - 3 = 7", "3 < 4", "×2", "#1", "~50", "±5", "½".
    fn symbol(&self, i: usize) -> Option<Match> {
        let c = self.chars[i];
        let spaced = |j: usize| self.char(j).is_some_and(char::is_whitespace);
        let lang = self.lang;
        let data = self.data;
        let word = |w: &'static str| (!w.is_empty()).then_some(w);
        match c {
            '§' => {
                let mut start = i + 1;
                if self.char(start) == Some('§') {
                    start += 1;
                }
                let first_start = self.skip_space(start);
                let first = self.digits_at(first_start);
                if first.is_empty() {
                    return None;
                }
                let mut end = first_start + first.len();
                let mut spoken = lang.integer(&first)?;
                let mut plural = start > i + 1;
                if self.char(end).is_some_and(|c| HYPHENS.contains(&c)) && self.digit(end + 1) {
                    let last = self.digits_at(end + 1);
                    spoken = format!("{spoken} {} {}", word(data.to)?, lang.integer(&last)?);
                    end += 1 + last.len();
                    plural = true;
                }
                if !self.is_end(end) {
                    return None;
                }
                let name = word(data.section[usize::from(plural)])?;
                Match::new(end, format!("{name} {spoken}"))
            }
            '&' if spaced(i + 1) => Match::new(i + 1, word(data.and)?.to_string()),
            '+' | '=' | '×' | 'x' | '*' | '-' | '−' | '<' | '>' | '≤' | '≥' | '≠'
                if spaced(i + 1) =>
            {
                let before = i.checked_sub(2).and_then(|j| self.char(j));
                let after = self.char(i + 2);
                let numbers = spaced(i.checked_sub(1)?)
                    && before.is_some_and(|c| c.is_ascii_digit())
                    && after.is_some_and(|c| c.is_ascii_digit());
                if !numbers {
                    return None;
                }
                let spoken = match c {
                    '+' => data.plus,
                    '=' => data.equals,
                    '×' | 'x' if !data.by.is_empty() && !self.arithmetic(i) => data.by,
                    '×' | 'x' | '*' => data.times,
                    '−' => data.minus,
                    '-' if self.arithmetic(i) => data.minus,
                    '<' => data.comparisons[0],
                    '>' => data.comparisons[1],
                    '≤' => data.comparisons[2],
                    '≥' => data.comparisons[3],
                    '≠' => data.comparisons[4],
                    _ => "",
                };
                Match::new(i + 1, word(spoken)?.to_string())
            }
            // "×2", but not "x2", which may be a name or a variable.
            '×' if self.digit(i + 1) => {
                let number = self.parse_number(i + 1)?;
                if !self.is_end(number.end) {
                    return None;
                }
                Some(Match {
                    end: i + 1,
                    spoken: format!("{} ", word(data.times)?),
                    forced: true,
                })
            }
            '#' | '~' | '≈' | '±' => {
                let next = if c == '#' {
                    i + 1
                } else {
                    self.skip_space(i + 1)
                };
                if !self.digit(next) {
                    return None;
                }
                let spoken = match c {
                    '#' => data.number_word,
                    '±' => data.plus_minus,
                    _ => data.about,
                };
                Some(Match {
                    end: next,
                    spoken: format!("{} ", word(spoken)?),
                    forced: true,
                })
            }
            '½' | '¼' | '¾' if self.is_end(i + 1) => {
                let (n, d) = match c {
                    '½' => (1, 2),
                    '¼' => (1, 4),
                    _ => (3, 4),
                };
                Match::new(i + 1, lang.fraction(n, d)?.to_string())
            }
            _ => None,
        }
    }

    /// Whether the numbers around the sign at `i` are next to another sign of arithmetic, so that
    /// a hyphen is a minus ("10 - 3 = 7", "2 + 5 - 3") and not a range, a score or a list ("10 -
    /// 20", "4 - 4 - 2"), and an "x" is "times" and not "by" ("3 x 5 = 15", "1920 x 1080").
    fn arithmetic(&self, i: usize) -> bool {
        const SIGNS: [char; 5] = ['+', '=', '×', '*', '−'];
        let in_number = |j: usize| {
            self.digit(j) || (matches!(self.char(j), Some('.' | ',')) && self.digit(j + 1))
        };
        let mut start = i - 1;
        while start > 0 && in_number(start - 1) {
            start -= 1;
        }
        let before = start >= 3
            && self.chars[start - 1] == ' '
            && SIGNS.contains(&self.chars[start - 2])
            && self.chars[start - 3] == ' ';
        let mut end = i + 2;
        while in_number(end) {
            end += 1;
        }
        let after = self.char(end) == Some(' ')
            && self.char(end + 1).is_some_and(|c| SIGNS.contains(&c))
            && self.char(end + 2) == Some(' ');
        before || after
    }

    /// A token that starts with a digit.
    fn number(&self, i: usize) -> Option<Match> {
        if let Some(m) = self.numbered_book(i) {
            return Some(m);
        }
        for (written, spoken) in self.data.expressions {
            let end = i + written.chars().count();
            if self.starts_with(i, written) && self.is_end(end) {
                return Match::new(end, spoken.to_string());
            }
        }
        if let Some(m) = self
            .postcode(i)
            .or_else(|| self.code(i))
            .or_else(|| self.lettered_number(i))
            .or_else(|| self.identifier(i))
            .or_else(|| self.cued_phone(i))
        {
            return Some(m);
        }
        if let Some(m) = self.mixed_number(i) {
            return Some(m);
        }
        if let Some(m) = self.score_or_ratio(i) {
            return Some(m);
        }
        if self.char(i + 1) == Some('/')
            && self.digit(i + 2)
            && !self.digit(i + 3)
            && self.is_end(i + 3)
        {
            let (n, d) = (self.chars[i].to_digit(10)?, self.chars[i + 2].to_digit(10)?);
            let spoken = self.lang.fraction_after(n, d, &self.previous_word(i))?;
            return Match::new(i + 3, spoken);
        }
        if let Some(m) = self.date(i) {
            return Some(m);
        }
        if let Some(m) = self
            .month_year(i)
            .or_else(|| self.year_range(i))
            .or_else(|| self.decade(i))
            .or_else(|| self.day_half_range(i))
        {
            return Some(m);
        }
        if let Some(m) = self.duration(i) {
            return Some(m);
        }
        if let Some(m) = self.time_or_reference(i) {
            return Some(m);
        }
        if self.data.decimal_comma && self.decimal_after_book(i) {
            return None;
        }
        if let Some(m) = self.range(i) {
            return Some(m);
        }
        if let Some((end, spoken)) = self.phone(i, false) {
            return Match::new(end, spoken);
        }
        if let Some(m) = self.ordinal(i) {
            return Some(m);
        }
        if let Some(m) = self.times_after(i) {
            return Some(m);
        }
        let (end, spoken) = self.quantity(i)?;
        Match::new(end, spoken)
    }

    /// A whole number and a fraction: "2 1/2", "2½", and in French "3 ans 1/2".
    fn mixed_number(&self, i: usize) -> Option<Match> {
        let digits = self.digit_count(i);
        if digits > 3 || self.chars[i] == '0' {
            return None;
        }
        let mut j = i + digits;
        let mut noun = None;
        if self.char(j).is_some_and(is_space) {
            let letters = self.chars[j + 1..]
                .iter()
                .take_while(|c| c.is_alphabetic())
                .count();
            let after = j + 1 + letters;
            let unit = || {
                let word: String = self.chars[j + 1..after].iter().collect();
                self.data.unit(&word).is_some()
            };
            if letters >= 1
                && self.char(after).is_some_and(is_space)
                && ((letters >= 2 && self.chars[j + 1].is_lowercase()) || unit())
            {
                noun = Some(j + 1..after);
                j = after;
            }
            j += 1;
        }
        let (index, end) = match self.char(j)? {
            '½' => (0, j + 1),
            '¼' => (3, j + 1),
            '¾' => (4, j + 1),
            n if j > i + digits
                && self.char(j + 1) == Some('/')
                && self.digit(j + 2)
                && !self.digit(j + 3) =>
            {
                let (n, d) = (n.to_digit(10)?, self.chars[j + 2].to_digit(10)?);
                (fraction_index(n, d)?, j + 3)
            }
            _ => return None,
        };
        if !self.is_end(end) {
            return None;
        }
        let noun = noun.map(|word| self.chars[word].iter().collect::<String>());
        if noun
            .as_ref()
            .is_some_and(|word| self.lang.month(word).is_some())
        {
            return None;
        }
        let whole = self.digits_at(i);
        // "3 kg 1/2": the unit's word, "trois kilogrammes et demi".
        let noun = noun.map(|word| match self.data.unit(&word) {
            Some([one, many]) => if strip_zeros(&whole) == "1" {
                one
            } else {
                many
            }
            .to_string(),
            None => word,
        });
        let next = self.next_word(end);
        let spoken = self
            .lang
            .mixed_number(&whole, index, noun.as_deref(), &next)?;
        Match::new(end, spoken)
    }

    /// Two numbers of up to three digits joined by a hyphen or a colon at `i` ("3-1", "3 - 1",
    /// "16:9"), whether it is a colon, and where they end; not before a unit, a currency or a
    /// percentage ("lost 10-15 pounds").
    fn number_pair(&self, i: usize) -> Option<(String, String, bool, usize)> {
        let digits = self.digit_count(i);
        let j = i + digits;
        let spaced = self.char(j).is_some_and(is_space);
        let sign = j + usize::from(spaced);
        let colon = self.char(sign) == Some(':');
        if digits == 0
            || digits > 3
            || !(colon || self.char(sign).is_some_and(|c| HYPHENS.contains(&c)))
            || (spaced && (colon || !self.char(sign + 1).is_some_and(is_space)))
        {
            return None;
        }
        let start = sign + 1 + usize::from(spaced);
        let second = self.digits_at(start);
        let end = start + second.len();
        if second.is_empty() || second.len() > 3 || !self.is_end(end) || self.measure_after(end) {
            return None;
        }
        Some((self.digits_at(i), second, colon, end))
    }

    /// A score next to a word of `Data::score_words` ("won 3-1", "a 3-1 win", "gewann 3:1"), with
    /// the scores after it in a list ("won 6-4, 6-3"), or a ratio next to one of
    /// `Data::ratio_words` ("aspect ratio 16:9", "2:1 odds", "a ratio of 3:1"). A score with a
    /// hyphen is none before another word ("verloren 2-3 Spiele"), nor one with a colon that is a
    /// time ("Stand 15:30") unless a verb of `Data::score_verbs` comes before it and its numbers
    /// have two digits ("gewann 21:19", not "won 1:30"); neither is after a book ("Mark 3:1 win")
    /// or a word of time ("at 16:30 ratio"), or before a time marker ("Score 3:30 pm", "gagné
    /// 10:30 du matin").
    fn score_or_ratio(&self, i: usize) -> Option<Match> {
        let (first, second, colon, end) = self.number_pair(i)?;
        let previous = self.previous_word(i).to_lowercase();
        let of = colon && self.ratio_of(i);
        if (self.lang.is_time_word(&previous) && !of)
            || self.book_before(i).is_some()
            || self.time_marker(end)
        {
            return None;
        }
        let data = self.data;
        let next = self.next_word(end).to_lowercase();
        let verb = data.score_verbs.contains(&previous.as_str());
        let clock = |first: &str, second: &str| {
            colon
                && first.parse::<u64>().is_ok_and(|h| h <= 23)
                && second.len() == 2
                && second.parse::<u64>().is_ok_and(|m| m <= 59)
        };
        // "gewann 21:19", but "won 1:30" or "won 10:05" may be a time.
        let score = |first: &str, second: &str, next: &str| {
            let after_verb = verb && first.len() == 2 && !second.starts_with('0');
            (after_verb || !clock(first, second))
                && (colon || next.is_empty() || data.score_words.contains(&next))
        };
        let near =
            |words: &[&str]| words.contains(&previous.as_str()) || words.contains(&next.as_str());
        let is_score = (verb || near(data.score_words)) && score(&first, &second, &next);
        let to = if is_score {
            data.score_to
        } else if of || (colon && near(data.ratio_words)) {
            data.ratio_to
        } else {
            return None;
        };
        if to.is_empty() {
            return None;
        }
        let read = |a: &str, b: &str| -> Option<String> {
            Some(format!(
                "{} {to} {}",
                self.lang.cardinal(a)?,
                self.lang.cardinal(b)?
            ))
        };
        let mut spoken = read(&first, &second)?;
        let mut end = end;
        while is_score && self.char(end) == Some(',') && self.char(end + 1) == Some(' ') {
            let Some((a, b, more_colon, more_end)) = self.number_pair(end + 2) else {
                break;
            };
            let next = self.next_word(more_end).to_lowercase();
            if more_colon != colon || !score(&a, &b, &next) || self.time_marker(more_end) {
                break;
            }
            spoken.push_str(", ");
            spoken.push_str(&read(&a, &b)?);
            end = more_end;
        }
        Match::new(end, spoken)
    }

    /// Whether `Data::of` and a word of `Data::ratio_words` come before position `i` ("a ratio
    /// of 3:1").
    fn ratio_of(&self, i: usize) -> bool {
        let of = self.previous_word(i);
        if self.data.of.is_empty() || of.to_lowercase() != self.data.of {
            return false;
        }
        let mut j = i;
        while j > 0 && self.chars[j - 1].is_whitespace() {
            j -= 1;
        }
        let before = self.previous_word(j - of.chars().count()).to_lowercase();
        self.data.ratio_words.contains(&before.as_str())
    }

    /// A number before "x" or "×": "5x", "1.5x faster"; not after a currency whose amount it
    /// cannot be ("R$ 10x") or a book ("Joh 3,16x").
    fn times_after(&self, i: usize) -> Option<Match> {
        let mut j = i + self.digit_count(i);
        if self.char(j) == Some(self.data.decimal) && self.digit(j + 1) {
            j += 1 + self.digit_count(j + 1);
        }
        if !matches!(self.char(j), Some('x' | '×')) {
            return None;
        }
        let number = self.parse_number(i)?;
        if !matches!(self.char(number.end), Some('x' | '×')) || !self.is_end(number.end + 1) {
            return None;
        }
        let before = self.chars[..i].iter().rev().find(|c| !c.is_whitespace());
        if before.is_some_and(|&c| currency_symbol(c).is_some()) || self.book_before(i).is_some() {
            return None;
        }
        let words = self.data.times_after;
        if words[0].is_empty() {
            return None;
        }
        let spoken = self
            .lang
            .unit(words, &number.int, number.fraction.as_deref())?;
        Match::new(number.end + 1, spoken)
    }

    /// A decimal without its leading zero: ".5" is "point five", ".5 km", ".5%"; not before a word
    /// other than a unit, which may name it (".22 caliber", ".500 average").
    fn bare_decimal(&self, i: usize) -> Option<Match> {
        let (end, spoken) = self.quantity(i)?;
        if !self.next_word(end).is_empty() {
            return None;
        }
        let zero = format!("{} {} ", self.lang.cardinal("0")?, self.data.point);
        let spoken = match spoken.strip_prefix(&zero) {
            Some(rest) => format!("{} {rest}", self.data.point),
            None => spoken,
        };
        Match::new(end, spoken)
    }

    fn parse_number(&self, i: usize) -> Option<Number> {
        let mut int = self.digits_at(i);
        let mut j = i + int.len();
        if int.is_empty() {
            if self.char(i) != Some(self.data.decimal) || !self.digit(i + 1) {
                return None;
            }
            int.push('0');
        }
        let mut grouped = None;
        if int.len() <= 3 && !int.starts_with('0') {
            while let Some(separator) = self.char(j) {
                let group = self.digits_at(j + 1);
                if !self.data.groups.contains(&separator)
                    || (is_space(separator) && self.after_country_code(i))
                    || group.len() != 3
                    || (self.data.decimal_comma && grouped.is_some_and(|g| g != separator))
                    || (self.data.decimal_comma
                        && separator == '.'
                        && grouped.is_none()
                        && !self.sure_point_group(j))
                {
                    break;
                }
                int.push_str(&group);
                j += 4;
                grouped = Some(separator);
            }
        }
        let decimal = match self.char(j) {
            Some(',') if self.data.decimal_comma => grouped != Some(','),
            c => c == Some(self.data.decimal) && grouped != Some(self.data.decimal),
        };
        let mut fraction = None;
        if decimal && self.digit(j + 1) {
            let digits = self.digits_at(j + 1);
            j += 1 + digits.len();
            fraction = Some(digits);
        }
        Some(Number {
            int,
            fraction,
            grouped: grouped.is_some(),
            end: j,
        })
    }

    /// Whether the number at `i` follows a country code and groups of a phone number apart by
    /// spaces ("+255 712 345 678"), whose groups are no thousands.
    fn after_country_code(&self, i: usize) -> bool {
        let mut k = i;
        while k > 0 && i - k <= LONGEST_GROUPS && (self.digit(k - 1) || is_space(self.chars[k - 1]))
        {
            k -= 1;
        }
        k > 0 && k < i && self.chars[k - 1] == '+'
    }

    /// Whether the point at `j`, before three digits, is sure to separate thousands where it may
    /// also be the decimal point: more groups follow ("1.000.000"), a decimal comma ("10.000,50"),
    /// or the group ends in "00" ("2.500").
    fn sure_point_group(&self, j: usize) -> bool {
        let next = j + 4;
        let after = self.digit_count(next + 1);
        self.digits_at(j + 1).ends_with("00")
            || (self.char(next) == Some('.') && after == 3)
            || (self.char(next) == Some(',') && after > 0 && after != 3)
    }

    fn read(&self, number: &Number) -> Option<String> {
        match &number.fraction {
            Some(fraction) => self.lang.decimal(&number.int, fraction),
            None if number.grouped => self.lang.cardinal(&number.int),
            None => self.lang.integer(&number.int),
        }
    }

    /// A number with what follows it: a percent sign, a currency, degrees, or nothing.
    fn quantity(&self, i: usize) -> Option<(usize, String)> {
        let number = self.parse_number(i)?;
        let after = self.skip_space(number.end);
        if self.char(after) == Some('%') && self.is_end(after + 1) {
            let spoken = self.lang.percent(&self.read(&number)?)?;
            // "asilimia 25%", "Kashi 25%": the word is not said twice.
            let word = self.data.percent;
            let spoken = match spoken.strip_prefix(word) {
                Some(rest) if !word.is_empty() && self.previous_word(i).to_lowercase() == word => {
                    rest.trim_start().to_string()
                }
                _ => spoken,
            };
            return Some((after + 1, spoken));
        }
        if self.data.basic {
            if !self.is_end(number.end) {
                return None;
            }
            return Some((number.end, self.read(&number)?));
        }
        // "1 Mio. €": the period of a symbol before a currency ends no sentence.
        if let Some((words, symbol_end)) = self.scale_symbol(number.end)
            && let period = usize::from(self.char(symbol_end) == Some('.'))
            && let Some((currency, end)) = self.currency_after(self.skip_space(symbol_end + period))
            && self.is_end(end)
        {
            return Some((end, self.scaled_amount(&number, words, currency)?));
        }
        let amount = self.with_cents(&number);
        let amount = amount.as_ref().unwrap_or(&number);
        if let Some((currency, end)) = self.currency_after(self.skip_space(amount.end))
            && self.is_end(end)
        {
            let spoken = self
                .lang
                .amount(currency, &amount.int, amount.fraction.as_deref())?;
            return Some((end, spoken));
        }
        for (symbol, words) in self.data.units {
            if !self.starts_with(after, symbol) {
                continue;
            }
            let end = after + symbol.chars().count();
            // "the 1920 s", "page 5 s": "s" alone is seconds only after a decimal ("1.5 s").
            let letter = *symbol == "s" && number.fraction.is_none();
            // "at 11h", "um 12 h": a time.
            let clock =
                DURATIONS[0].contains(symbol) && self.lang.is_time_word(&self.previous_word(i));
            if self.unit_ends(symbol, i, end) && !letter && !clock {
                if let Some(spoken) =
                    self.lang
                        .unit(*words, &number.int, number.fraction.as_deref())
                {
                    return Some((self.past_period(symbol, end), spoken));
                }
                break;
            }
        }
        if let Some(m) = self.degrees(&number, after) {
            return Some(m);
        }
        let hour_word = self.data.hour_word_after;
        if !hour_word.is_empty()
            && number.fraction.is_none()
            && self.next_word(number.end) == hour_word
            && number.int.parse::<u64>().is_ok_and(|h| h <= 24)
        {
            let end = number.end + 1 + hour_word.chars().count();
            if self.is_end(end) {
                return Some((end, self.lang.time(number.int.parse().ok()?, 0, false)?));
            }
        }
        // "TSh 2,000/=": the "/=" of an amount after a currency abbreviation goes.
        let end = if self.starts_with(number.end, "/=")
            && self.is_end(number.end + 2)
            && self.after_currency_abbreviation(i)
        {
            number.end + 2
        } else {
            number.end
        };
        if !self.is_end(end) {
            return None;
        }
        let spoken = if number.fraction.is_none() && !number.grouped {
            self.plain_integer(i, &number)?
        } else {
            self.read(&number)?
        };
        Some((end, spoken))
    }

    /// Whether an abbreviation of `Data::abbreviations` read before a number, such as a currency
    /// ("TSh", "KSh."), comes before position `i`.
    fn after_currency_abbreviation(&self, i: usize) -> bool {
        let previous = self.previous_word(i);
        self.data.abbreviations.iter().any(|a| {
            matches!(
                a.kind,
                AbbreviationKind::Number | AbbreviationKind::Currency
            ) && a.written.trim_end_matches('.') == previous
        })
    }

    /// An integer alone, read after the words around it: a year, the day of a month.
    fn plain_integer(&self, i: usize, number: &Number) -> Option<String> {
        let int = &number.int;
        let day = int.parse::<u64>().is_ok_and(|d| (1..=31).contains(&d)) && !int.starts_with('0');
        let next_is_month = self.month_after(number.end);
        if self.data.day_ordinal && day && (next_is_month || self.month_before(i)) {
            return self.lang.ordinal(int, false);
        }
        if int == "1" && next_is_month && !self.data.first_of_month.is_empty() {
            return Some(self.data.first_of_month.into());
        }
        let next = self.next_word(number.end);
        let after_start = number.end + 2 + next.chars().count();
        let short_month = (!next.is_empty() && self.char(after_start - 1).is_some_and(is_space))
            .then(|| self.short_month(after_start))
            .flatten();
        let after = match short_month {
            Some((_, month)) => month,
            None => self.next_word(after_start - 1),
        };
        if let Some(spoken) = self.lang.integer_before_word(int, &next, &after) {
            return Some(spoken);
        }
        if self.lang.reads_as_year(int) {
            return self.lang.year(int);
        }
        self.lang.integer(int)
    }

    fn degrees(&self, number: &Number, after: usize) -> Option<(usize, String)> {
        if self.char(after) != Some('°') {
            return None;
        }
        let unit = self
            .char(after + 1)
            .filter(|c| matches!(c, 'C' | 'F'))
            .map(String::from);
        let end = after + 1 + usize::from(unit.is_some());
        // Elsewhere "1°" is also an ordinal: only "°C" and "°F" are sure to be degrees.
        if !self.is_end(end) || (unit.is_none() && !self.data.bare_degrees) {
            return None;
        }
        let one = number.int == "1" && number.fraction.is_none();
        Some((
            end,
            self.lang
                .degrees(&self.read(number)?, one, unit.as_deref())?,
        ))
    }

    /// The currency written at `j`, and where it ends.
    fn currency_after(&self, j: usize) -> Option<(Currency, usize)> {
        if let Some(currency) = self.char(j).and_then(currency_symbol) {
            return Some((currency, j + 1));
        }
        for (code, currency) in CURRENCY_CODES {
            if self.starts_with(j, code) {
                return Some((currency, j + code.chars().count()));
            }
        }
        self.local_currency(j)
    }

    /// One of `Data::local_currencies` written at `j`, not inside a word, and where it ends.
    fn local_currency(&self, j: usize) -> Option<(Currency, usize)> {
        self.data
            .local_currencies
            .iter()
            .enumerate()
            .find_map(|(index, (symbols, _))| {
                let symbol = symbols.iter().find(|s| self.starts_with(j, s))?;
                let end = j + symbol.chars().count();
                (!self.char(end).is_some_and(char::is_alphabetic))
                    .then_some((Currency::Local(index), end))
            })
    }

    /// An amount after one of `Data::local_currencies`: "₦500", "NGN 500", "FC 5.000".
    fn local_amount(&self, i: usize) -> Option<Match> {
        let (currency, end) = self.local_currency(i)?;
        self.prefixed_amount(end, currency)
    }

    /// "USD 100": a currency code before an amount.
    fn code_amount(&self, i: usize) -> Option<Match> {
        if !self.chars[i].is_uppercase() || !self.char(i + 3).is_some_and(is_space) {
            return None;
        }
        let (currency, end) = self.currency_after(i)?;
        if end != i + 3 || !self.char(end).is_some_and(is_space) {
            return None;
        }
        self.prefixed_amount(end, currency)
    }

    /// The amount after a currency that ends at `symbol_end`: "$45.99", "€ 45", "$1.5 million",
    /// "$1.2M", "$5-10", "$5-$10".
    fn prefixed_amount(&self, symbol_end: usize, currency: Currency) -> Option<Match> {
        let start = self.skip_space(symbol_end);
        if !self.digit(start) {
            return None;
        }
        let first = self.parse_number(start)?;
        let hyphen = first.end;
        let again = usize::from(
            self.char(hyphen + 1)
                .and_then(currency_symbol)
                .is_some_and(|c| c == currency),
        );
        let (first, number) = if self.char(hyphen).is_some_and(|c| HYPHENS.contains(&c))
            && self.digit(hyphen + 1 + again)
            && !self.data.to.is_empty()
        {
            let number = self.parse_number(hyphen + 1 + again)?;
            (Some(first), number)
        } else {
            (None, first)
        };
        let number = self.with_cents(&number).unwrap_or(number);
        let scale = self.next_word(number.end);
        let plural = self.data.currency(currency)[1];
        let (end, spoken) = if self.data.scales.contains(&scale.as_str())
            && self.is_end(number.end + 1 + scale.chars().count())
            && !plural.is_empty()
        {
            let spoken = self.lang.amount_scale(&self.read(&number)?, &scale, plural);
            (number.end + 1 + scale.chars().count(), spoken)
        } else if let Some((words, end)) = self.scale_symbol(number.end)
            && self.is_end(end)
        {
            // "€5 Mio. im Jahr", "€5 Mio., dann": the period of the symbol ends no sentence
            // before a lowercase word or punctuation.
            let inside = self.char(end) == Some('.')
                && match self.char(end + 1) {
                    Some(',' | ';' | ':' | ')' | '!' | '?') => true,
                    Some(c) if is_space(c) => self.char(end + 2).is_some_and(char::is_lowercase),
                    _ => false,
                };
            (
                end + usize::from(inside),
                self.scaled_amount(&number, words, currency)?,
            )
        } else {
            let spoken = self
                .lang
                .amount(currency, &number.int, number.fraction.as_deref())?;
            (number.end, spoken)
        };
        if !self.is_end(end) {
            return None;
        }
        let Some(first) = first else {
            return Match::new(end, spoken);
        };
        let mut symbol = symbol_end;
        while symbol > 0 && !self.chars[symbol - 1].is_whitespace() {
            symbol -= 1;
        }
        let previous = self.previous_word(symbol);
        let start = self.read(&first)?;
        // "$5-10": the currency once, where the language puts it ("dola tano hadi kumi").
        let spoken = if end == number.end && number.fraction.is_none() {
            let feminine = self.lang.feminine_currency(currency);
            let last = self.lang.cardinal_before_noun(&number.int, feminine)?;
            let range = self.lang.range_words(&start, &last, &previous);
            self.lang.amount_main(&range, plural)
        } else {
            self.lang.range_words(&start, &spoken, &previous)
        };
        Match::new(end, spoken)
    }

    /// The number with two digits after the separator that is not the language's decimal one as
    /// its cents, next to a currency: "1,99 €" in English, "1.50 $" in French.
    fn with_cents(&self, number: &Number) -> Option<Number> {
        let separator = if self.data.decimal == '.' { ',' } else { '.' };
        if number.fraction.is_some()
            || number.grouped
            || self.char(number.end) != Some(separator)
            || self.digit_count(number.end + 1) != 2
        {
            return None;
        }
        Some(Number {
            int: number.int.clone(),
            fraction: Some(self.digits_at(number.end + 1)),
            grouped: false,
            end: number.end + 3,
        })
    }

    /// The symbol of `Data::scale_symbols` after the number that ends at `end` ("M", " bn"), its
    /// words and where it ends.
    fn scale_symbol(&self, end: usize) -> Option<([&'static str; 2], usize)> {
        let at = |j: usize| {
            self.data
                .scale_symbols
                .iter()
                .filter(|(symbol, _)| {
                    self.starts_with(j, symbol)
                        && !self
                            .char(j + symbol.chars().count())
                            .is_some_and(char::is_alphanumeric)
                })
                .max_by_key(|(symbol, _)| symbol.len())
        };
        if let Some((symbol, words)) = at(end) {
            return Some((*words, end + symbol.chars().count()));
        }
        let (symbol, words) =
            at(self.skip_space(end)).filter(|_| self.char(end).is_some_and(is_space))?;
        let start = end + 1;
        // "$5 M. Dupont": a letter alone after a space may be an initial.
        let long = symbol.chars().count() > 1;
        (long || self.currency_after(self.skip_space(start + 1)).is_some())
            .then(|| (*words, start + symbol.chars().count()))
    }

    /// An amount with a scale written as a symbol: "one point two million dollars", "un virgule
    /// deux million d'euros", and "two thousand five hundred euros" for a thousand ("€2.5k"), whose
    /// words are empty.
    fn scaled_amount(
        &self,
        number: &Number,
        words: [&'static str; 2],
        currency: Currency,
    ) -> Option<String> {
        if words[0].is_empty() {
            let fraction = number.fraction.as_deref().unwrap_or("");
            if fraction.len() > 3 {
                return None;
            }
            let int = format!("{}{fraction:0<3}", number.int);
            return self.lang.amount(currency, &int, None);
        }
        let scaled = self
            .lang
            .unit(words, &number.int, number.fraction.as_deref())?;
        let plural = self.data.currency(currency)[1];
        (!plural.is_empty()).then(|| self.lang.amount_main(&scaled, plural))
    }

    /// "1st", "2e", "1.º", and the German "25. Juli", "19. Jahrhundert".
    fn ordinal(&self, i: usize) -> Option<Match> {
        let digits = self.digits_at(i);
        let start = i + digits.len();
        if !self.data.ordinal_period_nouns.is_empty() {
            if self.char(start) != Some('.') {
                return None;
            }
            let word = self.next_word(start + 1);
            if !self.month_after(start + 1)
                && !self.data.ordinal_period_nouns.contains(&word.as_str())
            {
                return None;
            }
            let spoken = self
                .lang
                .ordinal_before_noun(&digits, &self.word_before_day(i), &word)?;
            return Match::new(start + 1, spoken);
        }
        let suffix = self
            .data
            .ordinal_suffixes
            .iter()
            .find(|s| self.starts_with(start, s))?;
        let end = start + suffix.chars().count();
        if !self.is_end(end) {
            return None;
        }
        let previous = self.previous_word(i);
        Match::new(end, self.lang.ordinal_after(&digits, suffix, &previous)?)
    }

    /// "15/03/2024", "15.03.2024", "2024-03-15", "2024/03/15".
    fn date(&self, i: usize) -> Option<Match> {
        let first = self.digits_at(i);
        let separator = self.char(i + first.len())?;
        if !matches!(separator, '/' | '.' | '-') {
            return None;
        }
        let second_start = i + first.len() + 1;
        let second = self.digits_at(second_start);
        let third_start = second_start + second.len() + 1;
        if second.is_empty() || self.char(third_start - 1) != Some(separator) {
            return None;
        }
        let third = self.digits_at(third_start);
        let end = third_start + third.len();
        if !self.is_end(end) {
            return None;
        }
        let iso = first.len() == 4 && matches!(separator, '-' | '/');
        let (year, a, b) = if iso {
            if second.len() != 2 || third.len() != 2 {
                return None;
            }
            (first, third, second)
        } else {
            if first.len() > 2 || second.len() > 2 || third.len() != 4 {
                return None;
            }
            (third, first, second)
        };
        let a: u64 = a.parse().ok()?;
        let b: u64 = b.parse().ok()?;
        let (day, month) = if iso || self.data.day_first || a > 12 {
            (a, b)
        } else if b > 12 || a == b {
            (b, a)
        } else {
            return None;
        };
        if !(1..=31).contains(&day) || !(1..=12).contains(&month) {
            return None;
        }
        let spoken = self.lang.date(day, month, &year, &self.previous_word(i))?;
        Match::new(end, spoken)
    }

    /// A duration of two parts or more, the larger unit first: "1h 20min", "1 h 20 min", "2 Std.
    /// 30 Min.", "1h20m30s", joined by `Data::and` before the last where the language says so
    /// ("duas horas e trinta minutos"). "2h30" without units is a time, or stays as written.
    fn duration(&self, i: usize) -> Option<Match> {
        let digits = self.chars[i..].iter().take_while(|c| c.is_ascii_digit());
        let unit = self.skip_space(i + digits.count());
        let symbols = || DURATIONS.iter().flat_map(|symbols| symbols.iter());
        if !self
            .char(unit)
            .is_some_and(|c| symbols().any(|s| s.starts_with(c)))
        {
            return None;
        }
        let mut parts: Vec<(String, usize)> = Vec::new();
        let mut last_symbol = "";
        let mut end = i;
        while parts
            .last()
            .is_none_or(|&(_, unit)| unit < DURATIONS.len() - 1)
        {
            let start = if parts.is_empty() {
                i
            } else {
                self.skip_space(end)
            };
            let digits = self.digits_at(start);
            if digits.is_empty() || digits.len() > 3 {
                break;
            }
            let after = self.skip_space(start + digits.len());
            let smallest = parts.last().map_or(0, |&(_, unit)| unit + 1);
            let found = (smallest..DURATIONS.len()).find_map(|unit| {
                DURATIONS[unit].iter().find_map(|symbol| {
                    let stop = after + symbol.chars().count();
                    let ends = self.digit(stop) || self.is_end(stop);
                    // "100 m 10 s": "m" is minutes only after hours ("1h20m").
                    let meters = *symbol == "m" && parts.is_empty();
                    let found = self.starts_with(after, symbol) && ends && !meters;
                    found.then_some((unit, *symbol, stop))
                })
            });
            let Some((unit, symbol, stop)) = found else {
                break;
            };
            parts.push((digits, unit));
            last_symbol = symbol;
            end = stop;
            if self.char(end) == Some('.')
                && self.char(end + 1).is_some_and(is_space)
                && self.digit(end + 2)
            {
                end += 1;
            }
        }
        if parts.len() < 2 || !self.is_end(end) {
            return None;
        }
        let spoken = self.duration_words(&parts)?;
        Match::new(self.past_period(last_symbol, end), spoken)
    }

    /// The parts of a duration, each with the index of its unit in `DURATIONS`, read.
    fn duration_words(&self, parts: &[(String, usize)]) -> Option<String> {
        let mut spoken = parts
            .iter()
            .map(|(digits, unit)| {
                let words = self.data.unit(DURATIONS[*unit][0])?;
                self.lang.unit(words, digits, None)
            })
            .collect::<Option<Vec<_>>>()?;
        let last = spoken.pop()?;
        Some(if spoken.is_empty() {
            last
        } else if self.data.duration_and {
            format!("{} {} {last}", spoken.join(", "), self.data.and)
        } else {
            format!("{} {last}", spoken.join(" "))
        })
    }

    /// "1:30:45", hours, minutes and seconds, with the colon after the minutes at `colon`: a time
    /// ("at 13:30:45", "um 13:30:45 Uhr", "The 13:30:45 train"), or a duration whose parts at zero
    /// are not read after a word of `Data::duration_words`, before one of `Data::durations_after`,
    /// or past 23 hours ("ran it in 2:05:00", "1:02:33 long", "lasted 25:10:00"), but never after a
    /// word of time ("at 13:30:45 in London"), where it does not go past 24 hours; next to a word
    /// of `Data::ratio_words` it is a ratio of three numbers and stays ("ratio 1:10:20", "10:10:10
    /// fertilizer").
    fn seconds_time(&self, i: usize, hours: &str, minutes: &str, colon: usize) -> Option<Match> {
        let seconds = self.digits_at(colon + 1);
        let mut end = colon + 1 + seconds.len();
        let previous = self.previous_word(i).to_lowercase();
        let next = self.next_word(end).to_lowercase();
        let ratio = |word: &String| self.data.ratio_words.contains(&word.as_str());
        if ratio(&previous) || ratio(&next) || self.ratio_of(i) {
            return None;
        }
        let (h, m, s): (u64, u64, u64) = (
            hours.parse().ok()?,
            minutes.parse().ok()?,
            seconds.parse().ok()?,
        );
        if minutes.len() != 2 || seconds.len() != 2 || m > 59 || s > 59 {
            return None;
        }
        let hour_word = self.data.hour_word_after;
        let hour_word_after = !hour_word.is_empty() && self.next_word(end) == hour_word;
        let time_word = self.lang.is_time_word(&previous);
        let lasts = !time_word
            && (self.data.duration_words.contains(&previous.as_str())
                || self.data.durations_after.contains(&next.as_str()));
        let clock = hour_word_after || (h <= 23 && !lasts);
        if hour_word_after {
            end += 1 + hour_word.chars().count();
        }
        if !self.is_end(end) || ((clock || time_word) && h > 24) {
            return None;
        }
        let spoken = if clock {
            match s {
                0 => self.lang.time(h, m, false)?,
                s => self.lang.time_seconds(h, m, s)?,
            }
        } else {
            let parts: Vec<(String, usize)> = [hours, minutes, &seconds]
                .into_iter()
                .enumerate()
                .filter(|(_, digits)| strip_zeros(digits) != "0")
                .map(|(unit, digits)| (digits.to_string(), unit))
                .collect();
            self.duration_words(&parts)?
        };
        Match::new(end, spoken)
    }

    /// A month and a year: "12/2024", the month in two digits.
    fn month_year(&self, i: usize) -> Option<Match> {
        if self.char(i + 2) != Some('/') {
            return None;
        }
        let month = self.digits_at(i);
        let year = self.digits_at(i + 3);
        let end = i + 7;
        let m: u64 = month.parse().ok()?;
        let y: u64 = year.parse().ok()?;
        if month.len() != 2
            || year.len() != 4
            || !(1..=12).contains(&m)
            || !(1000..=2099).contains(&y)
            || !self.is_end(end)
        {
            return None;
        }
        Match::new(end, self.lang.month_year(m, &year)?)
    }

    /// A range of years whose last is written with two digits that are no month ("1965-66",
    /// "2024–25", "1999-00"), as "2010-11" may be a year and a month.
    fn year_range(&self, i: usize) -> Option<Match> {
        if !self.char(i + 4).is_some_and(|c| HYPHENS.contains(&c)) {
            return None;
        }
        let first = self.digits_at(i);
        let hyphen = i + first.len();
        let last = self.digits_at(hyphen + 1);
        let end = hyphen + 1 + last.len();
        if first.len() != 4 || last.len() != 2 || !self.is_end(end) || self.data.to.is_empty() {
            return None;
        }
        let start: u64 = first.parse().ok()?;
        let short: u64 = last.parse().ok()?;
        if (1..=12).contains(&short) {
            return None;
        }
        let mut year = start / 100 * 100 + short;
        if year <= start {
            year += 100;
            if year - start > 10 {
                return None;
            }
        }
        if !(1000..=2099).contains(&start) || year > 2099 {
            return None;
        }
        let spoken = self.lang.range_words(
            &self.lang.year(&first)?,
            &self.lang.short_year(&year.to_string(), &last)?,
            &self.previous_word(i),
        );
        Match::new(end, spoken)
    }

    /// A decade or a number with one of `Data::decade_suffixes`: "1960s", "the 90s", "'60s",
    /// "60er", "the 50s and 60s", "1960s-70s", and "1960er-Jahre", whose word after the hyphen is
    /// read as written.
    fn decade(&self, i: usize) -> Option<Match> {
        if self.data.decade_suffixes.is_empty() {
            return None;
        }
        let previous = self.previous_word(i);
        let (mut end, mut spoken) = self.decade_at(i, &previous, self.listed_decade(i))?;
        // "1960s-70s"
        if self.char(end).is_some_and(|c| HYPHENS.contains(&c))
            && self.digit(end + 1)
            && let Some((to_end, to)) = self.decade_at(end + 1, "", true)
            && !self.data.to.is_empty()
        {
            spoken = format!("{spoken} {} {to}", self.data.to);
            end = to_end;
        }
        if self.char(end) == Some('-') {
            let word: String = self.chars[end + 1..]
                .iter()
                .take_while(|c| c.is_alphabetic())
                .collect();
            if !word.is_empty() && self.is_end(end + 1 + word.chars().count()) {
                spoken = format!("{spoken} {word}");
                end += 1 + word.chars().count();
            }
        }
        if !self.is_end(end) {
            return None;
        }
        Match::new(end, spoken)
    }

    /// A decade at `i`, after the word `previous`, and `sure` to be one after another decade: where
    /// it ends, before what follows it, and how it is read.
    fn decade_at(&self, i: usize, previous: &str, sure: bool) -> Option<(usize, String)> {
        let apostrophe = matches!(self.chars[i], '\'' | '’');
        let start = i + usize::from(apostrophe);
        let digits = self.digits_at(start);
        let after = start + digits.len();
        let suffix = self
            .data
            .decade_suffixes
            .iter()
            .find(|s| self.starts_with(after, s))?;
        let spoken = self
            .lang
            .decade(&digits, suffix, previous, sure || apostrophe)?;
        Some((after + suffix.chars().count(), spoken))
    }

    /// Whether the number at `i` follows `Data::and` or `Data::to` after a decade ("the 50s and
    /// 60s"), which makes it one too.
    fn listed_decade(&self, i: usize) -> bool {
        let word = self.previous_word(i).to_lowercase();
        if word.is_empty() || (word != self.data.and && word != self.data.to) {
            return false;
        }
        let mut j = i;
        while j > 0 && self.chars[j - 1].is_whitespace() {
            j -= 1;
        }
        j -= word.chars().count();
        while j > 0 && self.chars[j - 1].is_whitespace() {
            j -= 1;
        }
        let mut start = j;
        while start > 0 && !self.chars[start - 1].is_whitespace() {
            start -= 1;
        }
        if !self.digit(start) && !matches!(self.chars.get(start), Some('\'' | '’')) {
            return false;
        }
        let previous = self.previous_word(start);
        self.decade_at(start, &previous, false)
            .is_some_and(|(end, _)| end == j)
    }

    /// A decade after one of `Data::decade_words` and a hyphen, read after it: "mid-1960s",
    /// "late-90s".
    fn prefixed_decade(&self, i: usize) -> Option<Match> {
        let letters = self.chars[i..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .count();
        let hyphen = i + letters;
        if self.char(hyphen) != Some('-') || !self.digit(hyphen + 1) {
            return None;
        }
        let word: String = self.chars[i..hyphen].iter().collect();
        if !self
            .data
            .decade_words
            .contains(&word.to_lowercase().as_str())
        {
            return None;
        }
        let (end, spoken) = self.decade_at(hyphen + 1, &word, false)?;
        if !self.is_end(end) {
            return None;
        }
        Match::new(end, format!("{word} {spoken}"))
    }

    /// A quarter of a year: "Q3 2024", "T3 2024", capitalized at the start of a sentence; not after
    /// a capitalized word other than a common word that starts the sentence ("the Audi Q3 2024",
    /// "Tesla Q3 2024", but "In Q3 2024") or after an indefinite article ("un T3 2024"), where it
    /// is a name.
    fn quarter_year(&self, i: usize) -> Option<Match> {
        let letter = self.data.quarters.iter().find(|q| self.starts_with(i, q))?;
        let digit = i + letter.chars().count();
        let number = self.char(digit)?.to_digit(10)?;
        if !(1..=4).contains(&number) || !self.year_after(digit + 1) {
            return None;
        }
        let first = self.sentence_start(i);
        let previous = if first {
            String::new()
        } else {
            self.previous_word(i)
        };
        let mut start = i;
        while start > 0 && self.chars[start - 1].is_whitespace() {
            start -= 1;
        }
        let start = start.saturating_sub(previous.chars().count());
        // "the Audi Q3 2024", "Tesla Q3 2024", but "In Q3 2024".
        let name = previous.chars().next().is_some_and(char::is_uppercase)
            && !(self.sentence_start(start) && self.common_word(&previous));
        if name
            || self
                .data
                .indefinite_articles
                .contains(&previous.to_lowercase().as_str())
        {
            return None;
        }
        let year = self.digits_at(digit + 2);
        let spoken = self.lang.quarter(number.into(), &year, &previous)?;
        let spoken = if first {
            self.lang.capitalize(&spoken)
        } else {
            spoken
        };
        Match::new(digit + 6, spoken)
    }

    /// An hour of 1 to 12 at `i`, with its minutes or not, and one of `Data::day_halves` glued to
    /// it or after a space ("9am", "10:30pm", "9 a.m."), before the end of a word or a hyphen:
    /// where it ends, its reading with that word, in capitals when it has no period ("ten thirty
    /// PM", "nine a.m."), and whether that word is glued.
    fn day_half_time(&self, i: usize) -> Option<(usize, String, bool)> {
        if self.data.day_halves.is_empty() {
            return None;
        }
        let hours = self.digits_at(i);
        let h: u64 = hours.parse().ok()?;
        if hours.len() > 2 || !(1..=12).contains(&h) {
            return None;
        }
        let mut j = i + hours.len();
        let mut m = 0;
        if self.char(j) == Some(':') {
            let minutes = self.digits_at(j + 1);
            m = minutes.parse().ok()?;
            if minutes.len() != 2 || m > 59 {
                return None;
            }
            j += 3;
        }
        let glued = !self.char(j).is_some_and(is_space);
        let k = self.skip_space(j);
        let half = self.data.day_halves.iter().find_map(|half| {
            let len = half.chars().count();
            let end = k + len;
            let matches = end <= self.chars.len()
                && self.chars[k..end]
                    .iter()
                    .flat_map(|c| c.to_lowercase())
                    .eq(half.chars());
            let ends = self.is_end(end) || self.char(end).is_some_and(|c| HYPHENS.contains(&c));
            (matches && ends && !self.char(end).is_some_and(char::is_alphanumeric)).then_some(end)
        })?;
        let time = match m {
            0 => self.lang.cardinal(&hours)?,
            m => self.lang.time(h, m, false)?,
        };
        let written: String = self.chars[k..half].iter().collect();
        // "AM", which a voice reads letter by letter, unlike "am"; "a.m." stays as written.
        let written = if written.contains('.') {
            written
        } else {
            written.to_uppercase()
        };
        Some((half, format!("{time} {written}"), glued))
    }

    /// A time of the end of a range after its hyphen, at `j`: "5pm", "5 p.m.", "17:00", "17h",
    /// or one of `Data::time_names`.
    fn range_end_time(&self, j: usize) -> Option<(usize, String)> {
        if let Some((end, spoken, _)) = self.day_half_time(j) {
            return Some((end, spoken));
        }
        if self.digit(j) {
            self.range_end.set(true);
            let time = self.time_or_reference(j).map(|m| (m.end, m.spoken));
            self.range_end.set(false);
            return time;
        }
        self.time_name(j)
    }

    /// One of `Data::time_names` at `j`, as written.
    fn time_name(&self, j: usize) -> Option<(usize, String)> {
        let letters = self.chars[j..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .count();
        let word = &self.chars[j..j + letters];
        let found = self
            .data
            .time_names
            .iter()
            .any(|name| word.iter().flat_map(|c| c.to_lowercase()).eq(name.chars()));
        let end = j + letters;
        (found && (self.is_end(end) || self.char(end).is_some_and(|c| HYPHENS.contains(&c))))
            .then(|| (end, word.iter().collect()))
    }

    /// A time with the half of the day ("10:30pm", "6:30 pm"), or a range of times with it
    /// ("9am-5pm", "9 a.m.-5 p.m.", "9am-noon").
    fn day_half_range(&self, i: usize) -> Option<Match> {
        let (end, spoken, glued) = self.day_half_time(i)?;
        if self.char(end).is_some_and(|c| HYPHENS.contains(&c))
            && let Some((to_end, to)) = self.range_end_time(end + 1)
            && self.is_end(to_end)
        {
            return Match::new(to_end, format!("{spoken} {} {to}", self.data.to));
        }
        // "6:30 pm" after a book is a chapter and verse ("John 6:30 pm"), but not after a first
        // name that is one too ("Phil 6:30 pm").
        let book = matches!(
            self.book_before(i),
            Some(Book::Name | Book::Abbreviation { .. })
        );
        if (glued || !book) && self.is_end(end) {
            return Match::new(end, spoken);
        }
        None
    }

    /// A range of times from one of `Data::time_names`: "noon-2 p.m.", "midi-14h".
    fn time_name_range(&self, i: usize) -> Option<Match> {
        let letters = self.chars[i..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .count();
        if self.data.time_names.is_empty()
            || !self.char(i + letters).is_some_and(|c| HYPHENS.contains(&c))
        {
            return None;
        }
        let (end, name) = self.time_name(i)?;
        let (to_end, to) = self.range_end_time(end + 1)?;
        if !self.is_end(to_end) {
            return None;
        }
        Match::new(to_end, format!("{name} {} {to}", self.data.to))
    }

    /// Past the period of the unit `symbol` that ends at `end` when it is one of
    /// `Data::abbreviated_units` and no sentence ends there ("5 min. then", "3 Std. gewartet"), else
    /// `end` ("3 km. il est fatigué").
    fn past_period(&self, symbol: &str, end: usize) -> usize {
        let inside = self.char(end) == Some('.')
            && self.char(end + 1).is_some_and(is_space)
            && self.char(end + 2).is_some_and(char::is_lowercase)
            && self.data.abbreviated_units.contains(&symbol);
        end + usize::from(inside)
    }

    /// Whether a unit written `symbol` after the number at `i` ends at `end`: at the end of a
    /// word; when it is also a common word of the language, only after another unit ("6 ft 2 in",
    /// "5 ft. 11 in."), as "3 in the box" or "the goalie let 4 in." are no inches, or for a unit of
    /// time not before a number (the Dutch "90 min", not "5 min 3").
    fn unit_ends(&self, symbol: &str, i: usize, end: usize) -> bool {
        let time = DURATIONS.iter().any(|symbols| symbols.contains(&symbol))
            && !(self.char(end).is_some_and(is_space) && self.digit(end + 1));
        self.is_end(end)
            && (!self.common_word(symbol)
                || time
                || self.data.unit(&self.previous_word(i)).is_some())
    }

    /// "12:30", "12h30", "12.30 Uhr", and a chapter and verse after a name: "Jean 3:16".
    fn time_or_reference(&self, i: usize) -> Option<Match> {
        let hours = self.digits_at(i);
        if hours.len() > 3 {
            return None;
        }
        let j = i + hours.len();
        if self.char(j) == Some(':') && self.digit(j + 1) {
            let minutes = self.digits_at(j + 1);
            let end = j + 1 + minutes.len();
            let previous = self.previous_word(i);
            let book = self.book_before(i);
            // "Eph 07:30" is a time: no chapter starts with a zero after an abbreviation.
            let zero = book != Some(Book::Name) && !self.period_before(i) && hours.starts_with('0');
            // "(Mark 4:20)": a first name that opens a bracket or follows a semicolon names its
            // book even where first names come before times.
            let cited = book == Some(Book::FirstName)
                && self.cited(i)
                && minutes != "00"
                && !self.time_marker(end);
            if (cited || self.chapter_after(&previous, book, &hours, &minutes, end)) && !zero {
                return self.reference(i, true, false);
            }
            if self.char(end) == Some(':') {
                return self.seconds_time(i, &hours, &minutes, end);
            }
            return self.clock(i, &hours, &minutes, end, false);
        }
        // "Jean 3.16" and "Joh 3,16", where the period or comma is no decimal point.
        if (self.data.decimal != '.' || self.data.decimal_comma)
            && self.digit(j + 1)
            && let Some(book) = self.book_before(i)
            && (book == Book::Name || !hours.starts_with('0'))
        {
            // "Dan 10.7" where the period is no decimal point and a verse, not a date, follows a
            // comma: no first name comes before a chapter and verse with a period otherwise.
            let minutes = self.digits_at(j + 1);
            let first_name = book == Book::FirstName
                && self.data.decimal != '.'
                && !self.data.comma_verses
                && minutes.len() <= 2
                && minutes != "00"
                && !self.time_marker(j + 1 + minutes.len());
            match self.char(j) {
                Some('.')
                    if (first_name || matches!(book, Book::Name | Book::Abbreviation { .. }))
                        && (book == Book::Name
                            || self.period_before(i)
                            || !self.dotted_number(j + 1))
                        && !(self.data.decimal_comma
                            && self.digit_count(j + 1) == 3
                            && self.sure_point_group(j)) =>
                {
                    return self.reference(i, true, false);
                }
                Some(',') if book != Book::FirstName => {
                    // Where "3,16" is also a decimal ("Yoh 3,16"), only more chapters or verses
                    // make it a reference.
                    let distinct =
                        book == Book::Abbreviation { distinct: true } && !self.data.decimal_comma;
                    if let Some(m) = self.reference(i, distinct, book == Book::Name) {
                        return Some(m);
                    }
                }
                _ => {}
            }
        }
        // "Jean 3: 16", "Jean 5. 18)": a space at the separator after a book, before no time
        // ("Rom. 5: 00").
        if let Some((separator, verse, true)) = self.verse_separator(j)
            && let Some(book) = self.book_before(i).filter(|b| *b != Book::FirstName)
            && (book == Book::Name || !hours.starts_with('0'))
            && let minutes = self.digits_at(verse)
            && let end = verse + minutes.len()
            && minutes != "00"
            && !self.time_marker(end)
            && (book == Book::Name
                || self.period_before(i)
                || !(hours.starts_with('0') || (separator == '.' && self.dotted_number(verse))))
            && (separator != ':'
                || self.chapter_after(&self.previous_word(i), Some(book), &hours, &minutes, end))
            && let Some(m) = self.reference(i, false, book == Book::Name)
        {
            return Some(m);
        }
        if self.data.hours_word && hours.len() <= 2 {
            let h = self.skip_space(j);
            if self.char(h) == Some('h') {
                let minutes_start = self.skip_space(h + 1);
                let minutes = self.digits_at(minutes_start);
                if minutes.len() == 2 {
                    return self.clock(i, &hours, &minutes, minutes_start + 2, true);
                }
                if minutes.is_empty() {
                    return self.clock(i, &hours, "00", h + 1, true);
                }
            }
        }
        let hour_word = self.data.hour_word_after;
        if !hour_word.is_empty() && self.char(j) == Some('.') {
            let minutes = self.digits_at(j + 1);
            if minutes.len() == 2 && self.next_word(j + 3) == hour_word {
                return self.clock(i, &hours, &minutes, j + 3, false);
            }
        }
        None
    }

    /// Whether a decimal at `i` follows a book or the start of its name ("Yohana 3,16", "Yoh
    /// 3,16"), where it may be a chapter and verse, and no unit, currency or percent sign follows.
    fn decimal_after_book(&self, i: usize) -> bool {
        let Some(number) = self.parse_number(i).filter(|n| n.fraction.is_some()) else {
            return false;
        };
        let previous = self.previous_word(i);
        let book = self.book_before(i).is_some()
            || (previous.starts_with(char::is_uppercase)
                && previous.chars().count() >= 3
                && starts_name(&previous, self.data.books));
        book && !self.measure_after(number.end)
    }

    /// Whether "6:30", its minutes ending at `end`, is a chapter and verse after the word
    /// `previous` that names `book`: after a capitalized word that is no time word, a book's name,
    /// an abbreviation, a first name or the start of a name before minutes that are not "00" and no
    /// time marker ("Phil 6:30 pm", "Kla. 10:00", "Yoh 10:30 asubuhi"), or any capitalized word
    /// before numbers that are no time.
    fn chapter_after(
        &self,
        previous: &str,
        book: Option<Book>,
        hours: &str,
        minutes: &str,
        end: usize,
    ) -> bool {
        !self.data.books.is_empty()
            && previous.chars().next().is_some_and(char::is_uppercase)
            && !self.lang.is_time_word(previous)
            && (match book {
                Some(Book::FirstName) if self.data.first_names_before_times => false,
                Some(Book::FirstName | Book::Start | Book::Abbreviation { .. }) => {
                    minutes != "00" && !self.time_marker(end)
                }
                book => book.is_some(),
            } || self.verse_like(hours, minutes, end))
    }

    /// Whether a period comes before position `i`, past spaces: the book before it is written
    /// with its period ("Rom. 8:01").
    fn period_before(&self, i: usize) -> bool {
        let mut j = i;
        while j > 0 && self.chars[j - 1].is_whitespace() {
            j -= 1;
        }
        j > 0 && self.chars[j - 1] == '.'
    }

    /// Whether the digits at `i`, after a period, are no verse after a book written without one
    /// that is no name: "0" in "Gen 2.0" (a version), more than three digits, or three that are
    /// more than the 176 verses of the longest chapter or before a measure ("Gen 2.500" is a
    /// number, "Ps 119.105" a verse).
    fn dotted_number(&self, i: usize) -> bool {
        let digits = self.digits_at(i);
        digits.starts_with('0')
            || digits.len() > 3
            || (digits.len() == 3
                && (digits.parse::<u64>().is_ok_and(|v| v > 176)
                    || self.measure_after(i + digits.len())))
    }

    /// Whether the word before position `i` cites a book, as in a list of references: after a
    /// bracket ("(Mark 4:20)"), or in brackets after a word of `Data::citing_words` ("(cf. Mark
    /// 4:20)", "(Saint Luke 8:14)") or after a reference and a semicolon or a comma ("(Jean 5:18;
    /// John 5:24)", "(Romains 3:23, Mathieu 5:13)").
    fn cited(&self, i: usize) -> bool {
        let mut j = i;
        while j > 0 && self.chars[j - 1].is_whitespace() {
            j -= 1;
        }
        while j > 0 && self.chars[j - 1].is_alphabetic() {
            j -= 1;
        }
        let previous = self.previous_word(j).to_lowercase();
        if self.data.citing_words.contains(&previous.as_str()) {
            return self.in_brackets(j);
        }
        while j > 0 && self.chars[j - 1].is_whitespace() {
            j -= 1;
        }
        let Some(&c) = j.checked_sub(1).and_then(|k| self.chars.get(k)) else {
            return false;
        };
        let mut k = j - 1;
        while k > 0 && self.chars[k - 1].is_whitespace() {
            k -= 1;
        }
        let after_reference = self.after_reference(k);
        match c {
            '(' | '[' => true,
            ';' | ',' => after_reference && self.in_brackets(j - 1),
            _ => false,
        }
    }

    /// Whether a book, its chapter and its verses end at `k` ("Romains 3:23", "Matt.24:36", "Jean
    /// 1:1-14"), not a number alone ("Salle 3", "10:30").
    fn after_reference(&self, k: usize) -> bool {
        let mut j = k;
        let digits = |j: &mut usize| {
            let end = *j;
            while *j > 0 && self.chars[*j - 1].is_ascii_digit() {
                *j -= 1;
            }
            *j < end
        };
        if !digits(&mut j) {
            return false;
        }
        if j > 0 && HYPHENS.contains(&self.chars[j - 1]) {
            j -= 1;
            if !digits(&mut j) {
                return false;
            }
        }
        if j == 0 || !matches!(self.chars[j - 1], ':' | '.' | ',') {
            return false;
        }
        j -= 1;
        if !digits(&mut j) {
            return false;
        }
        while j > 0 && (self.chars[j - 1].is_whitespace() || self.chars[j - 1] == '.') {
            j -= 1;
        }
        j > 0 && self.chars[j - 1].is_alphabetic()
    }

    /// Whether position `i` is inside brackets opened earlier on its line.
    fn in_brackets(&self, i: usize) -> bool {
        self.chars[..i]
            .iter()
            .rev()
            .take_while(|c| **c != '\n')
            .find(|c| matches!(c, '(' | '[' | ')' | ']'))
            .is_some_and(|c| matches!(c, '(' | '['))
    }

    /// Whether `word`, which names a book as `book`, is also a name or a common word ("Dan",
    /// "Mal"), which an article before it makes ("le Mal 10:30").
    fn word_book(&self, book: Book, word: &str) -> bool {
        book == Book::FirstName
            || (matches!(book, Book::Abbreviation { .. }) && self.common_word(word))
    }

    /// Whether an article of `Data::articles` comes before the word at `i` ("le Mal").
    fn after_article(&self, i: usize) -> bool {
        let mut j = i;
        while j > 0 && self.chars[j - 1].is_whitespace() {
            j -= 1;
        }
        if j == i || j == 0 || !self.chars[j - 1].is_alphabetic() {
            return false;
        }
        let article = self.previous_word(i).to_lowercase();
        self.data.articles.contains(&article.as_str())
    }

    /// Whether "3:5", "119:105" or "12:10-12" after a name can only be a chapter and verse: no
    /// clock time, or a range whose end is no time.
    fn verse_like(&self, chapter: &str, verse: &str, end: usize) -> bool {
        let clock = chapter.parse::<u64>().is_ok_and(|h| h <= 24)
            && verse.len() == 2
            && verse.parse::<u64>().is_ok_and(|m| m <= 59);
        if !clock {
            return true;
        }
        if !self.char(end).is_some_and(|c| HYPHENS.contains(&c)) || !self.digit(end + 1) {
            return false;
        }
        let last = end + 1 + self.digits_at(end + 1).len();
        !matches!(self.char(last), Some(':' | 'h'))
    }

    /// How the word before position `i` names a book, past spaces and a period; after an
    /// apostrophe only as its name ("d’Actes 2.38", not "l'Est. 3,5").
    fn book_before(&self, i: usize) -> Option<Book> {
        let mut j = i;
        while j > 0 && self.chars[j - 1].is_whitespace() {
            j -= 1;
        }
        let period = j > 0 && self.chars[j - 1] == '.';
        let word = self.previous_word(i);
        let start = j - usize::from(period) - word.chars().count();
        let elided = start > 0 && matches!(self.chars[start - 1], '\'' | '’');
        self.book(&word, period).filter(|book| {
            *book == Book::Name
                || !(elided
                    || (!period && self.word_book(*book, &word) && self.after_article(start)))
        })
    }

    /// How `word`, with a `period` after it, names a book; never an abbreviated weekday or month
    /// ("Mo. 10:30", "Mar. 10:30", "Jue 10:30"), unless a number comes before it ("1 Sam. 15:22",
    /// see `numbered_book`).
    fn book(&self, word: &str, period: bool) -> Option<Book> {
        let book = self.book_kind(word, period)?;
        let date = Self::short(word, self.data.short_weekdays)
            || Self::short(word, self.data.short_months);
        (!date).then_some(book)
    }

    /// Whether `word` is one of the abbreviated weekdays or months `shorts`, in any case.
    fn short(word: &str, shorts: &[(&str, &str)]) -> bool {
        let lower = || word.chars().flat_map(char::to_lowercase);
        shorts
            .iter()
            .any(|(short, _)| short.chars().flat_map(char::to_lowercase).eq(lower()))
    }

    /// How `word`, with a `period` after it, names a book, whatever else it may be.
    fn book_kind(&self, word: &str, period: bool) -> Option<Book> {
        let book = if self.data.book_first_names.contains(&word) {
            if period {
                Book::Abbreviation { distinct: false }
            } else {
                Book::FirstName
            }
        } else if self.data.books.contains(&word) {
            return Some(Book::Name);
        } else if self.data.book_abbreviations.iter().any(|(a, _)| *a == word)
            || (period && self.book_abbreviation_with_period(word).is_some())
        {
            let common = case::common_words(self.data)
                .is_some_and(|words| words.contains_key(&word.to_lowercase()));
            let distinct =
                !common && (word.chars().count() >= 3 || !word.chars().any(case::is_vowel));
            Book::Abbreviation { distinct }
        } else if period
            && word.chars().next().is_some_and(char::is_uppercase)
            && starts_name(word, self.data.books)
        {
            Book::Start
        } else {
            return None;
        };
        Some(book)
    }

    /// The name of the book of an abbreviation of `Data::book_abbreviations` written with its
    /// period, `word` without it ("Phil" for "Phil.").
    fn book_abbreviation_with_period(&self, word: &str) -> Option<&'static str> {
        let mut abbreviations = self.data.book_abbreviations.iter();
        abbreviations
            .find(|(a, _)| a.strip_suffix('.') == Some(word))
            .map(|(_, name)| *name)
    }

    /// The name of the book that `word`, which names it as `book`, abbreviates: from
    /// `Data::book_abbreviations`, or the one book, in its spellings, whose name it starts
    /// ("Rom." is "Romains", "Apoc." is "Apocalypse"); `None` for a name.
    fn book_name(&self, word: &str, book: Book) -> Option<&'static str> {
        if book != Book::Start {
            let mut abbreviations = self.data.book_abbreviations.iter();
            return abbreviations
                .find(|(a, _)| *a == word)
                .map(|(_, name)| *name)
                .or_else(|| self.book_abbreviation_with_period(word));
        }
        let plain = |name: &str| case::unaccented(name).collect::<String>();
        let start = plain(word);
        let mut names = self
            .data
            .books
            .iter()
            .filter(|name| plain(name).starts_with(&start));
        let first = names.next()?;
        let spelled = plain(first);
        names
            .all(|name| {
                let other = plain(name);
                other.starts_with(&spelled) || spelled.starts_with(&other)
            })
            .then_some(*first)
    }

    /// An abbreviated book and its chapter and verse, read with the book's name: "Rom. 8:28" is
    /// "Romains huit, vingt-huit", "Jn 3:16" is "Jean trois, seize", and "Jn.5.24" with its period
    /// is "Jean cinq, vingt-quatre" in a language with a decimal comma. Without a chapter and verse
    /// the abbreviation stays as written ("Rev.", "Mt. Everest"), and so does a first name without
    /// a period ("Phil 4:13", but "Phil. 4:13" is "Philippians four, thirteen"). A book's name
    /// keeps its period, which may end a sentence ("Voir Tite. 3:16"), unless it opens a bracket
    /// ("(Tite. 3:16)" is "(Tite trois, seize)").
    fn book_reference(&self, i: usize) -> Option<Match> {
        if !self.chars[i].is_uppercase() {
            return None;
        }
        let letters = self.chars[i..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .count();
        let after = i + letters;
        let period = self.char(after) == Some('.');
        // "Lc,17,28-37": a comma glued to the book.
        let comma = !period && self.char(after) == Some(',') && self.digit(after + 1);
        let mut start = after + usize::from(period || comma);
        // "Romains7:1": the chapter glued to the book.
        let joined = self.digit(after);
        let glued = (period || comma || joined) && self.digit(start);
        if !glued {
            if !self.char(start).is_some_and(is_space) || !self.digit(start + 1) {
                return None;
            }
            start += 1;
        }
        let word: String = self.chars[i..after].iter().collect();
        let book = self.book(&word, period)?;
        if book == Book::FirstName
            || (joined && !matches!(book, Book::Name | Book::Abbreviation { distinct: true }))
            || (!period && self.word_book(book, &word) && self.after_article(i))
        {
            return None;
        }
        // "(Tite. 3:16)": no sentence ends at the period of a name that opens a bracket.
        let opens = i > 0 && matches!(self.chars[i - 1], '(' | '[');
        let name = match self.book_name(&word, book) {
            Some(name) => name.to_string(),
            None if book == Book::Name && ((period && opens) || joined) => word.clone(),
            None => return None,
        };
        let hours = self.digits_at(start);
        let j = start + hours.len();
        if hours.len() > 3 || (book != Book::Name && !period && hours.starts_with('0')) {
            return None;
        }
        let (separator, verse, spaced) = self.verse_separator(j)?;
        let comma = self.data.decimal != '.' || self.data.decimal_comma;
        let reference = match separator {
            ':' => {
                let minutes = self.digits_at(verse);
                let end = verse + minutes.len();
                if !self.chapter_after(&word, Some(book), &hours, &minutes, end) {
                    return None;
                }
                self.reference(start, true, false)?
            }
            '.' if comma
                && !(!spaced
                    && self.data.decimal_comma
                    && self.digit_count(j + 1) == 3
                    && self.sure_point_group(j)) =>
            {
                let minutes = self.digits_at(verse);
                let end = verse + minutes.len();
                if minutes == "00"
                    || self.time_marker(end)
                    || (!period && self.dotted_number(verse))
                {
                    return None;
                }
                self.reference(start, true, false)?
            }
            ',' if comma => {
                let distinct =
                    book == Book::Abbreviation { distinct: true } && !self.data.decimal_comma;
                self.reference(start, distinct, false)?
            }
            _ => return None,
        };
        let gap = if glued { ' ' } else { self.chars[start - 1] };
        Match::new(reference.end, format!("{name}{gap}{}", reference.spoken))
    }

    /// A book numbered before its name, 1 to 3 or I to III, with its chapter and verse: "1 Jean
    /// 5:18", "1Jn 5.18", "I Jean 5:18", "1 Tim 3:16", and in German "1. Kor 13,4" and "5. Mose
    /// 6,4"; or a verse alone after a book of one chapter ("3 John 4"), or a chapter alone ("II
    /// Tim. 3"). Otherwise ("3 Kings 2 days", "zum 1. Mal 3 Tage", "1 Mar 10:30") it is a number.
    /// A book written as an abbreviated weekday or month ("Sam.", "Mo.") is one only with a number
    /// of its parts and before no time (see `clock_after_date`).
    fn numbered_book(&self, i: usize) -> Option<Match> {
        let roman = self.chars[i] == 'I';
        let numeral = if roman {
            self.chars[i..].iter().take_while(|c| **c == 'I').count()
        } else {
            self.digits_at(i).len()
        };
        let number = if roman {
            numeral as u64
        } else {
            self.digits_at(i).parse().ok()?
        };
        let mut j = i + numeral;
        if !(1..=5).contains(&number) || (roman && number > 3) || (!roman && numeral != 1) {
            return None;
        }
        if !roman && self.char(j) == Some('.') && !self.data.ordinal_period_nouns.is_empty() {
            j += 1;
        }
        if self.char(j).is_some_and(is_space) {
            j += 1;
        } else if roman || j > i + numeral {
            return None;
        }
        let letters = self.chars[j..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .count();
        let book: String = self.chars[j..j + letters].iter().collect();
        let after = j + letters;
        let period = self.char(after) == Some('.');
        let space = after + usize::from(period);
        let numbered_only = self
            .data
            .numbered_book_abbreviations
            .iter()
            .find(|(a, _)| *a == book)
            .map(|(_, name)| *name);
        let kind = match self.book_kind(&book, period) {
            Some(kind) => kind,
            None if numbered_only.is_some() => Book::Abbreviation { distinct: false },
            None => return None,
        };
        // "II Cor.5:10" and "I Pierre1:3": the chapter glued to the period or the name.
        let glued = (period || kind == Book::Name) && self.digit(space);
        if !glued && (!self.char(space).is_some_and(is_space) || !self.digit(space + 1)) {
            return None;
        }
        let start = if glued { space } else { space + 1 };
        let name = self.book_name(&book, kind).or(numbered_only);
        let full = name.unwrap_or(&book);
        let parts = self.data.numbered_books.iter().find(|(b, _)| *b == full);
        let numbered = parts.is_some_and(|(_, parts)| number <= *parts);
        if (number > 3 && !numbered)
            || (Self::short(&book, self.data.short_months)
                && (!numbered || self.clock_after_date(i, start, true)))
            || (Self::short(&book, self.data.short_weekdays)
                && (!numbered || self.clock_after_date(i, start, false)))
        {
            return None;
        }
        let one_chapter = number >= 2 && self.data.one_chapter_books.contains(&book.as_str());
        // "I John 3" in English may be the pronoun.
        let pronoun = roman && number == 1 && self.data.capitalized.contains(&"i");
        let reference = match self.reference(start, true, false) {
            Some(reference) => reference,
            None if (numbered && !pronoun) || one_chapter => self.lone_verse(start)?,
            None => return None,
        };
        let mut spoken = self.lang.numbered_book(number, full)?;
        if glued {
            spoken.push(' ');
        } else {
            let gap = if name.is_some() { space } else { after };
            spoken.extend(&self.chars[gap..space + 1]);
        }
        spoken.push_str(&reference.spoken);
        Match::new(reference.end, spoken)
    }

    /// Whether the numbers at `start`, after a number at `i` and a book written as an abbreviated
    /// weekday or `month`, are a clock time: with "00" minutes or a time marker ("1 Sam. 10:00").
    /// After a month, which may follow its day, also when a word comes before and they can be a
    /// time ("le 2 Mar. 10:30", "On 2 Mar. 10:30"); at the start of a text or a clause they are a
    /// chapter and verse. No weekday follows its day ("Lisez 1 Sam. 15:22"), but where verses
    /// follow a comma, a clock time with a colon after one is a time ("jeden 1. Mo. 19:30").
    fn clock_after_date(&self, i: usize, start: usize, month: bool) -> bool {
        let hours = self.digits_at(start);
        let j = start + hours.len();
        if !matches!(self.char(j), Some(':' | '.')) || !self.digit(j + 1) {
            return false;
        }
        let minutes = self.digits_at(j + 1);
        let end = j + 1 + minutes.len();
        if minutes == "00" || self.time_marker(end) {
            return true;
        }
        let clock = !self.verse_like(&hours, &minutes, end);
        if !month {
            return self.data.comma_verses && self.char(j) == Some(':') && clock;
        }
        let after_word = self.chars[..i]
            .iter()
            .rev()
            .find(|c| !c.is_whitespace())
            .is_some_and(|c| c.is_alphanumeric());
        after_word && clock
    }

    /// A verse alone after a book of one chapter, or a chapter alone: "4" in "3 John 4", "5-8" in
    /// "3 John 5-8", "3" in "II Tim. 3"; at the end of the text or before punctuation, not before a
    /// word ("2 John 3 times").
    fn lone_verse(&self, i: usize) -> Option<Match> {
        let (mut end, verse) = self.verse(i)?;
        let mut spoken = self.lang.cardinal(&verse)?;
        if self.char(end).is_some_and(|c| HYPHENS.contains(&c))
            && self.digit(end + 1)
            && !self.data.to.is_empty()
        {
            let (to_end, to) = self.verse(end + 1)?;
            spoken = format!("{spoken} {} {}", self.data.to, self.lang.cardinal(&to)?);
            end = to_end;
        }
        if !self.is_end(end) || self.char(end).is_some_and(char::is_whitespace) {
            return None;
        }
        Match::new(end, spoken)
    }

    /// Whether a word of `Data::time_markers` follows the time that ends at `end` ("6:30 pm").
    fn time_marker(&self, end: usize) -> bool {
        let after = self.skip_space(end);
        self.data.time_markers.iter().any(|marker| {
            let len = marker.chars().count();
            after + len <= self.chars.len()
                && self.chars[after..after + len]
                    .iter()
                    .flat_map(|c| c.to_lowercase())
                    .eq(marker.chars())
                && (marker.ends_with('.') || self.is_end(after + len))
        })
    }

    /// A chapter and verse after a book, at `i`: "3:16", "3.16" or "3,16", read "trois, seize".
    /// It goes on with verse ranges ("3:16-18", "1:6-2:10"), lists of verses ("8:28, 31, 35", and
    /// "8,28.31" after a comma), and more chapters after a semicolon or a comma ("5:18; 6:10",
    /// "3:16, 4:1"). The letter of a part of a verse is not read ("3:16a" is "trois, seize").
    ///
    /// "3,16" is also a decimal number, so with a comma it is a chapter and verse only when `sure`
    /// (after a numbered book or an abbreviation that is no word, "Joh 3,16"), when another
    /// chapter follows ("Johannes 3,16; 4,1"), or when more verses of the chapter follow ("Röm
    /// 8,28.31", "Actes 3,19-21"), or of another chapter after a book that is not a `name`, which
    /// may be a first name ("Röm 1,7-2,3", but not "Lukas 1,7-2,3"): "Markus 2,3" and "Hi 3,5"
    /// stay numbers. Before a percent sign, a currency, a unit or a scale ("Lukas
    /// 1,85 m") it is never one.
    ///
    /// With a space at its separator ("5: 7", "1 :9", "5. 18", "1, 9"), it is one only before the
    /// end of the text or punctuation, not before a word ("Jean 5. 18 hommes" may end a sentence),
    /// unless the separator is a colon and it is `sure` (see `closed`).
    fn reference(&self, i: usize, sure: bool, name: bool) -> Option<Match> {
        let (separator, verse, spaced) = self.verse_separator(i + self.digits_at(i).len())?;
        let comma = self.data.decimal != '.' || self.data.decimal_comma;
        if separator != ':' && (!comma || !matches!(separator, '.' | ',')) {
            return None;
        }
        let (verse_end, _) = self.verse(verse)?;
        if self.measure_after(verse_end) {
            return None;
        }
        let list = if separator == ',' { '.' } else { ',' };
        let (mut end, mut spoken, verses, across) = self.chapter_verse(i, separator, list)?;
        let mut chapters = false;
        loop {
            let mut gap = end;
            while self.char(gap).is_some_and(is_space) {
                gap += 1;
            }
            let and = self.data.verse_and;
            let joined = matches!(self.char(gap), Some(c) if c == ';' || (c == ',' && list == ','));
            let word = !and.is_empty()
                && gap > end
                && self.starts_with(gap, and)
                && self.char(gap + and.chars().count()).is_some_and(is_space);
            let next = if word {
                self.skip_space(gap + and.chars().count())
            } else {
                self.skip_space(gap + 1)
            };
            let Some((more_separator, verse, more_spaced)) = self
                .digit(next)
                .then(|| self.verse_separator(next + self.digits_at(next).len()))
                .flatten()
            else {
                break;
            };
            // "na 10:00" after a reference is a time: no verse starts with a zero.
            if !(joined || (word && self.char(verse) != Some('0'))) || more_separator != separator {
                break;
            }
            let Some((more_end, more, more_verses, _)) = self.chapter_verse(next, separator, list)
            else {
                break;
            };
            if more_spaced
                && !(separator == ':' && sure)
                && !self.closed(more_end, separator, more_verses)
            {
                break;
            }
            spoken.extend(&self.chars[end..next]);
            if !self.chars[next - 1].is_whitespace() {
                spoken.push(' ');
            }
            spoken.push_str(&more);
            end = more_end;
            chapters = true;
        }
        let evidence = sure || chapters || (verses && !(name && across));
        if (separator == ',' && !evidence)
            || !self.is_end(end)
            || (end != verse_end && self.measure_after(end))
            || (spaced && !(separator == ':' && sure) && !self.closed(end, separator, verses))
        {
            return None;
        }
        Match::new(end, spoken)
    }

    /// The separator of a chapter and its verse after the chapter that ends at `j`, where the
    /// verse starts, and whether a space comes at it: "3:16", or "5: 7", "1 :9" (a space before a
    /// colon, as in French typography), "5. 18" and "1, 9" as some books write them.
    fn verse_separator(&self, j: usize) -> Option<(char, usize, bool)> {
        let at = if self.char(j).is_some_and(is_space) && self.char(j + 1) == Some(':') {
            j + 1
        } else {
            j
        };
        let separator = self.char(at).filter(|c| matches!(c, ':' | '.' | ','))?;
        let verse = self.skip_space(at + 1);
        self.digit(verse)
            .then_some((separator, verse, verse > j + 1))
    }

    /// Whether the end of the text or punctuation that opens nothing comes at `end`, past a space
    /// ("5: 7)", "1, 9 ;"), and no word; after a `separator` that is a period and a single verse,
    /// only a closing bracket or quote, a semicolon, a comma, a colon or "&" ("5. 18)", "6. 37 &
    /// 44"), as "Jean 5. 18." may be two sentences, but anything after `verses` ("11. 25-26").
    fn closed(&self, end: usize, separator: char, verses: bool) -> bool {
        let next = self.char(self.skip_space(end));
        if separator == '.' && !verses {
            return next.is_some_and(|c| {
                matches!(c, ')' | ']' | '}' | ';' | ',' | ':' | '&' | '»' | '”' | '"')
            });
        }
        next.is_none_or(|c| !c.is_alphanumeric() && !c.is_whitespace() && !OPENERS.contains(&c))
    }

    /// Whether a percent sign, a currency, a unit or a scale follows position `end`.
    fn measure_after(&self, end: usize) -> bool {
        let after = self.skip_space(end);
        if self.char(after) == Some('%') || self.currency_after(after).is_some() {
            return true;
        }
        let letters = self.chars[after..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .count();
        if after == end || letters == 0 || !self.is_end(after + letters) {
            return false;
        }
        let data = self.data;
        let initial = self.chars[after].to_lowercase().next();
        let is = |len: usize, word: &str| {
            word.chars().next().and_then(|c| c.to_lowercase().next()) == initial
                && after + len <= self.chars.len()
                && self.chars[after..after + len]
                    .iter()
                    .flat_map(|c| c.to_lowercase())
                    .eq(word.chars().flat_map(char::to_lowercase))
        };
        let first = |w: &&str| w.split(' ').next().is_some_and(|f| is(letters, f));
        let unit = |(symbol, words): &(&str, [&str; 2])| {
            (first(symbol) && !self.common_word(symbol)) || words.iter().any(first)
        };
        (!data.percent.is_empty() && is(data.percent.chars().count(), data.percent))
            || data.units.iter().any(unit)
            || data.currencies.iter().flatten().any(first)
            || data.scales.iter().any(first)
    }

    /// One chapter with its verses, at `i`, whether it has more than one verse ("3,19-21", not
    /// "12,50-15", which is a range of decimals), and whether they run into another chapter
    /// ("1,7-2,3").
    fn chapter_verse(
        &self,
        i: usize,
        separator: char,
        list: char,
    ) -> Option<(usize, String, bool, bool)> {
        let chapter = self.digits_at(i);
        let (_, start, _) = self.verse_separator(i + chapter.len())?;
        let (mut end, verse) = self.verse(start)?;
        let mut spoken = format!(
            "{}, {}",
            self.lang.cardinal(&chapter)?,
            self.lang.cardinal(&verse)?
        );
        let mut last: u64 = verse.parse().ok()?;
        let mut more = false;
        loop {
            // "20:7-11", and "20:7- 11" with a space after the hyphen.
            let to_start = self.skip_space(end + 1);
            if self.char(end).is_some_and(|c| HYPHENS.contains(&c)) && self.digit(to_start) {
                let (to_end, to) = self.verse(to_start)?;
                let to_word = (!self.data.to.is_empty()).then_some(self.data.to)?;
                if let Some((s, verse, spaced)) = self.verse_separator(to_end)
                    && s == separator
                    && (!spaced || s == ':')
                {
                    let (verse_end, verse) = self.verse(verse)?;
                    spoken = format!(
                        "{spoken} {to_word} {}, {}",
                        self.lang.cardinal(&to)?,
                        self.lang.cardinal(&verse)?
                    );
                    return Some((verse_end, spoken, true, true));
                }
                spoken = format!("{spoken} {to_word} {}", self.lang.cardinal(&to)?);
                let to: u64 = to.parse().ok()?;
                more |= to > last;
                last = to;
                end = to_end;
                continue;
            }
            // "8,28.31", but not "8,28. 30 Leute" across a sentence end.
            let next = if list == '.' {
                end + 1
            } else {
                self.skip_space(end + 1)
            };
            if self.char(end) != Some(list) || !self.digit(next) {
                break;
            }
            let Some((item_end, item)) = self.verse(next) else {
                break;
            };
            let Ok(value) = item.parse::<u64>() else {
                break;
            };
            if value <= last || self.char(item_end) == Some(separator) {
                break;
            }
            let Some(word) = self.lang.cardinal(&item) else {
                break;
            };
            spoken.push_str(", ");
            spoken.push_str(&word);
            last = value;
            end = item_end;
            more = true;
        }
        Some((end, spoken, more, false))
    }

    /// A verse at `i` and where it ends, past the letter of a part of it ("16a").
    fn verse(&self, i: usize) -> Option<(usize, String)> {
        let verse = self.digits_at(i);
        if verse.is_empty() {
            return None;
        }
        let end = i + verse.len();
        let part = self.char(end).is_some_and(|c| matches!(c, 'a' | 'b' | 'c'))
            && !self.char(end + 1).is_some_and(char::is_alphanumeric);
        Some((end + usize::from(part), verse))
    }

    /// The time at `i`, whose hours and minutes end at `end`.
    fn clock(
        &self,
        i: usize,
        hours: &str,
        minutes: &str,
        end: usize,
        hours_word: bool,
    ) -> Option<Match> {
        let h: u64 = hours.parse().ok()?;
        let m: u64 = minutes.parse().ok()?;
        if h > 24 || minutes.len() != 2 || m > 59 {
            return None;
        }
        // "17:00 h", where "h" is the word of the hour ("a las 17:00 h").
        let h_after = self.data.hours_word
            && !hours_word
            && self.next_word(end) == "h"
            && self.is_end(end + 2);
        let end = end + if h_after { 2 } else { 0 };
        let starts = self.clock_list(i, end);
        let index = starts.iter().position(|&start| start == i).unwrap_or(0);
        let times: Vec<ClockTime> = starts
            .iter()
            .map(|&start| {
                let digits = self.digits_at(start);
                let time_end = if start == i {
                    end
                } else {
                    self.clock_at(start).unwrap_or(start)
                };
                ClockTime {
                    hours: digits.parse().unwrap_or(0),
                    padded: digits.len() == 2 && digits.starts_with('0'),
                    after: self.two_words(time_end),
                }
            })
            .collect();
        let clock = Clock {
            minutes: m,
            hours_word: hours_word || h_after,
            previous: &self.previous_word(i),
            first_previous: &self.previous_word(starts[0]),
            times: &times,
            index,
        };
        let (mut spoken, taken) = self.lang.clock_time(&clock)?;
        let mut end = end + taken;
        let hour_word = self.data.hour_word_after;
        if !hour_word.is_empty() && self.next_word(end) == hour_word {
            end += 1 + hour_word.chars().count();
        }
        // "10:30 heures" is "dix heures trente", the word of the hour said once.
        let next: String = if self.char(end).is_some_and(is_space) {
            self.chars[end + 1..]
                .iter()
                .take_while(|c| c.is_alphabetic() || matches!(c, '\'' | '’'))
                .flat_map(|c| c.to_lowercase())
                .collect()
        } else {
            String::new()
        };
        let after = end + 1 + next.chars().count();
        if self.data.time_markers.contains(&next.as_str())
            && spoken.split(' ').any(|word| word == next)
            && self.is_end(after)
        {
            end = after;
        }
        // "9:00-17:00", "9h-17h", "10:30-11:30pm", "11:00-noon"
        if !self.range_end.get()
            && self.char(end).is_some_and(|c| HYPHENS.contains(&c))
            && let Some((next_end, next)) = self.range_end_time(end + 1)
        {
            spoken = format!("{spoken} {} {next}", self.data.to);
            end = next_end;
        }
        if !self.is_end(end) {
            return None;
        }
        Match::new(end, spoken)
    }

    /// The end of a clock time at `j` ("9:00", "14h", "12h30").
    fn clock_at(&self, j: usize) -> Option<usize> {
        let hours = self.digit_count(j);
        if !(1..=2).contains(&hours) || (j > 0 && self.digit(j - 1)) {
            return None;
        }
        let k = j + hours;
        let end = match self.char(k) {
            Some(':') if self.digit_count(k + 1) == 2 => k + 3,
            Some('h') if self.data.hours_word => match self.digit_count(k + 1) {
                0 => k + 1,
                2 => k + 3,
                _ => return None,
            },
            _ => return None,
        };
        (!self
            .char(end)
            .is_some_and(|c| c.is_alphanumeric() || c == ':'))
        .then_some(end)
    }

    /// The separators between the times of a range or a list.
    fn clock_separators(&self) -> Vec<String> {
        let mut separators: Vec<String> = ["-", "–", ", ", " - ", " – "].map(String::from).into();
        for word in [self.data.to, self.data.and] {
            if !word.is_empty() {
                separators.push(format!(" {word} "));
                separators.push(format!(", {word} "));
            }
        }
        separators
    }

    /// Past a space and a word at `j` ("usiku" in "3:00 usiku hadi 5:00"), if there is one.
    fn word_at(&self, j: usize) -> Option<usize> {
        let letters = self.chars[(j + 1).min(self.chars.len())..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .count();
        (self.char(j).is_some_and(is_space) && letters > 0).then_some(j + 1 + letters)
    }

    /// The starts of the times of the range or list of times that has the one at `i`, which
    /// ends at `end` ("9:00-17:00", "8:00, 10:00 na 14:00", "3:00 usiku hadi 5:00"), in order. A
    /// word may come before a separator that is a word; no time after a book is one of them.
    fn clock_list(&self, i: usize, end: usize) -> Vec<usize> {
        let separators = self.clock_separators();
        let word = |separator: &String| separator.contains(char::is_alphabetic);
        let mut starts = vec![i];
        let mut last_end = end;
        for _ in 0..8 {
            let next = separators.iter().find_map(|separator| {
                let gaps = [
                    Some(last_end),
                    self.word_at(last_end).filter(|_| word(separator)),
                ];
                gaps.into_iter().flatten().find_map(|gap| {
                    let start = gap + separator.chars().count();
                    (self.starts_with(gap, separator) && self.clock_at(start).is_some())
                        .then_some(start)
                })
            });
            let Some(next) = next else { break };
            starts.push(next);
            last_end = self.clock_at(next).unwrap_or(next);
        }
        for _ in 0..8 {
            let first = starts[0];
            let previous = separators.iter().find_map(|separator| {
                let before = first.checked_sub(separator.chars().count())?;
                if !self.starts_with(before, separator) {
                    return None;
                }
                let mut ends = vec![before];
                let mut k = before;
                while k > 0 && self.chars[k - 1].is_alphabetic() {
                    k -= 1;
                }
                if word(separator) && k < before && k > 0 && is_space(self.chars[k - 1]) {
                    ends.push(k - 1);
                }
                ends.into_iter().find_map(|time_end| {
                    (time_end.saturating_sub(5)..time_end)
                        .find(|&start| self.clock_at(start) == Some(time_end))
                })
            });
            match previous {
                Some(previous) if self.book_before(previous).is_none() => {
                    starts.insert(0, previous);
                }
                _ => break,
            }
        }
        starts
    }

    /// The text at `j` up to the end of its second word.
    fn two_words(&self, j: usize) -> String {
        let mut words = 0;
        let mut text = String::new();
        for (k, &c) in self.chars[j..].iter().enumerate().take(40) {
            if c.is_whitespace() && k > 0 && !self.chars[j + k - 1].is_whitespace() {
                words += 1;
                if words == 2 {
                    break;
                }
            }
            text.push(c);
        }
        text
    }

    /// "1-20", "1965–1970", "10-20 %".
    fn range(&self, i: usize) -> Option<Match> {
        let first = self.digits_at(i);
        let hyphen = i + first.len();
        if !self.char(hyphen).is_some_and(|c| HYPHENS.contains(&c)) {
            return None;
        }
        let second = self.digits_at(hyphen + 1);
        let years = first.len() == 4 && second.len() == 4;
        let short = first.len() <= 3 && second.len() <= 3;
        if second.is_empty()
            || first.starts_with('0')
            || second.starts_with('0')
            || !(years || short)
        {
            return None;
        }
        let (a, b): (u64, u64) = (first.parse().ok()?, second.parse().ok()?);
        if a >= b || (years && !(1000..=2099).contains(&a)) || self.data.to.is_empty() {
            return None;
        }
        let (end, last) = self.quantity(hyphen + 1)?;
        let start = if years {
            self.lang.year(&first)?
        } else {
            self.lang.integer(&first)?
        };
        let spoken = self.lang.range_words(&start, &last, &self.previous_word(i));
        Match::new(end, spoken)
    }

    /// Whether one of `words` ends right before position `i`, past spaces and the punctuation
    /// between a word and a number ("Tél. : 06", "n° 12", "ID: 00123", "C.P. 28001"), in any case.
    fn after_words(&self, i: usize, words: &[&str]) -> bool {
        self.cue_start(i, words, false).is_some()
    }

    /// Where the word of `words` that `after_words` finds before position `i` starts; with
    /// `any_case`, a word written with its capital is also found in lowercase.
    fn cue_start(&self, i: usize, words: &[&str], any_case: bool) -> Option<usize> {
        let mut end = i;
        while end > 0 && (is_space(self.chars[end - 1]) || ".:°º#".contains(self.chars[end - 1]))
        {
            end -= 1;
        }
        words.iter().find_map(|word| {
            let start = end.checked_sub(word.chars().count())?;
            let found = (start == 0 || !self.chars[start - 1].is_alphanumeric())
                && self.chars[start..end]
                    .iter()
                    .zip(word.chars())
                    .all(|(&c, w)| {
                        c == w
                            || c.to_lowercase().eq([w])
                            || (any_case && c.to_lowercase().eq(w.to_lowercase()))
                    });
            found.then_some(start)
        })
    }

    /// The groups of digits at `i` joined by one of `separators`, the same one between all of
    /// them, that separator, and where they end; past `LONGEST_GROUPS` digits it stops, as no
    /// identifier, card or phone number is that long, so that a run of numbers is read in linear
    /// time.
    fn digit_groups(&self, i: usize, separators: &[char]) -> (Vec<String>, Option<char>, usize) {
        let mut groups = vec![self.digits_at(i)];
        let mut j = i + groups[0].len();
        let mut digits = groups[0].len();
        let separator = self
            .char(j)
            .filter(|c| separators.contains(c) && self.digit(j + 1));
        if let Some(separator) = separator {
            while self.char(j) == Some(separator) && self.digit(j + 1) && digits <= LONGEST_GROUPS {
                let group = self.digits_at(j + 1);
                j += 1 + group.len();
                digits += group.len();
                groups.push(group);
            }
        }
        (groups, separator, j)
    }

    /// The postal code of one of the shapes of `Data::postcodes` at `i`, and where it ends.
    fn postcode_at(&self, i: usize) -> Option<(String, usize)> {
        self.data.postcodes.iter().find_map(|shape| {
            let end = i + shape.chars().count();
            let fits = (i..)
                .zip(shape.chars())
                .all(|(j, s)| match (s, self.char(j)) {
                    ('#', Some(c)) => c.is_ascii_digit(),
                    ('A', Some(c)) => c.is_ascii_uppercase(),
                    (s, c) => c == Some(s),
                });
            (fits && self.is_end(end)).then(|| (self.chars[i..end].iter().collect(), end))
        })
    }

    /// A postal code after a word of `Data::postcode_words` ("ZIP 47130", "code postal 75001"), or
    /// in a language without regions at the start of a line or after the comma after a street
    /// ("75001 Paris", "Hauptstr. 5, 10115 Berlin", "1012 AB Amsterdam"; not "Im Jahr 2024, 12345
    /// Menschen"), before a city of capitalized words and short lowercase ones between them
    /// ("Frankfurt am Main") that ends the line and is no currency ("12345 Euro"), and without a
    /// round thousand, which may be a count ("20000 Menschen").
    fn postcode(&self, i: usize) -> Option<Match> {
        let (code, end) = self.postcode_at(i)?;
        let cue = self.after_words(i, self.data.postcode_words);
        if !cue
            && (!self.data.regions.is_empty() || code.ends_with("000") || !self.before_city(i, end))
        {
            return None;
        }
        Match::new(end, self.lang.postcode(&code)?)
    }

    /// Whether the token from `i` to `end` starts a line or follows the comma after a street, and
    /// a city follows it.
    fn before_city(&self, i: usize, end: usize) -> bool {
        let mut start = i;
        while start > 0 && is_space(self.chars[start - 1]) {
            start -= 1;
        }
        let line = start == 0 || self.chars[start - 1] == '\n';
        if !line && !(self.chars[start - 1] == ',' && self.street_before(start - 1)) {
            return false;
        }
        let mut j = end;
        let mut words = 0;
        while self.char(j).is_some_and(is_space) && words < 4 {
            let first = j + 1;
            let mut k = first;
            while self
                .char(k)
                .is_some_and(|c| c.is_alphabetic() || matches!(c, '-' | '\'' | '’'))
            {
                k += 1;
            }
            let word: String = self.chars[first..k].iter().collect();
            let capital = word.starts_with(char::is_uppercase);
            let joining =
                words > 0 && word.chars().count() <= 3 && word.starts_with(char::is_lowercase);
            let currency = self
                .data
                .currencies
                .iter()
                .flat_map(|c| &c[..2])
                .any(|c| c.to_lowercase() == word.to_lowercase());
            if !(capital || joining) || currency {
                return false;
            }
            words += 1;
            j = k;
            if capital && matches!(self.char(j), None | Some('\n')) {
                return true;
            }
        }
        false
    }

    /// Whether the line before the comma at `comma` is a street with its number of up to three
    /// digits and a letter, last or first ("Hauptstr. 5", "Unter den Linden 77a", "12 rue de la
    /// Paix"; not "Im Jahr 2024").
    fn street_before(&self, comma: usize) -> bool {
        let start = self.chars[..comma]
            .iter()
            .rposition(|&c| c == '\n')
            .map_or(0, |n| n + 1);
        let house = |part: &[char]| {
            let digits = part.iter().take_while(|c| c.is_ascii_digit()).count();
            (1..=3).contains(&digits)
                && part.len() - digits <= 1
                && part[digits..].iter().all(|c| c.is_alphabetic())
        };
        let mut words = self.chars[start..comma]
            .split(|c| c.is_whitespace())
            .filter(|w| !w.is_empty());
        let first = words.next();
        let last = words.next_back();
        first.is_some_and(house) || last.is_some_and(house)
    }

    /// "Jeffersonville, IN 47130": a region of `Data::regions` after a comma, in any case, and its
    /// postal code, the region in capitals.
    fn region_postcode(&self, i: usize) -> Option<Match> {
        if i < 2 || self.chars[i - 2] != ',' || !is_space(self.chars[i - 1]) {
            return None;
        }
        let letters = self.chars[i..]
            .iter()
            .take_while(|c| c.is_alphabetic())
            .count();
        let word: String = self.chars[i..i + letters]
            .iter()
            .collect::<String>()
            .to_uppercase();
        let region = self.data.regions.iter().find(|r| **r == word)?;
        if !self.char(i + letters).is_some_and(is_space) {
            return None;
        }
        let (code, end) = self.postcode_at(i + letters + 1)?;
        Match::new(end, format!("{region} {}", self.lang.postcode(&code)?))
    }

    /// A code of up to three capitals and up to four digits after a word of `Data::code_words`,
    /// the letters as written and the number, digit by digit past two digits or after a zero
    /// ("flight UA123", "flight BA 2490", "Gate B12", "Room 4B", "seat 12A"; "Room 101" stays a
    /// number).
    fn code(&self, i: usize) -> Option<Match> {
        let capitals = |j: usize| {
            self.chars[j.min(self.chars.len())..]
                .iter()
                .take_while(|c| c.is_ascii_uppercase())
                .count()
        };
        let before = capitals(i);
        let mut j = i + before;
        if before > 0 && self.char(j).is_some_and(is_space) && self.digit(j + 1) {
            j += 1;
        }
        let digits = self.digit_count(j);
        let after = capitals(j + digits);
        let end = j + digits + after;
        if before > 3
            || after > 2
            || (before > 0) == (after > 0)
            || !(1..=4).contains(&digits)
            || !self.is_end(end)
            || !self.after_words(i, self.data.code_words)
        {
            return None;
        }
        let number = self.digits_at(j);
        let spoken = if number.len() > 2 || number.starts_with('0') {
            self.lang.digits(&number)?
        } else {
            self.lang.cardinal(&number)?
        };
        let letters =
            |from: usize, count: usize| self.chars[from..from + count].iter().collect::<String>();
        let spoken = if before > 0 {
            format!("{} {spoken}", letters(i, before))
        } else {
            format!("{spoken} {}", letters(j + number.len(), after))
        };
        Match::new(end, spoken)
    }

    /// A number of up to four digits and one capital glued to it, after a word for "number" of
    /// `Data::number_words` of three letters or more, "#", a counting noun, or an abbreviation
    /// read before a number as written or the word it is read as ("n° 132A", "No. 132A", "#12A", "chapitre 3A", "p. 12B", "page 12B"), or after another
    /// such number in a list of the same series ("n° 12A, 12B et 13A"): the number and the letter
    /// as written; another of the series joined by a hyphen is a range, by a slash one more and
    /// by a comma the next ("n° 101A/101B", "No. 12A-12C").
    fn lettered_number(&self, i: usize) -> Option<Match> {
        let (mut spoken, mut end) = self.number_letter(i)?;
        if !self.lettered_cue(i) {
            return None;
        }
        let mut last = i;
        while let Some(joiner) = match self.char(end) {
            Some('-' | '–') => Some(format!(" {} ", self.data.to)),
            Some('/') => Some(format!(" {} ", self.data.and)),
            Some(',') => Some(", ".into()),
            _ => None,
        } {
            let Some((next, next_end)) = self
                .number_letter(end + 1)
                .filter(|_| self.same_series(last, end + 1))
            else {
                break;
            };
            spoken.push_str(&joiner);
            spoken.push_str(&next);
            last = end + 1;
            end = next_end;
        }
        if !self.is_end(end) {
            return None;
        }
        self.lettered_end.set(Some((last, end)));
        Match::new(end, spoken)
    }

    /// The number of up to four digits at `i` and the one capital glued to it, read, and where
    /// they end.
    fn number_letter(&self, i: usize) -> Option<(String, usize)> {
        let digits = self.digit_count(i);
        let letter = self.char(i + digits).filter(char::is_ascii_uppercase)?;
        let end = i + digits + 1;
        if !(1..=4).contains(&digits)
            || (i > 0 && self.chars[i - 1].is_alphanumeric())
            || self.char(end).is_some_and(char::is_alphanumeric)
        {
            return None;
        }
        let number = self.lang.integer(&self.digits_at(i))?;
        Some((format!("{number} {letter}"), end))
    }

    /// Whether the numbers at `previous` and `next` are of one series: as many digits, or the
    /// second no smaller ("12A, 12B", "9A, 10A"; not "12A, 4K").
    fn same_series(&self, previous: usize, next: usize) -> bool {
        let (a, b) = (self.digits_at(previous), self.digits_at(next));
        a.len() == b.len() || b.parse::<u64>().ok() >= a.parse::<u64>().ok()
    }

    /// Whether the number at `i` comes after a cue of `lettered_number`, or after the last one it
    /// read and a comma, a word of `and`, `to` or `Data::list_words`, or both.
    fn lettered_cue(&self, i: usize) -> bool {
        let mut j = i;
        while j > 0 && is_space(self.chars[j - 1]) {
            j -= 1;
        }
        let written = |word: &str| {
            let start = j.checked_sub(word.chars().count());
            start.is_some_and(|start| {
                self.chars[start..j].iter().copied().eq(word.chars())
                    && (start == 0 || !self.chars[start - 1].is_alphanumeric())
            })
        };
        let previous = self.previous_word(i);
        let lower = previous.to_lowercase();
        if self.char(i.wrapping_sub(1)) == Some('#')
            || self
                .data
                .number_words
                .iter()
                .any(|word| word.chars().count() > 2 && self.cue_start(i, &[word], false).is_some())
            || self.after_words(i, self.data.counting_nouns)
            || self.data.abbreviations.iter().any(|a| {
                a.kind == AbbreviationKind::Number
                    && (written(a.written) || a.spoken.to_lowercase() == lower)
            })
        {
            return true;
        }
        let period = j > 0 && self.chars[j - 1] == '.';
        if j == i {
            return false;
        }
        let joiner = [self.data.and, self.data.to]
            .iter()
            .chain(self.data.list_words)
            .any(|word| *word == lower);
        if joiner && !period {
            j -= previous.chars().count();
            while j > 0 && is_space(self.chars[j - 1]) {
                j -= 1;
            }
            if j > 0 && self.chars[j - 1] == ',' {
                j -= 1;
            }
        } else if j > 0 && self.chars[j - 1] == ',' {
            j -= 1;
        } else {
            return false;
        }
        self.lettered_end
            .get()
            .is_some_and(|(start, end)| end == j && self.same_series(start, i))
    }

    /// An identifier read digit by digit, a pause between its groups: after a word of
    /// `Data::id_words`, "#" or, as `Data::number_words` tells, a word for "number", with five
    /// digits or more, alone or in groups joined by hyphens ("ID 12345", "#12345", "ref. 2024-00123", "ISBN 0-306-40615-2"); an ISBN of four or five
    /// groups and 10 or 13 digits ending with its check digit ("978-3-16-148410-0",
    /// "0-8044-2957-X"); or a payment card's number in four groups of four digits or 4, 6 and 5
    /// ("4111 1111 1111 1111"), unless they are all years.
    fn identifier(&self, i: usize) -> Option<Match> {
        let first = self.digit_count(i);
        if first < 5 && !matches!(self.char(i + first), Some('-' | ' ')) {
            return None;
        }
        let (mut groups, separator, mut end) = self.digit_groups(i, &['-', ' ']);
        if separator == Some('-') && self.char(end) == Some('-') && self.char(end + 1) == Some('X')
        {
            groups.push("X".into());
            end += 2;
        }
        let digits: usize = groups.iter().map(String::len).sum();
        let lengths: Vec<usize> = groups.iter().map(String::len).collect();
        let cue = || {
            let long = digits > 5 || groups.len() > 1 || groups[0].starts_with('0');
            let number = || {
                self.cue_start(i, self.data.number_words, false)
                    .is_some_and(|start| {
                        long || self.cue_start(start, self.data.id_words, true).is_some()
                    })
            };
            separator != Some(' ')
                && digits >= 5
                && ((i > 0 && self.chars[i - 1] == '#')
                    || self.after_words(i, self.data.id_words)
                    || number())
        };
        let isbn = separator == Some('-')
            && (4..=5).contains(&groups.len())
            && (digits == 10 || digits == 13 || (digits == 9 && groups.last()? == "X"))
            && lengths.last() == Some(&1);
        let card = (lengths == [4, 4, 4, 4] || lengths == [4, 6, 5]) && !all_years(&groups);
        let next = self.skip_space(end);
        if !(isbn || card || cue())
            || !self.is_end(end)
            || self.currency_after(next).is_some()
            || self.data.unit(&self.next_word(end)).is_some()
        {
            return None;
        }
        Match::new(end, self.lang.spell_code(&groups.join("-"))?)
    }

    /// An IBAN: two capitals, two digits and groups of four capitals or digits, with a digit past
    /// the second, apart by spaces or not ("FR76 3000 6000 0112 3456 7890 189", "DE89370400440532013000"), read by groups of four.
    fn iban(&self, i: usize) -> Option<Match> {
        let alphanumeric = |j: usize| {
            self.char(j)
                .is_some_and(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        };
        let start = (i..i + 2).all(|j| self.char(j).is_some_and(|c| c.is_ascii_uppercase()))
            && self.digit(i + 2)
            && self.digit(i + 3);
        if !start {
            return None;
        }
        let spaced = self.char(i + 4).is_some_and(is_space);
        let mut characters = Vec::new();
        let mut j = i;
        let mut first = true;
        loop {
            let start = j;
            while alphanumeric(j) {
                j += 1;
            }
            characters.extend_from_slice(&self.chars[start..j]);
            let next = self.chars[(j + 1).min(self.chars.len())..]
                .iter()
                .take_while(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
            let more = spaced
                && self.char(j).is_some_and(is_space)
                && alphanumeric(j + 1)
                && (first || next.copied().any(|c| c.is_ascii_digit()));
            first = false;
            if spaced && (j - start > 4 || (more && j - start != 4)) {
                return None;
            }
            if !more {
                break;
            }
            j += 1;
        }
        if !(15..=34).contains(&characters.len()) || !self.is_end(j) {
            return None;
        }
        let groups: Vec<String> = characters.chunks(4).map(|c| c.iter().collect()).collect();
        let spoken = groups
            .iter()
            .map(|g| self.lang.spell_code(g))
            .collect::<Option<Vec<_>>>()?
            .join(", ");
        Match::new(j, spoken)
    }

    /// A phone number after a word of `Data::phone_words`, of any shape ("Tel. 612 345 678").
    fn cued_phone(&self, i: usize) -> Option<Match> {
        let digits = self.digit_count(i);
        let grouped =
            matches!(self.char(i + digits), Some(' ' | '-' | '.')) && self.digit(i + digits + 1);
        if !(digits >= 7 || grouped) || !self.after_words(i, self.data.phone_words) {
            return None;
        }
        let (end, spoken) = self.phone(i, false)?;
        Match::new(end, spoken)
    }

    /// A phone number: three or more groups of digits ("06 12 34 56 78", "555-123-4567",
    /// "1-800-555-0199"), two after a leading zero ("030 1234567", "06-12345678"), an area code in
    /// brackets that is no year before two groups or a number after a leading zero ("(812)
    /// 282-1234", "(030) 1234567", not "(2024) 12 345"), any digits after a plus sign or a word of
    /// `Data::phone_words` ("call 555-1234", but "250-1450 calories" stays), and its extension
    /// ("ext. 12").
    /// Read digit by digit, or by pairs in French.
    fn phone(&self, i: usize, after_plus: bool) -> Option<(usize, String)> {
        let (groups, separator, j) = if self.char(i) == Some('(') {
            let area = self.digits_at(i + 1);
            let close = i + 1 + area.len();
            if !(2..=4).contains(&area.len())
                || all_years(std::slice::from_ref(&area))
                || self.char(close) != Some(')')
                || !self.char(close + 1).is_some_and(is_space)
                || !self.digit(close + 2)
            {
                return None;
            }
            let (mut groups, _, j) = self.digit_groups(close + 2, &['-', ' ']);
            let shaped = match groups[..] {
                [ref a, ref b] => (3..=5).contains(&a.len()) && b.len() == 4,
                [ref a] => area.starts_with('0') && (6..=8).contains(&a.len()),
                _ => false,
            };
            if !shaped {
                return None;
            }
            groups.insert(0, area);
            (groups, Some('('), j)
        } else {
            self.digit_groups(i, &[' ', '-', '.'])
        };
        let total: usize = groups.iter().map(String::len).sum();
        let lengths: Vec<usize> = groups.iter().map(String::len).collect();
        let trunk = groups[0].starts_with('0');
        let shaped = match (separator, &lengths[..]) {
            (Some('('), _) => (9..=12).contains(&total),
            (Some(' ' | '-'), [_, _]) if trunk => (9..=12).contains(&total),
            (Some('-'), [1, rest @ ..]) => {
                groups[0] == "1" && rest.len() >= 3 && rest.iter().all(|g| (3..=4).contains(g))
            }
            (_, [_, _, _, ..]) => {
                (9..=15).contains(&total)
                    && lengths.iter().all(|g| (2..=4).contains(g))
                    && match separator {
                        Some(' ') => trunk,
                        Some('.') => lengths.iter().all(|&g| g == 2),
                        _ => true,
                    }
            }
            _ => false,
        };
        let cue = || {
            (if after_plus { 9 } else { 7 }..=15).contains(&total)
                && !all_years(&groups)
                && (after_plus || self.after_words(i, self.data.phone_words))
        };
        if !(shaped || cue()) || !self.is_end(j) {
            return None;
        }
        // "0612345678" by pairs in French, as written "06 12 34 56 78".
        let groups = if self.data.phone_pairs && groups.len() == 1 && total == 10 {
            let digits: Vec<char> = groups[0].chars().collect();
            digits.chunks(2).map(|pair| pair.iter().collect()).collect()
        } else {
            groups
        };
        let mut spoken = groups
            .iter()
            .map(|g| {
                if self.data.phone_pairs && g.len() == 2 {
                    let rest = g.trim_start_matches('0');
                    let mut words = vec![self.lang.cardinal("0")?; g.len() - rest.len()];
                    if !rest.is_empty() {
                        words.push(self.lang.cardinal(rest)?);
                    }
                    Some(words.join(" "))
                } else {
                    self.lang.digits(g)
                }
            })
            .collect::<Option<Vec<_>>>()?
            .join(", ");
        let mut end = j;
        let gap = j + usize::from(self.char(j) == Some(','));
        if self.char(gap).is_some_and(is_space)
            && let Some(written) = self
                .data
                .extensions
                .iter()
                .find(|e| self.starts_with(gap + 1, e))
        {
            let start = self.skip_space(gap + 1 + written.chars().count());
            let number = self.digits_at(start);
            if (1..=5).contains(&number.len()) && self.is_end(start + number.len()) {
                spoken = format!(
                    "{spoken}, {} {}",
                    self.data.extension,
                    self.lang.cardinal(&number)?
                );
                end = start + number.len();
            }
        }
        Some((end, spoken))
    }
}

/// The symbols of the hour, the minute and the second in a duration; each is read with the unit
/// of its first symbol in `Data::units`.
const DURATIONS: [&[&str]; 3] = [
    &["h", "hrs", "hr", "Std"],
    &["min", "mins", "Min", "m"],
    &["s", "secs", "sec", "Sek", "seg"],
];

/// The currency codes read after an amount ("10 000 FCFA"), longest first.
const CURRENCY_CODES: [(&str, Currency); 8] = [
    ("F CFA", Currency::Cfa),
    ("FCFA", Currency::Cfa),
    ("CFA", Currency::Cfa),
    ("XOF", Currency::Cfa),
    ("XAF", Currency::Cfa),
    ("EUR", Currency::Euro),
    ("USD", Currency::Dollar),
    ("GBP", Currency::Pound),
];

/// Whether the groups of digits are all years ("1965 1966 1967 1968", "call 2010-2011").
fn all_years(groups: &[String]) -> bool {
    groups
        .iter()
        .all(|g| g.parse::<u64>().is_ok_and(|n| (1000..=2099).contains(&n)))
}

fn currency_symbol(c: char) -> Option<Currency> {
    match c {
        '€' => Some(Currency::Euro),
        '$' => Some(Currency::Dollar),
        '£' => Some(Currency::Pound),
        _ => None,
    }
}

/// The value of a Roman numeral written the standard way, up to 399.
fn roman_value(numeral: &str) -> Option<u64> {
    let value = |c| match c {
        'I' => 1,
        'V' => 5,
        'X' => 10,
        'L' => 50,
        'C' => 100,
        _ => 0,
    };
    let digits: Vec<u64> = numeral.chars().map(value).collect();
    let mut total = 0;
    for (k, &d) in digits.iter().enumerate() {
        if digits.get(k + 1).is_some_and(|&next| next > d) {
            total -= d as i64;
        } else {
            total += d as i64;
        }
    }
    let total = u64::try_from(total).ok().filter(|&t| t > 0)?;
    (to_roman(total) == numeral).then_some(total)
}

fn to_roman(mut n: u64) -> String {
    let mut out = String::new();
    for (value, letters) in [
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ] {
        while n >= value {
            out.push_str(letters);
            n -= value;
        }
    }
    out
}
