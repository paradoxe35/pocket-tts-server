//! Words written in capitals back to normal writing, before the scanner reads the text. The
//! voices learned from normally written text: a word in capitals ("NOTICE TO ALL TENANTS", "le
//! SEIGNEUR vivant") is split into rare pieces and read letter by letter, with a foreign accent or a
//! strange intonation. The scanner then reads the text as it reads normal writing: titles before
//! a name, months, books before a chapter, Roman numerals.
//!
//! The text is read by sentence, which ends with ".", "!", "?" or "…" before a space, or with a
//! line (not with the period of a German ordinal, "AM 25. JULI"):
//!
//! - A sentence in capitals is written in sentence case: "JÉSUS EST LE SEIGNEUR." is "Jésus est
//!   le seigneur.", "NO WAY." is "No way.". German nouns are lowercased too: nothing tells them
//!   apart without a dictionary, and their case does not change how they are read. A sentence of
//!   short words with one that cannot be read as a word ("IBM PC."), a list of single words
//!   ("FBI, CIA AND NSA."), or a normal sentence with acronyms ("NATO meets EU.") is not one. Next
//!   to normal text, a short one is one only when its words are all common words of the language
//!   ("Há um Deus. EU SEI." is "Há um Deus. Eu sei.", but "Status: OK." and "US." stay).
//! - In a sentence with lowercase words, a clause in capitals for emphasis is written in lowercase:
//!   three words with a long one or none that cannot be read, or two of four letters or more or
//!   common words ("ONE MEMBER" is "one member"), apart only by spaces, commas, apostrophes and
//!   brackets. "qui ont dit : MAIS MON PÈRE L'A RÉVÉLÉ, et SUR CETTE PIERRE (LA RÉVÉLATION)" is "…
//!   mais mon père l'a révélé, et sur cette pierre (la révélation)", "I was VERY ANGRY" is "I was
//!   very angry", but "CTRL+ALT+DELETE" is three words apart. The common words of the language
//!   (`Data::short_words`) get their written form, with their capital and accents ("ER ASS DAS
//!   BROT" is "er aß das Brot", "CA VA ETRE" is "ça va être"). A short word that is not one may be
//!   an acronym and stays as written ("the UK AND USA TEAM" is "the UK and USA team", "L'UE" is
//!   "l'UE"), as do the words that cannot be read, numerals, titles and books; acronyms of four
//!   letters that read as words are lowercased with the clause, which the voices read as well ("the
//!   NATO TROOPS" is "the nato troops"). Only languages with common words have clauses.
//! - In a sentence with lowercase words, one or two common words of the language in capitals, and
//!   no other word of two letters or more, get their written form: "the Godhead as ONE God" is "the
//!   Godhead as one God", "That ONE GOD" is "That one God", "I AM He" is "I am He", "Há UM Deus" is
//!   "Há um Deus", "NAO sei" is "Não sei", "EU acredito" is "Eu acredito". The voices read them
//!   better so, short words too. A word alone that is mostly an acronym stays as written
//!   (`Data::acronyms`: "the US economy", "the IT department", but "US TOO" and "IT IS" are words),
//!   as do words joined to the next by a symbol ("AT&T", "TRUE/FALSE").
//! - Elsewhere, a long word in capitals (a part of five letters or more, with a vowel) is
//!   capitalized, and the short words in capitals between two of them are lowercased: "le
//!   SEIGNEUR vivant" is "le Seigneur vivant", "JÉSUS-CHRIST" is "Jésus-Christ", "IBM RESEARCH"
//!   is "IBM Research".
//! - A short word alone that is not a common word ("ONU", "NATO", "OECD"), a word without a vowel
//!   ("SNCF", "HTML") or that starts like no word ("FBI", "DNA"), with a digit ("MP3", "COVID-19")
//!   or with lowercase letters ("PDFs", "iPhone"), a single letter, and a URL, a domain or an email
//!   address stay as written: they are acronyms, codes or initials. The voices read acronyms of
//!   four letters better in capitals, and words of five letters better in lowercase. In a sentence
//!   in capitals, a single letter is lowercased ("IL Y A") unless it is an initial ("J. R. R.
//!   TOLKIEN").
//!
//! Words the language knows get their written form back: abbreviations ("MR. SMITH" is "Mr.
//! Smith"), months ("JULY 4"), German nouns after an ordinal ("19. JAHRHUNDERT"), a book before its
//! chapter ("JOHN 3:16"), and the start of a book name before a chapter and verse, after a space or
//! the period of an abbreviation ("ROM. 8:3" is "Rom. 8:3", "RÖM. 8:3" is "Röm. 8:3", Spanish "AP
//! 22:18" is "Ap 22:18"; not "USA 3:2" or "FBI. 3:15", nor a common word before a time, Spanish "DE
//! 10:30"), "I" in English, currency codes ("FCFA"), and in a sentence in capitals the suffixes and
//! units after a number ("1ER", "12H30", "10 KM"). A Roman numeral stays in capitals where it is
//! sure to be one: after a counting noun ("CHAPTER IV"), before the word for century ("XIXE SIÈCLE"
//! is "XIXe siècle"), or after a name ("LOUIS XIV" is "Louis XIV"), unless it is also a word of the
//! language (Italian "IO VI AMO"). A word of Roman numeral letters alone in a normal sentence stays
//! as written ("MMXXIV", "XXL").

use crate::language::{Abbreviation, AbbreviationKind, Data, Language};
use crate::{CURRENCY_CODES, lang, roman_value};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::OnceLock;

const JOINERS: [char; 6] = ['\'', '’', '‘', '-', '‐', '‑'];
const APOSTROPHES: [char; 3] = ['\'', '’', '‘'];
const VOWELS: &str = "aeiouyàáâãäåāăąæèéêëēĕėęěẹɛìíîïĩīĭįịòóôõöøōŏőœọɔùúûüũūŭůűųụýÿ";
const SENTENCE_ENDS: [char; 4] = ['.', '!', '?', '…'];
const SYMBOLS: &str = "&+=/\\|@#_~<>";

/// `text` with its words in capitals written as `lang` writes them, borrowed when none is.
pub(crate) fn restore<'a>(text: &'a str, lang: &dyn Language) -> Cow<'a, str> {
    if !has_capitals(text) {
        return Cow::Borrowed(text);
    }
    let chars: Vec<char> = text.chars().collect();
    let words = words(&chars, lang.data());
    let mut restorer = Restorer {
        lang,
        data: lang.data(),
        chars: &chars,
        actions: vec![Action::Keep; words.len()],
        sentences: vec![usize::MAX; words.len()],
        words,
        title_before: None,
        common_words: common_words(lang.data()),
    };
    restorer.run();
    let out = restorer.output();
    if out == text {
        Cow::Borrowed(text)
    } else {
        Cow::Owned(out)
    }
}

/// The common words of a language as written (`Data::short_words`), by their lowercase form and by
/// their form without accents; of those alike, the one written so, else the most frequent.
pub(crate) fn common_words(data: &'static Data) -> Option<&'static HashMap<String, &'static str>> {
    static WORDS: OnceLock<Vec<(&'static Data, HashMap<String, &'static str>)>> = OnceLock::new();
    let words = WORDS.get_or_init(|| {
        lang::CODES
            .iter()
            .filter_map(|code| lang::get(code))
            .map(|entry| {
                let data = entry.language.data();
                let mut words = HashMap::new();
                for &word in data.short_words {
                    words.entry(lower(word)).or_insert(word);
                }
                for &word in data.short_words {
                    words.entry(unaccented(word).collect()).or_insert(word);
                }
                (data, words)
            })
            .collect()
    });
    words
        .iter()
        .find(|(language, _)| std::ptr::eq(*language, data))
        .map(|(_, words)| words)
}

/// Whether a word has two capitals: none has to change otherwise.
fn has_capitals(text: &str) -> bool {
    let mut capitals = 0;
    for c in text.chars() {
        if c.is_uppercase() {
            capitals += 1;
            if capitals == 2 {
                return true;
            }
        } else if !is_word_char(c) && !JOINERS.contains(&c) {
            capitals = 0;
        }
    }
    false
}

/// A combining mark, part of the letter before it (Yoruba "Ọ́").
fn is_mark(c: char) -> bool {
    matches!(c,
        '\u{300}'..='\u{36f}'
        | '\u{1ab0}'..='\u{1aff}'
        | '\u{1dc0}'..='\u{1dff}'
        | '\u{20d0}'..='\u{20ff}'
        | '\u{fe20}'..='\u{fe2f}')
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || is_mark(c)
}

/// `text` in lowercase, with a Turkish "İ" as "i" rather than "i" and a combining dot.
fn lower(text: &str) -> String {
    text.replace('İ', "I").to_lowercase()
}

pub(crate) fn is_vowel(c: char) -> bool {
    c.to_lowercase().any(|l| VOWELS.contains(l))
}

fn letters(text: &str) -> usize {
    text.chars().filter(|c| c.is_alphabetic()).count()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Case {
    Capitals,
    /// With a lowercase letter: "le", "Jésus", "iPhone", "PDFs".
    Lower,
    /// Without a cased letter, or with a digit: "1965", "MP3", Ge'ez script.
    Caseless,
}

/// Letters and digits, with the apostrophes and hyphens inside them ("L'ÉTERNEL", "JÉSUS-CHRIST").
struct Word {
    start: usize,
    end: usize,
    case: Case,
    letters: usize,
    /// The letters of its longest part between apostrophes and hyphens.
    longest: usize,
    vowels: usize,
    /// The most consonants in a row.
    consonants: usize,
}

fn words(chars: &[char], data: &Data) -> Vec<Word> {
    let links = links(chars);
    let mut words = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !is_word_char(chars[i]) {
            i += 1;
            continue;
        }
        let start = i;
        loop {
            while i < chars.len() && is_word_char(chars[i]) {
                i += 1;
            }
            let joined = JOINERS.contains(&chars.get(i).copied().unwrap_or(' '))
                && chars.get(i + 1).is_some_and(|&c| is_word_char(c));
            if !joined {
                break;
            }
            i += 1;
        }
        let word = &chars[start..i];
        let case = if word.iter().any(|c| c.is_numeric()) || links[start] {
            Case::Caseless
        } else if elided(word, data)
            .iter()
            .any(|&c| c.is_lowercase() && c != 'ß')
        {
            Case::Lower
        } else if word.iter().any(|c| c.is_uppercase()) {
            Case::Capitals
        } else {
            Case::Caseless
        };
        words.push(Word {
            start,
            end: i,
            case,
            letters: word.iter().filter(|c| c.is_alphabetic()).count(),
            longest: word
                .split(|c| JOINERS.contains(c))
                .map(|part| part.iter().filter(|c| c.is_alphabetic()).count())
                .max()
                .unwrap_or(0),
            vowels: word.iter().filter(|&&c| is_vowel(c)).count(),
            consonants: word
                .split(|&c| !c.is_alphabetic() || is_vowel(c))
                .map(<[char]>::len)
                .max()
                .unwrap_or(0),
        });
    }
    words
}

/// Whether each character is part of a URL, a domain ("EXAMPLE.COM") or an email address, kept
/// as written.
fn links(chars: &[char]) -> Vec<bool> {
    let mut links = vec![false; chars.len()];
    let mut first = 0;
    for end in 0..=chars.len() {
        if end < chars.len() && !chars[end].is_whitespace() {
            continue;
        }
        let token = &chars[first..end];
        let www = token.len() >= 4
            && token[..3].iter().all(|c| matches!(c, 'w' | 'W'))
            && token[3] == '.';
        let scheme = token.windows(3).any(|w| w == [':', '/', '/']);
        if www || scheme || token.contains(&'@') || crate::link::bare_domain(token) {
            links[first..end].fill(true);
        }
        first = end + 1;
    }
    links
}

/// A word of Roman numeral letters that cannot be read as a word: "MMXXIV", "IIII", "XXL", but
/// not "CIVIL" or "VIVID".
fn looks_like_numeral(word: &str) -> bool {
    let consonants = |pair: &[char]| pair.iter().all(|c| *c != 'I');
    let chars: Vec<char> = word.chars().collect();
    chars.iter().all(|c| "IVXLCDM".contains(*c))
        && (word.contains("III") || chars.windows(2).any(consonants))
}

/// Whether a word of four letters or more alternates consonants and vowels, as words do ("VIDE"),
/// rather than numerals ("IIIE", "XXE").
fn reads_as_word(word: &str) -> bool {
    let vowels: Vec<bool> = word.chars().map(is_vowel).collect();
    vowels.len() >= 4 && vowels.windows(2).all(|pair| pair[0] != pair[1])
}

/// A word in lowercase without its accents, with "ß" as "ss", as capitals are often written ("ETE"
/// for "été", "ASS" for "aß").
pub(crate) fn unaccented(word: &str) -> impl Iterator<Item = char> + '_ {
    word.chars().flat_map(char::to_lowercase).flat_map(|c| {
        let (base, second) = match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' => ('a', None),
            'ç' => ('c', None),
            'è' | 'é' | 'ê' | 'ë' | 'ē' => ('e', None),
            'ì' | 'í' | 'î' | 'ï' => ('i', None),
            'ñ' => ('n', None),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' => ('o', None),
            'ù' | 'ú' | 'û' | 'ü' => ('u', None),
            'ý' | 'ÿ' => ('y', None),
            'ß' => ('s', Some('s')),
            'œ' => ('o', Some('e')),
            'æ' => ('a', Some('e')),
            _ => (c, None),
        };
        std::iter::once(base).chain(second)
    })
}

/// A word without the lowercase elision before it: "UNESCO" for "l'UNESCO".
fn elided<'a>(word: &'a [char], data: &Data) -> &'a [char] {
    let Some(apostrophe) = word.iter().position(|c| APOSTROPHES.contains(c)) else {
        return word;
    };
    let elision: String = word[..apostrophe].iter().collect();
    if data.elisions.contains(&elision.as_str()) {
        &word[apostrophe + 1..]
    } else {
        word
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Action {
    Keep,
    Lower,
    /// "Jésus-Christ", "l'Éternel".
    Capitalize,
    /// A word as the language writes it: a month, a book.
    Word(&'static str),
    /// An abbreviation as written, which may span several words ("Z. B.") up to `end`.
    Abbreviation {
        end: usize,
        written: &'static str,
    },
    /// Part of the abbreviation before it.
    Covered,
    /// An acronym kept as written after its elision in lowercase, which ends at `start` ("l'UE").
    Acronym {
        start: usize,
    },
    /// A common word of the language as written, after its elision in lowercase, which ends at
    /// `start` ("L'AME" is "l'âme").
    Common {
        start: usize,
        written: &'static str,
    },
    /// A Roman numeral in capitals with its ordinal suffix as the language writes it ("XIXe").
    Numeral {
        suffix: &'static str,
    },
}

/// Where the words in capitals of a sentence are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// In a sentence in capitals.
    Sentence,
    /// In a phrase of two words in capitals, with a long word, inside a normal sentence; `inside`
    /// between two long words rather than at an end, where a short word may be an acronym ("IBM
    /// RESEARCH").
    Phrase { inside: bool },
    /// Alone inside a normal sentence; `common` in one or two common words of the language, which
    /// get their written form.
    Alone { common: bool },
}

struct Restorer<'a> {
    lang: &'a dyn Language,
    data: &'static Data,
    chars: &'a [char],
    words: Vec<Word>,
    actions: Vec<Action>,
    /// The sentence of each word.
    sentences: Vec<usize>,
    /// The word after a title ("MR. SMITH"), a name.
    title_before: Option<usize>,
    common_words: Option<&'static HashMap<String, &'static str>>,
}

impl Restorer<'_> {
    fn run(&mut self) {
        let mut bounds = Vec::new();
        let mut first = 0;
        for k in 1..=self.words.len() {
            if k == self.words.len() || self.sentence_break(k) {
                self.sentences[first..k].fill(first);
                bounds.push((first, k));
                first = k;
            }
        }
        let lowercase: Vec<bool> = bounds
            .iter()
            .map(|&(first, end)| (first..end).any(|k| self.words[k].case == Case::Lower))
            .collect();
        for (i, &(first, end)) in bounds.iter().enumerate() {
            let in_normal_text =
                (i > 0 && lowercase[i - 1]) || lowercase.get(i + 1).copied().unwrap_or(false);
            self.sentence(first, end, in_normal_text);
        }
    }

    fn text(&self, k: usize) -> String {
        self.chars[self.words[k].start..self.words[k].end]
            .iter()
            .collect()
    }

    fn gap(&self, k: usize) -> &[char] {
        &self.chars[self.words[k - 1].end..self.words[k].start]
    }

    /// Whether a sentence ends between word `k` and the one before it. Not after initials ("J. R.
    /// R. TOLKIEN", "U.S.A."), an abbreviation that does not end sentences ("DR. MARTIN"), the
    /// period of a German ordinal ("AM 25. JULI", "LUDWIG XIV. WAR"), or of an abbreviated month
    /// before its day ("DEC. 25").
    fn sentence_break(&self, k: usize) -> bool {
        let gap = self.gap(k);
        let previous = &self.words[k - 1];
        if gap.first() == Some(&'.') && gap[1..].iter().all(|c| *c == ' ') {
            let next = lower(&self.text(k));
            let short_month = |word: &str| {
                self.data
                    .short_months
                    .iter()
                    .any(|(short, _)| short.chars().flat_map(char::to_lowercase).eq(word.chars()))
            };
            let ordinal_noun = self
                .data
                .months
                .iter()
                .any(|m| !m.is_empty() && lower(m) == next)
                || short_month(&next)
                || self
                    .data
                    .ordinal_period_nouns
                    .iter()
                    .any(|n| lower(n) == next);
            let ordinal = (self.data.roman_period && self.is_numeral(k - 1))
                || (!self.data.ordinal_period_nouns.is_empty()
                    && ordinal_noun
                    && self.chars[previous.start..previous.end]
                        .iter()
                        .all(char::is_ascii_digit));
            let title = (0..k).rev().take(3).any(|j| {
                let start = self.words[j].start;
                self.abbreviation(start, false)
                    .is_some_and(|(end, abbreviation)| {
                        let window = &self.chars[start..end];
                        let capitals = !window.iter().any(|c| c.is_lowercase());
                        let exact = window.iter().copied().eq(abbreviation.written.chars())
                            && self.words[k].case != Case::Capitals;
                        let kept = match abbreviation.kind {
                            AbbreviationKind::PhraseEnd => false,
                            AbbreviationKind::Number | AbbreviationKind::Currency => {
                                self.chars[self.words[k].start].is_ascii_digit()
                            }
                            _ => true,
                        };
                        end == previous.end + 1 && kept && (capitals || exact)
                    })
            });
            let initial = self.in_initials(k - 1);
            // "DEC. 25": the period of a month before its day.
            let month = short_month(&lower(&self.text(k - 1)))
                && self.chars[self.words[k].start].is_ascii_digit();
            if ordinal || title || initial || month {
                return false;
            }
        }
        gap.contains(&'\n')
            || gap.iter().enumerate().any(|(i, c)| {
                SENTENCE_ENDS.contains(c) && gap[i + 1..].iter().any(|c| c.is_whitespace())
            })
    }

    /// Whether word `k` is an initial after another ("J. R. R.", "U.S.A."), which a sentence does
    /// not end with, unlike a single letter ("PLAN B. ENSUITE").
    fn in_initials(&self, k: usize) -> bool {
        let initial = |j: usize| {
            self.words[j].letters == 1
                && self.words[j].case == Case::Capitals
                && self.chars.get(self.words[j].end) == Some(&'.')
        };
        k > 0 && initial(k) && initial(k - 1) && self.gap(k).iter().all(|c| matches!(c, '.' | ' '))
    }

    /// Whether only spaces are between word `k` and the one before it.
    fn spaced(&self, k: usize) -> bool {
        let gap = self.gap(k);
        !gap.is_empty() && gap.iter().all(|c| c.is_whitespace())
    }

    /// The word before (`-1`) or after (`1`) word `k` in its sentence, past spaces only.
    fn neighbour(&self, k: usize, step: isize) -> Option<usize> {
        let j = k
            .checked_add_signed(step)
            .filter(|&j| j < self.words.len())?;
        let after = k.max(j);
        (self.sentences[j] == self.sentences[k] && self.spaced(after)).then_some(j)
    }

    /// A Roman numeral that is not also a word of the language.
    fn is_numeral(&self, k: usize) -> bool {
        let word = &self.chars[self.words[k].start..self.words[k].end];
        if !word.iter().all(|c| "IVXLC".contains(*c)) {
            return false;
        }
        let text = self.text(k);
        roman_value(&text).is_some()
            && !self
                .data
                .roman_words
                .contains(&text.to_lowercase().as_str())
    }

    /// The value and suffix of word `k` when it is a Roman numeral up to 39 with a suffix the
    /// language gives its value: "IER", "XIXE", "XXSTE", but not "IVRE", "VER" or "LE".
    fn suffixed_numeral(&self, k: usize) -> Option<(u64, &'static str)> {
        let word = self.text(k);
        let folded = lower(&word);
        let suffix = self.data.roman_suffixes.iter().find(|suffix| {
            folded
                .strip_suffix(**suffix)
                .is_some_and(|stem| !stem.is_empty())
        })?;
        let letters = word.chars().count() - suffix.chars().count();
        let value = roman_value(&word.chars().take(letters).collect::<String>())?;
        self.lang.ordinal_with_suffix(&value.to_string(), suffix)?;
        (value <= 39).then_some((value, suffix))
    }

    /// A long word in capitals, of five letters with a vowel, and less than four consonants in a
    /// row below seven letters, is a word rather than an acronym: the voices read "NATO", "OECD"
    /// or "UNHCR" better in capitals, "URGENT" or "HOOFDSTUK" better as a word.
    fn is_long(&self, k: usize) -> bool {
        let word = &self.words[k];
        word.longest >= 5
            && word.vowels > 0
            && (word.consonants < 4 || word.longest >= 7)
            && !self.is_numeral(k)
    }

    /// A short word that cannot be read as a word: without a vowel ("BBC"), or starting with two
    /// consonants that do not start words ("FBI", "DNA", but not "THE", "KNOW" or "STOP").
    fn is_spelled(&self, k: usize) -> bool {
        let word = &self.words[k];
        if word.vowels == 0 {
            return true;
        }
        let mut letters = self.chars[word.start..word.end]
            .iter()
            .flat_map(|c| c.to_lowercase());
        let (Some(first), Some(second)) = (letters.next(), letters.next()) else {
            return false;
        };
        let consonant = |c: char| c.is_alphabetic() && !is_vowel(c);
        let onset = matches!(first, 's' | 'm' | 'n')
            || "lrhwyj".contains(second)
            || (second == 'n' && matches!(first, 'k' | 'g'));
        !self.is_long(k) && consonant(first) && consonant(second) && !onset
    }

    /// Whether the words of a sentence are a list of single words, between commas or "and": "FBI,
    /// CIA AND NSA.".
    fn is_list(&self, first: usize, end: usize) -> bool {
        let and = |k: usize| !self.data.and.is_empty() && lower(&self.text(k)) == self.data.and;
        end - first >= 2
            && (first + 1..end)
                .all(|k| self.gap(k).iter().any(|c| matches!(c, ',' | ';')) || and(k) || and(k - 1))
    }

    /// Whether a sentence is in capitals: two words in capitals at least, and either a long one,
    /// in two thirds of the words of two letters or more ("WARNING: the road is closed" is not,
    /// "NATO meets EU." either), or no lowercase word in words apart ("NO WAY.", but not "AT&T"),
    /// none that cannot be read ("IBM PC."), not a list ("FBI, CIA AND NSA."), and not
    /// `in_normal_text` ("Status: OK. ETA: ASAP.") unless all its words are common words ("Há um
    /// Deus. EU SEI."). Roman numerals, abbreviations, currency codes and units do not count.
    fn in_capitals(&self, first: usize, end: usize, in_normal_text: bool) -> bool {
        let (mut capitals, mut others, mut long, mut letters, mut spelled) =
            (0, 0, false, 0, false);
        for k in first..end {
            if self.words[k].letters < 2 {
                letters += usize::from(self.words[k].case == Case::Capitals);
                continue;
            }
            match self.words[k].case {
                Case::Capitals if !self.is_numeral(k) && self.suffixed_numeral(k).is_none() => {
                    capitals += 1;
                    long |= self.is_long(k);
                    spelled |= self.is_spelled(k)
                        && !self.after_number(k)
                        && !self.is_currency_code(k)
                        && self.abbreviation(self.words[k].start, false).is_none();
                }
                Case::Lower => others += 1,
                _ => {}
            }
        }
        if others == 0 && in_normal_text && self.is_common_sentence(first, end) {
            return true;
        }
        if capitals + letters < 2 {
            return false;
        }
        if others > 0 {
            return long && capitals * 3 >= (capitals + others) * 2;
        }
        let words = (first + 1..end).any(|k| self.gap(k).iter().any(|c| c.is_whitespace()));
        long || (words && !in_normal_text && !spelled && !self.is_list(first, end))
    }

    /// The words in capitals of the sentence from `first` to `end`, which is `in_normal_text`
    /// when a sentence next to it has lowercase words.
    fn sentence(&mut self, first: usize, end: usize, in_normal_text: bool) {
        let in_capitals = self.in_capitals(first, end, in_normal_text);
        let mixed = (first..end).any(|k| self.words[k].case == Case::Lower);
        let mut k = first;
        while k < end {
            if self.words[k].case != Case::Capitals {
                if in_capitals && self.is_number_with_suffix(k) {
                    self.actions[k] = Action::Lower;
                }
                k += 1;
                continue;
            }
            let mut run_end = k + 1;
            while run_end < end
                && self.words[run_end].case == Case::Capitals
                && self.gap(run_end).iter().all(|&c| {
                    c.is_whitespace()
                        || matches!(c, ',' | '(' | ')' | '[' | ']')
                        || APOSTROPHES.contains(&c)
                })
            {
                run_end += 1;
            }
            if !in_capitals && mixed && self.is_emphasis(k, run_end) {
                for j in k..run_end {
                    self.act(j, Mode::Sentence);
                    if self.actions[j] != Action::Lower {
                        continue;
                    }
                    if let Some((start, written)) = self.common(j) {
                        self.actions[j] = Action::Common { start, written };
                    } else if let Some(start) = self.acronym(j) {
                        self.actions[j] = if start == self.words[j].start {
                            Action::Keep
                        } else {
                            Action::Acronym { start }
                        };
                    }
                }
            } else {
                let common = !in_capitals && mixed && self.is_common(k, run_end);
                self.phrases(k, run_end, in_capitals, common);
            }
            k = run_end;
        }
    }

    /// The words in capitals from `first` to `end`, by phrase of words apart, which are `common`
    /// words of the language.
    fn phrases(&mut self, first: usize, end: usize, in_capitals: bool, common: bool) {
        let mut k = first;
        while k < end {
            let mut phrase_end = k + 1;
            while phrase_end < end && self.spaced(phrase_end) {
                phrase_end += 1;
            }
            let long: Vec<usize> = (k..phrase_end).filter(|&j| self.is_long(j)).collect();
            let phrase = !in_capitals && phrase_end - k > 1 && !long.is_empty();
            for j in k..phrase_end {
                let mode = if in_capitals {
                    Mode::Sentence
                } else if phrase {
                    Mode::Phrase {
                        inside: long.first().is_some_and(|&i| i < j)
                            && long.last().is_some_and(|&i| i > j),
                    }
                } else {
                    Mode::Alone { common }
                };
                self.act(j, mode);
            }
            k = phrase_end;
        }
    }

    /// Whether the words in capitals from `first` to `end`, in a sentence with lowercase words, are
    /// written in capitals for emphasis and read as normal text: three words of two letters or more
    /// with a long one ("MAIS MON PÈRE L'A RÉVÉLÉ", "SUR CETTE PIERRE (LA RÉVÉLATION)") or none
    /// that cannot be read ("JE NE VEUX PAS"; not "la CIA ET LE FBI"), or two of four letters or
    /// more or common words ("VERY ANGRY", "HIER SOIR", "ONE MEMBER", "SA PROPRE"; not "IBM
    /// RESEARCH", where a short one may be an acronym, or "US IT"), and not a list with an
    /// acronym ("the FBI, CIA AND NSA", but "HERR UND CHRISTUS" is a clause), in a language that
    /// lists its common words. Numerals, currency codes and units after a number do not count.
    fn is_emphasis(&self, first: usize, end: usize) -> bool {
        let words: Vec<usize> = (first..end).filter(|&k| self.counts(k)).collect();
        let word = |k: usize| self.is_long(k) || self.common(k).is_some();
        let long_enough = match words.len() {
            0 | 1 => false,
            2 => {
                words.iter().all(|&k| self.words[k].letters >= 4 || word(k))
                    && !words.iter().all(|&k| self.is_acronym_word(k))
            }
            _ => {
                words.iter().any(|&k| self.is_long(k)) || !words.iter().any(|&k| self.is_spelled(k))
            }
        };
        let list = self.is_list(first, end) && !words.iter().all(|&k| word(k));
        !self.data.short_words.is_empty() && long_enough && !list
    }

    /// Whether word `k` counts as a word of a clause: of two letters or more, and not a numeral
    /// that is not also a word of the language ("VIE" is one), a currency code or a unit after a
    /// number.
    fn counts(&self, k: usize) -> bool {
        let folded = lower(&self.text(k));
        self.words[k].letters >= 2
            && !self.is_currency_code(k)
            && !self.is_numeral(k)
            && (self.suffixed_numeral(k).is_none()
                || self.data.roman_words.contains(&folded.as_str()))
            && !(self.after_number(k) && self.data.unit(&folded).is_some())
    }

    /// Whether the words in capitals from `first` to `end`, in a sentence with lowercase words, are
    /// one or two common words of the language, read as normal text ("ONE GOD", "le SEUL", "EU
    /// SEI"), not joined to the words next to them by a symbol ("AT&T", "TRUE/FALSE"), but not
    /// one alone or two that are mostly acronyms ("the US economy", "the US IT budget", but "US
    /// TOO"). Single letters, numerals, currency codes and units after a number do not count.
    fn is_common(&self, first: usize, end: usize) -> bool {
        let words: Vec<usize> = (first..end).filter(|&k| self.counts(k)).collect();
        let joined = |k: usize| {
            k > 0 && k < self.words.len() && {
                let gap = self.gap(k);
                !gap.iter().any(|c| c.is_whitespace()) && gap.iter().any(|c| SYMBOLS.contains(*c))
            }
        };
        if words.iter().any(|&k| joined(k) || joined(k + 1)) {
            return false;
        }
        match words[..] {
            [k] => self.common(k).is_some() && !self.is_acronym_word(k),
            [a, b] => {
                self.common(a).is_some()
                    && self.common(b).is_some()
                    && !(self.is_acronym_word(a) && self.is_acronym_word(b))
            }
            _ => false,
        }
    }

    /// Whether the words of a sentence are all common words of the language in capitals ("EU SEI.",
    /// "NON.", "THEN WHY DIDN'T THEY KEEP IT THAT WAY?"), with no acronym among one or two ("US.",
    /// "US IT."; but "IT IS.").
    fn is_common_sentence(&self, first: usize, end: usize) -> bool {
        let words: Vec<usize> = (first..end).filter(|&k| self.counts(k)).collect();
        !words.is_empty()
            && words
                .iter()
                .all(|&k| self.words[k].case == Case::Capitals && self.common(k).is_some())
            && (words.len() > 2 || self.is_common(first, end))
    }

    /// Whether word `k` is a common word that is mostly an acronym alone (`Data::acronyms`).
    fn is_acronym_word(&self, k: usize) -> bool {
        self.common(k)
            .is_some_and(|(_, written)| self.data.acronyms.contains(&written))
    }

    /// Where word `k` starts after its elision in lowercase ("UE" in "L'UE").
    fn after_elision(&self, k: usize) -> usize {
        let (first, end) = (self.words[k].start, self.words[k].end);
        (first..end)
            .find(|&i| APOSTROPHES.contains(&self.chars[i]))
            .filter(|&i| {
                let elision: String = self.chars[first..i].iter().collect();
                self.data.elisions.contains(&lower(&elision).as_str())
            })
            .map_or(first, |i| i + 1)
    }

    /// The common word of the language that word `k` is after its elision, or with it (a
    /// contraction: "C'È", "DON'T"), as the language writes it, with or without its accents ("NAO"
    /// is "não", "GOTT" is "Gott"), and where it starts. Of those written alike without accents,
    /// the one written with the same accents, else the most frequent ("LA" is "la", "LÀ" is "là").
    fn common(&self, k: usize) -> Option<(usize, &'static str)> {
        let words = self.common_words?;
        let find = |start: usize| {
            let part: String = self.chars[start..self.words[k].end]
                .iter()
                .map(|&c| if APOSTROPHES.contains(&c) { '\'' } else { c })
                .collect();
            let part = lower(&part);
            let written = words
                .get(&part)
                .or_else(|| words.get(&unaccented(&part).collect::<String>()))?;
            Some((start, *written))
        };
        find(self.after_elision(k)).or_else(|| find(self.words[k].start))
    }

    /// Where word `k`, in a clause for emphasis, starts as an acronym that stays as written, after
    /// an elision ("L'UE" is "l'UE"): a word that is not a short word of the language, with or
    /// without its accents ("ETE" is "été"), of two letters ("UK", "UE", "OK"; but "US" in "THE US
    /// ARMY" is the English "us"), of three starting with a vowel ("USA", "ESC", "ONU"; not "OLD"
    /// or "ICI"), or of vowels only ("EEUU").
    fn acronym(&self, k: usize) -> Option<usize> {
        let start = self.after_elision(k);
        let part = lower(
            &self.chars[start..self.words[k].end]
                .iter()
                .collect::<String>(),
        );
        if part.contains(JOINERS) || self.common(k).is_some() {
            return None;
        }
        let letters: Vec<char> = part.chars().filter(|c| c.is_alphabetic()).collect();
        let acronym = match letters.len() {
            2 => true,
            3 => is_vowel(letters[0]),
            4 => letters.iter().all(|&c| is_vowel(c)),
            _ => false,
        };
        acronym.then_some(start)
    }

    /// Sets the action of word `k` in `mode`, with a capital for a name after a title or initials.
    fn act(&mut self, k: usize, mode: Mode) {
        if self.actions[k] == Action::Covered {
            return;
        }
        let mut action = self.action(k, mode);
        let after_initials = k > 0
            && self.in_initials(k - 1)
            && self.actions[k - 1] != Action::Covered
            && self.gap(k - 1).contains(&' ');
        let name = (self.title_before == Some(k) || after_initials)
            && self.words[k].letters >= 2
            && !self.is_numeral(k);
        if name && matches!(action, Action::Lower | Action::Keep | Action::Common { .. }) {
            action = Action::Capitalize;
        }
        self.actions[k] = action;
    }

    fn action(&mut self, k: usize, mode: Mode) -> Action {
        let word = self.text(k);
        let folded = lower(&word);
        if self.is_currency_code(k) {
            return Action::Keep;
        }
        let start = self.words[k].start;
        let abbreviation = self
            .abbreviation(start, self.sentences[k] == k)
            .filter(|(end, _)| !self.chars[start..*end].iter().any(|c| c.is_lowercase()));
        if let Some((end, abbreviation)) = abbreviation {
            let mut next = k + 1;
            while next < self.words.len() && self.words[next].start < end {
                self.actions[next] = Action::Covered;
                next += 1;
            }
            if abbreviation.kind == AbbreviationKind::Title {
                self.title_before = Some(next);
            }
            return Action::Abbreviation {
                end,
                written: abbreviation.written,
            };
        }
        let before_reference = self.before_reference(k);
        if before_reference.is_some() {
            let book = self
                .data
                .books
                .iter()
                .chain(self.data.book_abbreviations.iter().map(|(a, _)| a))
                .find(|book| lower(book) == folded);
            if let Some(book) = book {
                return Action::Word(book);
            }
        }
        let after_number = self.after_number(k);
        let by_number = after_number || self.before_number(k);
        let month = self
            .data
            .months
            .iter()
            .chain(self.data.short_months.iter().map(|(short, _)| short))
            .find(|m| !m.is_empty() && lower(m) == folded);
        let near_number = by_number
            || self
                .neighbour(k, -1)
                .and_then(|j| self.neighbour(j, -1))
                .is_some_and(|j| self.chars[self.words[j].start].is_ascii_digit());
        // "DEC. 25": an abbreviated month before its day.
        let before_day = self.words.get(k + 1).is_some_and(|next| {
            self.sentences[k + 1] == self.sentences[k]
                && self.gap(k + 1) == ['.', ' ']
                && self.chars[next.start].is_ascii_digit()
        });
        if let Some(month) = month
            && (near_number || before_day)
        {
            return Action::Word(month);
        }
        let noun = self
            .data
            .ordinal_period_nouns
            .iter()
            .find(|noun| lower(noun) == folded);
        if let Some(noun) = noun {
            return Action::Word(noun);
        }
        if after_number && self.data.capitals_after_number.contains(&folded.as_str()) {
            return Action::Keep;
        }
        let first_part = folded.split(JOINERS).next().unwrap_or_default();
        if self.data.capitalized.contains(&first_part) {
            return Action::Capitalize;
        }
        if let Some(action) = self.numeral(k, &word, &folded, mode) {
            return action;
        }
        if self.before_verse(k) {
            return Action::Capitalize;
        }
        if mode == (Mode::Alone { common: true })
            && self.counts(k)
            && let Some((start, written)) = self.common(k)
        {
            return Action::Common { start, written };
        }
        let alone = matches!(mode, Mode::Alone { .. });
        if alone && looks_like_numeral(&word) {
            return Action::Keep;
        }
        if before_reference == Some(':') && !alone && !self.before_time(k) {
            return Action::Capitalize;
        }
        let century = self.data.century;
        let after_numeral = self.neighbour(k, -1).is_some_and(|j| {
            matches!(self.actions[j], Action::Numeral { .. })
                || (self.actions[j] == Action::Keep && self.is_numeral(j))
        });
        if !century.is_empty() && folded.starts_with(century) && after_numeral {
            return Action::Lower;
        }
        if mode == Mode::Sentence
            && after_number
            && folded.chars().count() >= 2
            && let Some((symbol, _)) = self.data.units.iter().find(|(symbol, _)| {
                symbol
                    .chars()
                    .flat_map(char::to_lowercase)
                    .eq(folded.chars())
            })
        {
            return Action::Word(symbol);
        }
        let w = &self.words[k];
        if w.letters == 1 {
            let initial = self.chars.get(w.end) == Some(&'.')
                && self.words.get(k + 1).is_some_and(|next| {
                    next.case == Case::Capitals && !self.chars[w.end..next.start].contains(&'\n')
                });
            return if alone || initial {
                Action::Keep
            } else {
                Action::Lower
            };
        }
        if self.is_spelled(k) {
            return Action::Keep;
        }
        match (mode, self.is_long(k)) {
            (Mode::Sentence, _) | (Mode::Phrase { inside: true }, false) => Action::Lower,
            (_, true) => Action::Capitalize,
            (Mode::Alone { .. } | Mode::Phrase { inside: false }, false) => Action::Keep,
        }
    }

    /// A currency code the scanner reads after an amount ("FCFA", "F CFA").
    fn is_currency_code(&self, k: usize) -> bool {
        let start = self.words[k].start;
        CURRENCY_CODES.iter().any(|(code, _)| {
            let end = start + code.chars().count();
            self.chars
                .get(start..end)
                .is_some_and(|window| window.iter().copied().eq(code.chars()))
                && !self.chars.get(end).is_some_and(|c| c.is_alphanumeric())
        })
    }

    /// A number with the suffix of an ordinal, an hour or a unit, in capitals: "1ER", "4TH",
    /// "9H", "12H30", "10KM".
    fn is_number_with_suffix(&self, k: usize) -> bool {
        let word = &self.chars[self.words[k].start..self.words[k].end];
        let digits: String = word.iter().take_while(|c| c.is_ascii_digit()).collect();
        let rest = &word[digits.len()..];
        let suffix: String = rest.iter().take_while(|c| c.is_uppercase()).collect();
        let after = &rest[suffix.chars().count()..];
        if digits.is_empty() || suffix.is_empty() || !after.iter().all(char::is_ascii_digit) {
            return false;
        }
        let suffix = suffix.to_lowercase();
        if !after.is_empty() {
            return self.data.hours_word && suffix == "h" && after.len() == 2;
        }
        (self.data.hours_word && suffix == "h")
            || (suffix.chars().count() >= 2 && self.data.unit(&suffix).is_some())
            || self.lang.ordinal_with_suffix(&digits, &suffix).is_some()
    }

    /// The abbreviation of the language written at `start` in any case ("MR.", "Z. B.", "MME"),
    /// and where it ends. Of those written alike, the one written exactly so, else one with a
    /// capital at the start of a sentence (`capital`). Not a word of one or two letters without a
    /// period ("ME" is a French word, not "Me").
    fn abbreviation(&self, start: usize, capital: bool) -> Option<(usize, &'static Abbreviation)> {
        let mut found: Option<(usize, &'static Abbreviation)> = None;
        for abbreviation in self.data.abbreviations {
            let written = abbreviation.written;
            let letters = letters(written);
            if letters < 2 || (letters == 2 && !written.contains('.')) {
                continue;
            }
            let end = start + written.chars().count();
            let Some(window) = self.chars.get(start..end) else {
                continue;
            };
            let alike = window
                .iter()
                .zip(written.chars())
                .all(|(&c, w)| c == w || c.to_lowercase().eq(w.to_lowercase()));
            let cut = written.ends_with(char::is_alphanumeric)
                && self.chars.get(end).is_some_and(|c| c.is_alphanumeric());
            if !alike || cut || found.is_some_and(|(found_end, _)| found_end != end) {
                continue;
            }
            let exact = window.iter().copied().eq(written.chars());
            let preferred = capital == written.starts_with(char::is_uppercase);
            let better = match found {
                None => true,
                Some((_, previous)) => {
                    exact
                        || (preferred
                            && capital != previous.written.starts_with(char::is_uppercase))
                }
            };
            if better {
                found = Some((end, abbreviation));
            }
            if exact {
                break;
            }
        }
        found
    }

    /// The separator of the chapter and verse after word `k` ("JEAN 3:16", "JEAN 3.16"), where
    /// the scanner reads a reference after a capitalized name.
    fn before_reference(&self, k: usize) -> Option<char> {
        let next = &self.words[self.neighbour(k, 1)?];
        let chapter = &self.chars[next.start..next.end];
        let separator = *self.chars.get(next.end)?;
        let verse = self.chars.get(next.end + 1)?;
        (chapter.iter().all(char::is_ascii_digit)
            && matches!(separator, ':' | '.')
            && verse.is_ascii_digit())
        .then_some(separator)
    }

    /// Whether a time follows word `k` ("AT 3:30"), rather than a chapter and verse that cannot be
    /// one ("BARUCH 3:5", "PSALM 119:105").
    fn before_time(&self, k: usize) -> bool {
        self.neighbour(k, 1).is_some_and(|next| self.is_time(next))
    }

    /// Whether word `k` is the hours of a time ("3" in "3:30").
    fn is_time(&self, k: usize) -> bool {
        let digits = |from: usize| -> String {
            self.chars[from..]
                .iter()
                .take_while(|c| c.is_ascii_digit())
                .collect()
        };
        let hours = digits(self.words[k].start);
        let minutes = digits(self.words[k].end + 1);
        hours.parse::<u32>().is_ok_and(|h| h <= 24)
            && minutes.len() == 2
            && minutes.parse::<u32>().is_ok_and(|m| m < 60)
    }

    /// Whether word `k` is a book of the language, whole or abbreviated, before its chapter and
    /// verse: the start of a book name ("ROM" for "Romans", "RÖM" for "Römer", "AP" for
    /// "Apocalipsis"), followed after a space or the period of an abbreviation by digits, a colon
    /// and a verse ("ROM. 8:3", "MAL. 4:6", "AP 22:18", "ROM. 4: 11"). Without a period, a common
    /// word before a time stays a word ("DE 10:30" in Spanish), and words that start no book
    /// ("USA 3:2", "FBI. 3:15") are left to the other rules.
    fn before_verse(&self, k: usize) -> bool {
        let Some(next) = self.words.get(k + 1) else {
            return false;
        };
        let word: String = unaccented(&self.text(k)).collect();
        if self.words[k].letters < 2
            || !self
                .data
                .books
                .iter()
                .chain(self.data.book_abbreviations.iter().map(|(a, _)| a))
                .any(|book| unaccented(book).collect::<String>().starts_with(&word))
        {
            return false;
        }
        let gap = self.gap(k + 1);
        let abbreviated = gap.first() == Some(&'.');
        let gap = if abbreviated { &gap[1..] } else { gap };
        !gap.is_empty()
            && gap.iter().all(|c| *c == ' ')
            && self.chars[next.start..next.end]
                .iter()
                .all(char::is_ascii_digit)
            && self.chars.get(next.end) == Some(&':')
            && (abbreviated && self.chars.get(next.end + 1) == Some(&' ')
                || self
                    .chars
                    .get(next.end + 1)
                    .is_some_and(char::is_ascii_digit))
            && (abbreviated || !self.is_time(k + 1) || self.common(k).is_none())
    }

    /// Whether word `k` follows a number ("10 KM", "25. JULI").
    fn after_number(&self, k: usize) -> bool {
        let Some(previous) = k.checked_sub(1) else {
            return false;
        };
        let word = &self.words[previous];
        let gap = self.gap(k);
        let gap = gap.strip_prefix(&['.']).unwrap_or(gap);
        self.chars[word.start..word.end]
            .iter()
            .all(char::is_ascii_digit)
            && !gap.is_empty()
            && gap.iter().all(|c| *c == ' ')
    }

    /// Whether a number follows word `k` ("JULY 4").
    fn before_number(&self, k: usize) -> bool {
        self.neighbour(k, 1)
            .is_some_and(|j| self.chars[self.words[j].start].is_ascii_digit())
    }

    /// What becomes of a Roman numeral, or `None` when word `k` is none. One with the suffix of an
    /// ordinal needs a suffix the language gives its value ("IER", "IIE", not "IVRE" or "VER"),
    /// and the word for century after it ("XXE SIÈCLE"), a name before the first ("FRANÇOIS IER";
    /// later ones go without a suffix, "LOUIS XIV"), or, in capitals, a short word before it and a
    /// word after it, as a determiner and its noun ("LA VE RÉPUBLIQUE", not "XIE JINPING", "LE
    /// PRÉSIDENT XIE JINPING" or "SON IRE, ÉTAIT"), without reading as a word itself ("EEN VIDE
    /// BOVEN").
    fn numeral(&mut self, k: usize, word: &str, folded: &str, mode: Mode) -> Option<Action> {
        let w = &self.words[k];
        if w.letters != w.end - w.start {
            return None;
        }
        let alone = matches!(mode, Mode::Alone { .. });
        let century = self.data.century;
        let next = self.neighbour(k, 1).map(|j| lower(&self.text(j)));
        let before_century =
            !century.is_empty() && next.is_some_and(|next| next.starts_with(century));
        let previous = self.neighbour(k, -1);
        let after_ruler = previous.is_some_and(|j| self.lang.is_regnal_name(&self.text(j)));
        let word_of_language = self.data.roman_words.contains(&folded) && !after_ruler;
        let Some(value) = roman_value(word) else {
            let (value, suffix) = self.suffixed_numeral(k)?;
            let name = previous.is_some_and(|j| match self.words[j].case {
                Case::Lower => self.chars[self.words[j].start].is_uppercase(),
                Case::Capitals => !alone && self.is_long(j),
                Case::Caseless => false,
            });
            let before_word = self
                .neighbour(k, 1)
                .is_some_and(|j| self.words[j].letters > 0);
            let after_short_word = previous.is_some_and(|j| {
                !self.is_long(j) && self.abbreviation(self.words[j].start, false).is_none()
            });
            let before_noun = !alone && before_word && after_short_word && !reads_as_word(word);
            let first_of_a_name = (name || after_ruler) && value == 1;
            let context = (first_of_a_name || before_noun) && !word_of_language;
            return (context || before_century).then_some(Action::Numeral { suffix });
        };
        if alone {
            return Some(Action::Keep);
        }
        let previous_word = previous.map(|j| lower(&self.text(j)));
        let after_noun = previous_word.as_deref().is_some_and(|p| {
            (!century.is_empty() && p == century) || self.data.counting_nouns.contains(&p)
        });
        if after_noun || before_century {
            return Some(Action::Keep);
        }
        let name = previous
            .filter(|&j| self.words[j].letters >= 2 && self.words[j].case != Case::Caseless);
        if let Some(name) = name
            && (w.letters >= 2 || after_ruler)
            && value <= 39
            && !word_of_language
        {
            if matches!(self.actions[name], Action::Keep | Action::Lower) {
                self.actions[name] = if self.words[name].case == Case::Capitals {
                    Action::Capitalize
                } else {
                    Action::Keep
                };
            }
            return Some(Action::Keep);
        }
        None
    }

    /// A word in capitals in lowercase, but for a name after an initial ("O'Brien").
    fn lowered(&self, word: &str) -> String {
        let lower = lower(word);
        match lower.split_inclusive(APOSTROPHES).collect::<Vec<_>>()[..] {
            [initial, name]
                if letters(initial) == 1
                    && !self
                        .data
                        .elisions
                        .contains(&initial.trim_end_matches(APOSTROPHES))
                    && letters(name) >= 4 =>
            {
                format!("{initial}{}", self.lang.capitalize(name))
            }
            _ => lower,
        }
    }

    /// A word in capitals as a name: "Jésus-Christ", "l'Éternel", "dell'Uomo", "O'Brien", "Don't",
    /// "I'm".
    fn capitalized(&self, word: &str) -> String {
        let lower = lower(word);
        let parts: Vec<&str> = lower.split_inclusive(JOINERS).collect();
        let mut out = String::with_capacity(lower.len());
        let mut capitalized = false;
        for (i, part) in parts.iter().enumerate() {
            let body = part.trim_end_matches(JOINERS);
            let joiner = &part[body.len()..];
            let capital = if capitalized {
                let after_initial =
                    parts[i - 1].ends_with(APOSTROPHES) && letters(parts[i - 1]) == 1;
                let after_hyphen = !parts[i - 1].ends_with(APOSTROPHES);
                (after_hyphen || after_initial) && letters(body) >= 3
            } else {
                let elided = joiner.ends_with(APOSTROPHES)
                    && self.data.elisions.contains(&body)
                    && parts.get(i + 1).is_some_and(|next| letters(next) >= 3);
                !elided
            };
            if capital {
                out.push_str(&self.lang.capitalize(body));
                capitalized = true;
            } else {
                out.push_str(body);
            }
            out.push_str(joiner);
        }
        out
    }

    fn output(&self) -> String {
        let mut out = String::with_capacity(self.chars.len() + 8);
        let mut i = 0;
        for (k, action) in self.actions.iter().enumerate() {
            let word = &self.words[k];
            let starts_sentence = self.sentences[k] == k;
            let (end, written) = match action {
                Action::Keep | Action::Covered => continue,
                Action::Abbreviation { end, written } => (*end, written.to_string()),
                Action::Word(written) => (word.end, written.to_string()),
                Action::Lower => (word.end, self.lowered(&self.text(k))),
                Action::Capitalize => (word.end, self.capitalized(&self.text(k))),
                Action::Acronym { start } => {
                    let elision: String = self.chars[word.start..*start].iter().collect();
                    let acronym: String = self.chars[*start..word.end].iter().collect();
                    (word.end, format!("{}{acronym}", lower(&elision)))
                }
                Action::Common { start, written } => {
                    let elision: String = self.chars[word.start..*start].iter().collect();
                    let apostrophe = self.chars[*start..word.end]
                        .iter()
                        .find(|c| APOSTROPHES.contains(c));
                    let written = match apostrophe {
                        Some(&c) => written.replace('\'', &c.to_string()),
                        None => written.to_string(),
                    };
                    (word.end, format!("{}{written}", lower(&elision)))
                }
                Action::Numeral { suffix } => {
                    let text = self.text(k);
                    let stem = text.chars().count() - suffix.chars().count();
                    let stem: String = text.chars().take(stem).collect();
                    (word.end, format!("{stem}{suffix}"))
                }
            };
            let as_written = matches!(action, Action::Abbreviation { .. } | Action::Numeral { .. });
            let written = if starts_sentence && !as_written {
                self.lang.capitalize(&written)
            } else {
                written
            };
            out.extend(&self.chars[i..word.start]);
            out.push_str(&written);
            i = end;
        }
        out.extend(&self.chars[i..]);
        out
    }
}
