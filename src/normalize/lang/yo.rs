//! Yoruba (Africa TTS). Yoruba counts by twenties with subtraction (45 is "àrùndínláàádọ́ta",
//! fifty less five) and has several ways to say numbers past a hundred (150 is "àádọ́jọ" or
//! "ọgọ́rùn ó lé àádọ́ta"): only whole numbers up to 100 are spelled, through n2words.

use crate::normalize::language::{BASIC, Data, Language};

pub struct Yoruba;

static DATA: Data = Data {
    n2words: "yo",
    max: 100,
    ..BASIC
};

impl Language for Yoruba {
    fn data(&self) -> &'static Data {
        &DATA
    }
}
