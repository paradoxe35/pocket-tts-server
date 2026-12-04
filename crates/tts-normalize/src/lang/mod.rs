//! The languages, one module each, and the registry that finds one by language code.

mod am;
mod de;
mod en;
mod es;
mod fr;
mod ha;
mod it;
mod nl;
mod pt;
mod sw;
mod ti;
mod yo;

use crate::SupportLevel::{self, Full, Partial};
use crate::language::Language;

pub(crate) struct Entry {
    /// The ISO 639-1 code.
    code: &'static str,
    /// Its other codes (ISO 639-3).
    aliases: &'static [&'static str],
    pub(crate) language: &'static dyn Language,
    pub(crate) level: SupportLevel,
}

const fn entry(
    code: &'static str,
    aliases: &'static [&'static str],
    language: &'static dyn Language,
    level: SupportLevel,
) -> Entry {
    Entry {
        code,
        aliases,
        language,
        level,
    }
}

static LANGUAGES: [Entry; 12] = [
    entry("en", &[], &en::English, Full),
    entry("fr", &[], &fr::French, Full),
    entry("de", &[], &de::German, Full),
    entry("es", &[], &es::Spanish, Full),
    entry("it", &[], &it::Italian, Full),
    entry("pt", &[], &pt::Portuguese, Full),
    entry("nl", &[], &nl::Dutch, Full),
    entry("sw", &["swh"], &sw::Swahili, Partial),
    entry("am", &["amh"], &am::Amharic, Partial),
    entry("ha", &["hau"], &ha::Hausa, Partial),
    entry("yo", &["yor"], &yo::Yoruba, Partial),
    entry("ti", &["tir"], &ti::Tigrinya, Partial),
];

/// The ISO 639-1 codes, in the order of `LANGUAGES`.
pub(crate) static CODES: [&str; LANGUAGES.len()] = {
    let mut codes = [""; LANGUAGES.len()];
    let mut i = 0;
    while i < codes.len() {
        codes[i] = LANGUAGES[i].code;
        i += 1;
    }
    codes
};

/// The language of a code (`"fr"`, `"fr-FR"`, `"FR"`, `"swh"`), matched on its base, if it has a
/// normalizer.
pub(crate) fn get(code: &str) -> Option<&'static Entry> {
    let base = code.split(['-', '_']).next()?.to_ascii_lowercase();
    LANGUAGES
        .iter()
        .find(|entry| entry.code == base || entry.aliases.contains(&base.as_str()))
}
