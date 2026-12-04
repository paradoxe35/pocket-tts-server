//! Amharic (Africa TTS), in Ge'ez script as its G2P table reads it: numbers, decimals ("ነጥብ",
//! point) and percentages ("በመቶ", in a hundred), spelled by n2words: the multiplier before
//! "መቶ" (hundred), "ሺ" (thousand) and "ሚሊዮን" (million), the parts side by side, "አንድ" (one)
//! said before a lone hundred or thousand ("አንድ ሺ ዘጠኝ መቶ ስልሳ አምስት", 1965), as
//! https://www.languagesandnumbers.com/how-to-count-in-amharic/en/amh/ gives them ("አንድ" there is
//! optional, and "ሺ" a spelling of "ሺህ").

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
