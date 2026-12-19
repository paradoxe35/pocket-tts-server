//! Email addresses, links, handles, hashtags, versions and file names, read with the words of
//! `Data::link_words`: "first.last@mail.com" is "first dot last at mail dot com",
//! "https://www.example.org/a-b?c=1" is "w w w dot example dot org slash a dash b", "@jane_doe" is
//! "at jane underscore doe", "#JeSuisLà" is "hashtag Je Suis Là", "v2.3.1" is "version two point
//! three point one" and "report.pdf" is "report dot PDF".
//!
//! The scheme ("https://"), the query and the fragment ("?c=1", "#top") are not read: a listener
//! cannot type them back. A domain without a scheme, "www." or "@" needs one of `BARE_DOMAINS`
//! ("example.com", "service-public.fr/contact", not "it.it" or "Node.js"); a file name needs one of
//! `FILE_EXTENSIONS`. Letters stay as written (a link in capitals is lowercased: "JOHN@MAIL.COM" is
//! "john at mail dot com"), a hashtag or a handle is split before each capital that follows a
//! lowercase letter, and digits are read as a number up to four of them ("mail2you", "jean1985") or
//! one by one after a zero or past four ("06123", "1234567"). A period, comma, question mark or
//! bracket after one is punctuation, never part of it ("example.com." ends a sentence), and
//! anything else in it ("user@@mail.com", "a.com/%20", "@john.doe") leaves it as written. A bare
//! domain ending in a capital and lowercase letters is a sentence after a missing space ("hello.Com
//! is"), a label with an apostrophe is no domain ("Don't.com"), and a token of more than `LONGEST`
//! characters stays as written. One letter before the two of a country is an abbreviation, no
//! domain ("P.za", the Italian "piazza"; but "x.com").

use crate::{Match, Scanner};

/// The domain endings read without a scheme, "www." or "@": none is a word of the languages, so a
/// missing space after a period ("did it.it was") stays text.
const BARE_DOMAINS: [&str; 18] = [
    "com", "org", "net", "edu", "gov", "info", "fr", "uk", "nl", "pt", "ch", "cd", "sn", "ke",
    "tz", "ng", "za", "br",
];

/// Whether `token` ends with a domain of `BARE_DOMAINS` in any case, before punctuation
/// ("EXAMPLE.COM."), and is no abbreviation of a letter and a country's ending ("P.za").
pub(crate) fn bare_domain(token: &[char]) -> bool {
    let mut end = token.len();
    while end > 0 && TRAILING.contains(token[end - 1]) {
        end -= 1;
    }
    let token = &token[..end];
    let Some(dot) = token.iter().rposition(|&c| c == '.') else {
        return false;
    };
    let ending = &token[dot + 1..];
    let lowercase: String = ending.iter().flat_map(|c| c.to_lowercase()).collect();
    dot > 0
        && token[dot - 1].is_alphanumeric()
        && !token.iter().any(|c| matches!(c, '\'' | '’'))
        && one_case(ending)
        && !(dot == 1 && token[0].is_alphabetic() && ending.len() == 2)
        && BARE_DOMAINS.contains(&lowercase.as_str())
}

/// Whether the letters of `part` are all lowercase or all capitals: a domain ending in
/// "Com" is a sentence after a missing space ("hello.Com is").
fn one_case(part: &[char]) -> bool {
    part.iter().all(|c| !c.is_uppercase()) || part.iter().all(|c| !c.is_lowercase())
}

/// The file extensions read after a name, in capitals ("report.pdf" is "report dot PDF").
const FILE_EXTENSIONS: [&str; 26] = [
    "txt", "pdf", "doc", "docx", "odt", "rtf", "xls", "xlsx", "ods", "ppt", "pptx", "odp", "csv",
    "jpg", "jpeg", "png", "gif", "svg", "mp3", "mp4", "wav", "html", "json", "xml", "exe", "js",
];

const SCHEMES: [&str; 2] = ["https://", "http://"];

/// The most characters of a link, an email address or a file name read; a longer one stays as
/// written, so that a long text without spaces is read in linear time.
const LONGEST: usize = 256;

/// The directives of C, written like hashtags ("#include <stdio.h>").
const DIRECTIVES: [&str; 10] = [
    "include", "define", "undef", "if", "ifdef", "ifndef", "else", "elif", "endif", "pragma",
];

/// Characters that end a link as punctuation when nothing of the link follows them.
const TRAILING: &str = ".,;:!?)]}>\"'»”’…";

impl Scanner<'_> {
    /// An email address, a link, a handle, a hashtag, a version or a file name at `i`.
    pub(crate) fn link(&self, i: usize) -> Option<Match> {
        if self.data.link_words[0].is_empty() {
            return None;
        }
        match self.chars[i] {
            '@' => self.handle(i),
            '#' => self.hashtag(i),
            'v' if self.digit(i + 1) => self.version(i + 1, true),
            c if c.is_ascii_digit()
                && self
                    .previous_word(i)
                    .eq_ignore_ascii_case(self.data.version[0]) =>
            {
                self.version(i, false)
            }
            c if c.is_alphanumeric() => {
                let token = self.chars[i..]
                    .iter()
                    .take(LONGEST + 1)
                    .take_while(|c| !c.is_whitespace())
                    .count();
                if token > LONGEST {
                    return None;
                }
                let stop = i + token;
                let token = &self.chars[i..stop];
                if token.contains(&'@') {
                    self.address(i, stop)
                } else if token
                    .windows(2)
                    .any(|w| w[0] == '.' && w[1].is_alphanumeric())
                {
                    self.address(i, stop).or_else(|| self.file_name(i))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// "@jane_doe": a handle of letters, digits and underscores, with a letter.
    fn handle(&self, i: usize) -> Option<Match> {
        let end = self.run_end(i + 1, |c| c.is_alphanumeric() || c == '_');
        let name = &self.chars[i + 1..end];
        if !name.iter().any(|c| c.is_alphabetic()) || !self.is_end(end) {
            return None;
        }
        let spoken = self.link_part(name, true)?;
        Match::new(end, format!("{} {spoken}", self.data.link_words[0]))
    }

    /// "#JeSuisLà": a hashtag of letters and digits that starts with a letter, not "#1", "C#", a
    /// colour ("#fff", "#FF5733") or a directive of C ("#include").
    fn hashtag(&self, i: usize) -> Option<Match> {
        if !self.char(i + 1).is_some_and(char::is_alphabetic) || self.data.hashtag.is_empty() {
            return None;
        }
        let end = self.run_end(i + 1, char::is_alphanumeric);
        let tag = &self.chars[i + 1..end];
        let colour = matches!(tag.len(), 3 | 6) && tag.iter().all(char::is_ascii_hexdigit);
        let directive = DIRECTIVES.iter().any(|d| d.chars().eq(tag.iter().copied()));
        if colour || directive || !self.is_end(end) {
            return None;
        }
        let spoken = self.link_part(&self.chars[i + 1..end], true)?;
        Match::new(end, format!("{} {spoken}", self.data.hashtag))
    }

    /// "v2.3.1", or "2.3.1" after the word of a version: numbers joined by periods.
    fn version(&self, i: usize, letter: bool) -> Option<Match> {
        let [word, between] = self.data.version;
        if word.is_empty() {
            return None;
        }
        let mut parts = Vec::new();
        let mut j = i;
        loop {
            let digits = self.digits_at(j);
            if digits.is_empty() {
                return None;
            }
            parts.push(self.lang.integer(&digits)?);
            j += digits.len();
            if self.char(j) == Some('.') && self.digit(j + 1) {
                j += 1;
            } else {
                break;
            }
        }
        if parts.len() < 2 || !self.is_end(j) || self.date(i).is_some() {
            return None;
        }
        let spoken = parts.join(&format!(" {between} "));
        let spoken = if letter {
            format!("{word} {spoken}")
        } else {
            spoken
        };
        Match::new(j, spoken)
    }

    /// An email address or a link: "user@mail.com", "https://example.com/a", "www.example.org",
    /// "example.fr/contact".
    fn address(&self, i: usize, stop: usize) -> Option<Match> {
        let [at, dot, slash, ..] = self.data.link_words;
        let token = &self.chars[i..stop];
        let capitals = !token.iter().any(|c| c.is_lowercase());
        let read = |from: usize, to: usize| {
            let part = &self.chars[from..to];
            if capitals {
                let lower: Vec<char> = part.iter().flat_map(|c| c.to_lowercase()).collect();
                self.link_part(&lower, false)
            } else {
                self.link_part(part, false)
            }
        };
        let mut words = Vec::new();
        let mut j = i;
        let mut sure = false;
        let starts = |j: usize, text: &str| {
            (j..)
                .zip(text.chars())
                .all(|(k, c)| self.char(k).is_some_and(|x| x.to_ascii_lowercase() == c))
        };
        if let Some(scheme) = SCHEMES.iter().find(|s| starts(i, s)) {
            j += scheme.len();
            sure = true;
        } else if let Some(local) = token.iter().position(|&c| c == '@') {
            let part = &token[..local];
            let allowed = |c: &char| c.is_alphanumeric() || matches!(c, '.' | '_' | '-' | '+');
            if part.is_empty() || !part.iter().all(allowed) {
                return None;
            }
            words.push(read(i, i + local)?);
            words.push(at.to_string());
            j += local + 1;
            sure = true;
        }
        if starts(j, "www.") {
            words.push(format!("w w w {dot}"));
            j += 4;
            sure = true;
        }
        let mut labels = 0;
        let mut odd = false;
        let mut initial = false;
        let mut last;
        loop {
            let end = self.run_end(j, |c| c.is_alphanumeric() || c == '-');
            if end == j {
                return None;
            }
            if labels > 0 {
                words.push(dot.to_string());
            }
            words.push(read(j, end)?);
            let label = &self.chars[j..end];
            odd |= label.iter().all(char::is_ascii_digit) || (labels > 0 && label.len() == 1);
            initial |= labels == 0 && label.len() == 1 && label[0].is_alphabetic();
            labels += 1;
            last = (j, end);
            j = end;
            if self.char(j) == Some('.') && self.char(j + 1).is_some_and(char::is_alphanumeric) {
                j += 1;
            } else {
                break;
            }
        }
        let ending = &self.chars[last.0..last.1];
        if labels < 2 || ending.len() < 2 || !ending.iter().all(|c| c.is_alphabetic()) {
            return None;
        }
        let cased = one_case(ending) && !(initial && ending.len() == 2);
        let ending: String = ending.iter().flat_map(|c| c.to_lowercase()).collect();
        let bare =
            BARE_DOMAINS.contains(&ending.as_str()) && cased && !self.common_word(&ending) && !odd;
        if !sure && !bare {
            return None;
        }
        while self.char(j) == Some('/') {
            let start = j + 1;
            let mut end = self.run_end(start, |c| {
                c.is_alphanumeric() || matches!(c, '-' | '_' | '.')
            });
            while end > start && self.chars[end - 1] == '.' {
                end -= 1;
            }
            j = end;
            if end == start {
                break;
            }
            words.push(slash.to_string());
            words.push(read(start, end)?);
        }
        if matches!(self.char(j), Some('?' | '#')) {
            let mut end = stop;
            while end > j && TRAILING.contains(self.chars[end - 1]) {
                end -= 1;
            }
            if end > j + 1 {
                j = end;
            }
        }
        if !self.is_end(j) && self.char(j) != Some('>') {
            return None;
        }
        Match::new(j, words.join(" "))
    }

    /// "report.pdf", "Node.js": a name and one of `FILE_EXTENSIONS`, in lowercase or capitals.
    fn file_name(&self, i: usize) -> Option<Match> {
        let end = self.run_end(i, |c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'));
        let mut stop = end;
        while stop > i && self.chars[stop - 1] == '.' {
            stop -= 1;
        }
        let dot = (i..stop).rev().find(|&k| self.chars[k] == '.')?;
        let extension = &self.chars[dot + 1..stop];
        let lowercase: String = extension.iter().flat_map(|c| c.to_lowercase()).collect();
        let cased = extension.iter().all(|c| !c.is_uppercase())
            || extension.iter().all(|c| !c.is_lowercase());
        if dot == i
            || !cased
            || !FILE_EXTENSIONS.contains(&lowercase.as_str())
            || !self.is_end(stop)
        {
            return None;
        }
        let name = self.link_part(&self.chars[i..dot], false)?;
        let upper: Vec<char> = lowercase.to_uppercase().chars().collect();
        let extension = self.link_part(&upper, false)?;
        Match::new(
            stop,
            format!("{name} {} {extension}", self.data.link_words[1]),
        )
    }

    /// Where the characters from `j` that `keep` accepts end.
    pub(crate) fn run_end(&self, j: usize, keep: impl Fn(char) -> bool) -> usize {
        j + self.chars[j.min(self.chars.len())..]
            .iter()
            .take_while(|&&c| keep(c))
            .count()
    }

    /// A part of a link read aloud: letters as written, split before a capital after a lowercase
    /// letter when `camel`, numbers, and the words of ".", "_", "-" and "+".
    fn link_part(&self, part: &[char], camel: bool) -> Option<String> {
        let [_, dot, _, underscore, dash] = self.data.link_words;
        let mut words = Vec::new();
        let mut k = 0;
        while k < part.len() {
            let start = k;
            k += 1;
            if part[start].is_ascii_digit() {
                while k < part.len() && part[k].is_ascii_digit() {
                    k += 1;
                }
                let digits: String = part[start..k].iter().collect();
                words.push(if digits.len() <= 4 {
                    self.lang.integer(&digits)?
                } else {
                    self.lang.digits(&digits)?
                });
            } else if part[start].is_alphabetic() {
                while k < part.len()
                    && part[k].is_alphabetic()
                    && !(camel && part[k].is_uppercase() && part[k - 1].is_lowercase())
                {
                    k += 1;
                }
                words.push(part[start..k].iter().collect());
            } else {
                let word = match part[start] {
                    '.' => dot,
                    '_' => underscore,
                    '-' => dash,
                    '+' => self.data.plus,
                    _ => "",
                };
                if word.is_empty() {
                    return None;
                }
                words.push(word.to_string());
            }
        }
        Some(words.join(" "))
    }
}
