//! Swahili (Africa TTS). Numbers, decimals, percentages, amounts, ranges and abbreviations; times
//! (counted from 6 a.m. in Swahili) and dates stay as written.

use crate::normalize::language::{BASIC, Data, Language, abbreviations};

pub struct Swahili;

static DATA: Data = Data {
    n2words: "sw",
    basic: false,
    point: "nukta",
    minus: "hasi",
    to: "hadi",
    percent: "asilimia",
    abbreviations: abbreviations![
        "Bw." => "Bwana" Title, "Bi." => "Bibi" Title, "Dkt." => "Daktari" Title,
        "k.m." => "kwa mfano" Phrase, "n.k." => "na kadhalika" PhraseEnd,
    ],
    currencies: [
        ["euro", "euro", "senti", "senti"],
        ["dola", "dola", "senti", "senti"],
        ["pauni", "pauni", "peni", "peni"],
        ["faranga CFA", "faranga CFA", "", ""],
    ],
    and: "na",
    number_word: "namba",
    ..BASIC
};

impl Language for Swahili {
    fn data(&self) -> &'static Data {
        &DATA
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
}
