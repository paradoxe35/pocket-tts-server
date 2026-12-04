//! The languages, one module each, and the registry that finds one by model language code.

pub mod am;
pub mod de;
pub mod en;
pub mod es;
pub mod fr;
pub mod ha;
pub mod it;
pub mod nl;
pub mod pt;
pub mod sw;
pub mod ti;
pub mod yo;

use super::language::Language;

/// The normalizer of a model's language code (`"fr"`, `"fr-FR"`, `"swh"`), if there is one.
pub fn get(code: &str) -> Option<&'static dyn Language> {
    let base = code.split(['-', '_']).next()?.to_ascii_lowercase();
    Some(match base.as_str() {
        "en" => &en::English,
        "fr" => &fr::French,
        "de" => &de::German,
        "es" => &es::Spanish,
        "it" => &it::Italian,
        "pt" => &pt::Portuguese,
        "nl" => &nl::Dutch,
        "sw" | "swh" => &sw::Swahili,
        "am" | "amh" => &am::Amharic,
        "ha" | "hau" => &ha::Hausa,
        "yo" | "yor" => &yo::Yoruba,
        "ti" | "tir" => &ti::Tigrinya,
        _ => return None,
    })
}
