//! Street types in addresses, read as words: "123 Main St., Apt. 4" is "one hundred twenty-three
//! Main Street, apartment four", "5th Ave." is "fifth Avenue", "Hauptstr. 5" is "Hauptstraße
//! fünf", "12 av. de la Gare" is "douze avenue de la Gare", "C/ Mayor" is "calle Mayor".
//!
//! A type after the name (`Data::streets_after`) is read after an ordinal ("5th Ave.", not "3 Dr.
//! visits") or a capitalized word that does not start the sentence ("on Oak Dr.", "123 Main St.",
//! but "Ask Dr." stays), before punctuation or the end. Without its period it is not read before a
//! word ("Hartford Ct and", "Gounod Ave Maria"), and a title ("St.", "Dr.") is not read before a
//! capitalized word ("St. John", "Dr. Smith"). Its period stays where it may end the sentence,
//! before the end or a capital past spaces, closing quotes and brackets ("on Oak Ave. Then" is "on
//! Oak Avenue. Then"), and goes elsewhere. A type at the end of a name (`Data::street_suffixes`)
//! needs a period, a stem of three letters or more that does not end like a Latin one
//! ("Bahnhofstr.", "Neustr.", not "Instr.", "Konstr.", "Industr.", "Registr.") and no lowercase
//! word after it. A type before the name (`Data::streets_before`) is read before a capitalized word
//! that is not an acronym or a word of `Data::street_stops`, or before a word of
//! `Data::street_links` ("av. de la Gare", not "50 av. notre ère", "63 av. Jésus-Christ" or "c/
//! IVA"); one written in lowercase without a period ("bd", "c/") needs a house number before it or
//! after the name ("12 bd Voltaire", "c/ Mayor 5", not "une bd Marvel" or "Pagos c/ Tarjeta"), and
//! one ending with a period before a capitalized word needs a house number before it, as the period
//! may end the sentence ("12 bd. Voltaire", not "une bd. Elle est belle" or "la Pza. Luego").

use crate::language::AbbreviationKind;
use crate::{Match, Scanner, is_space};

impl Scanner<'_> {
    pub(crate) fn street(&self, i: usize) -> Option<Match> {
        self.type_before_name(i).or_else(|| self.type_after_name(i))
    }

    fn type_before_name(&self, i: usize) -> Option<Match> {
        for (written, spoken) in self.data.streets_before {
            if !self.starts_with(i, written) {
                continue;
            }
            let end = i + written.chars().count();
            let next = self.next_word(end);
            let acronym = next.chars().count() > 1 && !next.chars().any(char::is_lowercase);
            let name = (next.chars().next().is_some_and(char::is_uppercase) && !acronym)
                || self.data.street_links.contains(&next.as_str());
            let marked = written.contains('.') || written.starts_with(char::is_uppercase);
            let numbered = self.after_number(i) || self.number_after_name(end);
            let ends = written.ends_with('.')
                && next.starts_with(char::is_uppercase)
                && !self.after_number(i);
            let stop = self.data.street_stops.contains(&next.as_str());
            if name && !stop && !ends && (marked || numbered) {
                return Match::new(end, spoken.to_string());
            }
        }
        None
    }

    /// Whether a house number follows the name of a street after its type at `end`, within three
    /// words and a comma ("c/ Mayor 5", "c/ de Alcalá, 3").
    fn number_after_name(&self, end: usize) -> bool {
        let mut j = end;
        for _ in 0..4 {
            if !self.char(j).is_some_and(is_space) {
                return false;
            }
            if self.digit(j + 1) {
                return true;
            }
            j = self.run_end(j + 1, char::is_alphabetic);
            j += usize::from(self.char(j) == Some(','));
        }
        false
    }

    fn type_after_name(&self, i: usize) -> Option<Match> {
        let end = self.run_end(i, char::is_alphabetic);
        let word = &self.chars[i..end];
        let same = |written: &str| written.chars().eq(word.iter().copied());
        if let Some((written, spoken)) = self.data.streets_after.iter().find(|(w, _)| same(w))
            && (self.after_ordinal(i) || self.after_name(i))
        {
            let title = self.data.abbreviations.iter().any(|a| {
                a.kind == AbbreviationKind::Title && a.written.strip_suffix('.') == Some(written)
            });
            let (stop, period) = self.street_end(end, title)?;
            return Match::new(stop, format!("{spoken}{period}"));
        }
        if self.char(end) != Some('.') || !word.first().is_some_and(|c| c.is_uppercase()) {
            return None;
        }
        for (suffix, spoken) in self.data.street_suffixes {
            let length = suffix.chars().count();
            let Some(stem) = word.len().checked_sub(length).map(|n| &word[..n]) else {
                continue;
            };
            if !suffix.chars().eq(word[stem.len()..].iter().copied()) || !street_stem(stem) {
                continue;
            }
            let lowercase = self.char(end + 1).is_some_and(is_space)
                && self.char(end + 2).is_some_and(char::is_lowercase);
            if lowercase {
                return None;
            }
            let (stop, period) = self.street_end(end, false)?;
            let name: String = stem.iter().collect();
            return Match::new(stop, format!("{name}{spoken}{period}"));
        }
        None
    }

    /// Where a street type that ends at `end` ends with its period, and the period it keeps.
    fn street_end(&self, end: usize, title: bool) -> Option<(usize, &'static str)> {
        let period = self.char(end) == Some('.');
        let after = end + usize::from(period);
        if !self.is_end(after) {
            return None;
        }
        let word = self.run_end(after, char::is_whitespace);
        if word > after && self.char(word).is_some_and(char::is_alphanumeric) {
            let capital = self.chars[word].is_uppercase();
            if !period || (title && capital) {
                return None;
            }
        }
        let closed = self.run_end(after, |c| c.is_whitespace() || CLOSERS.contains(c));
        let ends = closed >= self.chars.len() || self.chars[closed].is_uppercase();
        Some((after, if period && ends { "." } else { "" }))
    }

    /// The start of the word one space before `i`.
    fn word_before(&self, i: usize) -> Option<usize> {
        if i < 2 || !is_space(self.chars[i - 1]) {
            return None;
        }
        let mut start = i - 1;
        while start > 0 && !self.chars[start - 1].is_whitespace() {
            start -= 1;
        }
        (start < i - 1).then_some(start)
    }

    /// Whether the word before `i` is a number ("12 bd", "5th Ave.").
    fn after_number(&self, i: usize) -> bool {
        self.word_before(i).is_some_and(|start| self.digit(start))
    }

    /// Whether the word before `i` is an ordinal ("5th Ave.", not "3 Dr. visits").
    fn after_ordinal(&self, i: usize) -> bool {
        self.word_before(i)
            .is_some_and(|start| self.digit(start) && self.chars[i - 2].is_alphabetic())
    }

    /// Whether the word before `i` is a capitalized name that does not start the sentence, or
    /// follows a number ("on Oak Dr.", "123 Main St.").
    fn after_name(&self, i: usize) -> bool {
        let Some(start) = self.word_before(i) else {
            return false;
        };
        let name = &self.chars[start..i - 1];
        name[0].is_uppercase()
            && name.iter().all(|c| c.is_alphabetic())
            && (!self.sentence_start(start) || self.after_number(start))
    }
}

/// Characters that close a sentence after its period: a street type before them may end it.
const CLOSERS: &str = "\"'”’»)]";

/// Whether `stem` may be the name before a German or Dutch "-str." ("Haupt", "Linden", "Stein"):
/// three letters or more, not ending like the Latin stems of other words with "-str."
/// ("Konstr.", "Demonstr.", "Adminstr.", "Industr.", "Registr.", "Ministr.").
fn street_stem(stem: &[char]) -> bool {
    let ends = |tail: &str| {
        stem.len() >= tail.len()
            && tail
                .chars()
                .eq(stem[stem.len() - tail.len()..].iter().copied())
    };
    let latin = ends("on")
        || ends("gi")
        || ends("ni")
        || (ends("in") && !ends("ein"))
        || (ends("u") && !ends("eu") && !ends("au"));
    stem.len() >= 3 && !latin
}
