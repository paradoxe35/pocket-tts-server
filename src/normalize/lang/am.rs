//! Amharic (Africa TTS), in Ge'ez script as its G2P table reads it: numbers, decimals ("ነጥብ",
//! point) and percentages ("በመቶ", in a hundred), spelled by n2words.

use crate::normalize::language::{BASIC, Data, Language};

pub struct Amharic;

static DATA: Data = Data {
    n2words: "am-ET",
    point: "ነጥብ",
    percent: "በመቶ",
    ..BASIC
};

impl Language for Amharic {
    fn data(&self) -> &'static Data {
        &DATA
    }
}
