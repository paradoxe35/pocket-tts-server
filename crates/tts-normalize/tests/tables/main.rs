//! The table tests and their harness. Each language has a file of table-driven tests built on
//! `check` (what a text becomes), `unchanged` (false-positive guards) and `keeps_sentences`.
//!
//! With `TTS_NORMALIZE_CORPUS=<file>`, every text these tests normalize is written to that file
//! as a JSON line `{"language", "input", "output"}`: the corpus that the WebAssembly parity test
//! replays (`crates/tts-normalize-wasm/tests/parity.test.mjs`).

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

use std::borrow::Cow;
use std::fs::File;
use std::io::Write;
use std::sync::{Mutex, OnceLock};
use tts_normalize::{SupportLevel, support_level, supported_languages};

/// `tts_normalize::normalize`, recording each text in the corpus when one is asked for.
fn normalize<'a>(text: &'a str, language: &str) -> Cow<'a, str> {
    static CORPUS: OnceLock<Option<Mutex<File>>> = OnceLock::new();
    let output = tts_normalize::normalize(text, language);
    let corpus = CORPUS.get_or_init(|| {
        let path = std::env::var_os("TTS_NORMALIZE_CORPUS")?;
        let file = File::create(&path);
        Some(Mutex::new(file.expect("cannot open TTS_NORMALIZE_CORPUS")))
    });
    if let Some(corpus) = corpus {
        let record = serde_json::json!({"language": language, "input": text, "output": output});
        let line = format!("{record}\n");
        corpus.lock().unwrap().write_all(line.as_bytes()).unwrap();
    }
    output
}

/// Asserts that each input normalizes to its expected text, and reports every mismatch at once.
pub fn check(language: &str, cases: &[(&str, &str)]) {
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(input, expected)| {
            let got = normalize(input, language);
            (got != *expected)
                .then(|| format!("  {input:?}\n    expected {expected:?}\n    got      {got:?}"))
        })
        .collect();
    assert!(
        failures.is_empty(),
        "[{language}] {} case(s) failed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// Asserts that each input is left exactly as written (and not even copied).
pub fn unchanged(language: &str, inputs: &[&str]) {
    let failures: Vec<String> = inputs
        .iter()
        .filter_map(|input| match normalize(input, language) {
            Cow::Borrowed(_) => None,
            Cow::Owned(got) => Some(format!("  {input:?}\n    got {got:?}")),
        })
        .collect();
    assert!(
        failures.is_empty(),
        "[{language}] {} input(s) changed:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

/// The sentence ends of a text: `.`, `!`, `?` or `…` before a space or the end.
fn sentence_ends(text: &str) -> usize {
    let chars: Vec<char> = text.chars().collect();
    (0..chars.len())
        .filter(|&i| {
            matches!(chars[i], '.' | '!' | '?' | '…')
                && chars.get(i + 1).is_none_or(|c| c.is_whitespace())
        })
        .count()
}

/// Asserts that normalizing keeps the number of sentence ends, so the sentence splitter cuts the
/// text at the same places (for texts without titles such as "Mr.", whose period is not one).
pub fn keeps_sentences(language: &str, inputs: &[&str]) {
    for input in inputs {
        let got = normalize(input, language);
        assert_eq!(
            sentence_ends(input),
            sentence_ends(&got),
            "[{language}] sentence ends changed: {input:?} -> {got:?}"
        );
    }
}

#[test]
fn languages_without_a_normalizer_are_left_alone() {
    for language in ["ja", "zu", "ig", "xx", ""] {
        unchanged(
            language,
            &[
                "Le 25 juillet 1965, à 12h30, 2,5 %.",
                "Mr. Smith paid $45.99.",
            ],
        );
    }
}

#[test]
fn language_codes_are_matched_on_their_base() {
    for language in ["fr", "fr-FR", "FR", "fr_CA"] {
        check(language, &[("1965", "mille neuf cent soixante-cinq")]);
    }
    check("swh", &[("25%", "asilimia ishirini na tano")]);
    assert!(support_level("en").is_some() && support_level("amh").is_some());
    assert!(support_level("zu").is_none());
}

#[test]
fn supported_languages_and_their_support() {
    assert_eq!(
        supported_languages(),
        [
            "en", "fr", "de", "es", "it", "pt", "nl", "sw", "am", "ha", "yo", "ti"
        ]
    );
    for language in ["en", "fr-FR", "DE", "es_MX", "it", "pt-BR", "nl"] {
        assert_eq!(
            support_level(language),
            Some(SupportLevel::Full),
            "{language}"
        );
    }
    for language in [
        "sw", "swh", "am", "amh", "ha", "hau", "yo", "yor", "ti", "tir",
    ] {
        assert_eq!(
            support_level(language),
            Some(SupportLevel::Partial),
            "{language}"
        );
    }
    for language in ["ja", "zu", "xx", "", "-fr", "fra"] {
        assert_eq!(support_level(language), None, "{language}");
    }
    assert_eq!(SupportLevel::Full.as_str(), "full");
    assert_eq!(SupportLevel::Partial.as_str(), "partial");
}

/// The Brazilian real is read where the language has its words, and never fails elsewhere.
#[test]
fn every_currency_in_every_language() {
    for &language in supported_languages() {
        let read = normalize("R$ 5", language);
        assert!(
            read.starts_with("R$ ") || read == "cinco reais",
            "[{language}] {read}"
        );
    }
    check("pt", &[("R$ 5", "cinco reais")]);
    check("en", &[("R$ 5", "R$ five")]);
}

#[test]
fn text_without_patterns_is_borrowed() {
    unchanged("en", &["", " ", "Hello world.", "No numbers here!"]);
}

#[test]
fn capitals_in_every_language() {
    for &language in supported_languages() {
        if matches!(language, "am" | "ti") {
            unchanged(language, &["ሰላም", "ሰላም ONU"]);
            continue;
        }
        check(
            language,
            &[
                ("KAMA BANANA SANA.", "Kama banana sana."),
                ("kama BANANA sana", "kama Banana sana"),
                ("\"KAMA BANANA!\" (SANAA)", "\"Kama banana!\" (Sanaa)"),
                ("KAMA BANANA\nSANA SANA", "Kama banana\nSana sana"),
            ],
        );
        unchanged(
            language,
            &[
                "kama ONU sana",
                "kama MP3 sana",
                "kama PDFs sana",
                "Kama banana.",
            ],
        );
        keeps_sentences(
            language,
            &[
                "KAMA BANANA. SANA SANA! KAMA? BANANA… SANA.",
                "kama BANANA. SANA sana.",
            ],
        );
    }
}

/// Amounts, dates, units and references read the same in capitals in the languages of Africa
/// TTS, whose front end lowercases the text.
#[test]
fn readings_survive_capitals_in_african_languages() {
    let texts: &[(&str, &[&str])] = &[
        (
            "sw",
            &[
                "Bei ni TSh 5,000 leo.",
                "Tarehe 25/07/1965 alizaliwa.",
                "Soma Yohana 3:16 leo.",
                "Dola $45.99 na 5000 FCFA.",
                "Njia ni 5 km na saa 9:00.",
                "Asilimia 25% ya watu 1,000.",
            ],
        ),
        (
            "ha",
            &[
                "Kashi 25% na mutane 1,000.",
                "Ranar 25/07/1965 aka haife shi.",
                "Karanta Yahaya 3:16 yau.",
                "Naira ₦5,000 da $20.",
                "Tafiya 5 km.",
            ],
        ),
        (
            "yo",
            &[
                "Ìdá 25% àwọn ènìyàn 1,000.",
                "Ọjọ́ 25/07/1965.",
                "Kà Jòhánù 3:16 lónìí.",
                "Owó ₦5,000 àti $20.",
                "Ọ̀nà 5 km.",
            ],
        ),
    ];
    for (language, texts) in texts {
        for text in *texts {
            let capitals = text.to_uppercase();
            assert_eq!(
                normalize(&capitals, language).to_lowercase(),
                normalize(text, language).to_lowercase(),
                "[{language}] {capitals}"
            );
        }
    }
}

/// Words in capitals take time in proportion to the text: four times the text takes less than
/// eight times as long (sixteen if it were quadratic).
#[test]
fn capitals_in_a_long_text_take_linear_time() {
    let time = |language: &str, input: String| {
        let started = std::time::Instant::now();
        std::hint::black_box(tts_normalize::normalize(&input, language));
        started.elapsed()
    };
    for (language, unit) in [
        ("en", "Word,NASA,"),
        ("en", "the GREAT BIG OLD HOUSE "),
        ("fr", "LE SEIGNEUR DES ARMÉES EST LÀ "),
        ("en", "GREAT, BIG, OLD, "),
        ("en", "GREAT (BIG) "),
        ("en", "GREAT, BIG, (OLD) "),
        ("en", "the GREAT, BIG, OLD, "),
        ("en", "the GREAT (BIG) OLD "),
    ] {
        let short = time(language, unit.repeat(1_000));
        let long = time(language, unit.repeat(4_000));
        assert!(
            long < short * 8 + std::time::Duration::from_millis(50),
            "[{language}] {unit:?}: {short:?} for 1,000, {long:?} for 4,000"
        );
    }
}

/// Links take time in proportion to the text, long ones without a space too.
#[test]
fn links_take_linear_time() {
    let time = |language: &str, input: String| {
        let started = std::time::Instant::now();
        std::hint::black_box(tts_normalize::normalize(&input, language));
        started.elapsed()
    };
    for (language, unit) in [
        ("en", "user@mail.com "),
        ("en", "a.b"),
        ("en", "a.com/b"),
        ("fr", "www.a.fr/b?c "),
        ("en", "#Tag @me v1.2 a.pdf "),
        ("en", "on Oak Dr., "),
        ("fr", "12 av. Foch "),
        ("fr", "d'aaaa"),
        ("en", "<a"),
        ("en", "(a.b"),
        ("en", "[a@"),
        ("en", "'a.com"),
        ("en", "a.com/"),
    ] {
        let short = time(language, unit.repeat(1_000));
        let long = time(language, unit.repeat(4_000));
        assert!(
            long < short * 8 + std::time::Duration::from_millis(50),
            "[{language}] {unit:?}: {short:?} for 1,000, {long:?} for 4,000"
        );
    }
}

/// Numbers with spaces, hyphens or points between their groups take time in proportion to the
/// text, however many groups follow each other.
#[test]
fn runs_of_grouped_numbers_take_linear_time() {
    let time = |language: &str, input: String| {
        let started = std::time::Instant::now();
        std::hint::black_box(tts_normalize::normalize(&input, language));
        started.elapsed()
    };
    for (language, unit) in [
        ("en", "1 000 "),
        ("fr", "1 000 "),
        ("sw", "1 000 "),
        ("de", "12 34 "),
        ("en", "12-34-"),
        ("fr", "12.34."),
        ("en", "ID 1-"),
        ("fr", "+33 6 "),
    ] {
        let short = time(language, unit.repeat(1_000));
        let long = time(language, unit.repeat(4_000));
        assert!(
            long < short * 8 + std::time::Duration::from_millis(50),
            "[{language}] {unit:?}: {short:?} for 1,000, {long:?} for 4,000"
        );
    }
}

/// A list of scores takes time in proportion to its length.
#[test]
fn a_long_list_of_scores_takes_linear_time() {
    let time = |count: usize| {
        let input = format!("won {}", "3-1, ".repeat(count));
        let started = std::time::Instant::now();
        let output = tts_normalize::normalize(&input, "en");
        assert!(output.starts_with("won three to one, three to one"));
        started.elapsed()
    };
    let short = time(10_000);
    let long = time(40_000);
    assert!(
        long < short * 8 + std::time::Duration::from_millis(50),
        "{short:?} for 10,000, {long:?} for 40,000"
    );
}

/// A list of numbers with a letter takes time in proportion to its length, with a cue or none.
#[test]
fn a_long_list_of_numbers_with_a_letter_takes_linear_time() {
    let time = |language: &str, input: String| {
        let started = std::time::Instant::now();
        std::hint::black_box(tts_normalize::normalize(&input, language));
        started.elapsed()
    };
    for (language, cue, unit) in [
        ("fr", "", "1A, "),
        ("fr", "n° ", "1A, "),
        ("en", "No. ", "1A and "),
        ("fr", "n° ", "1A,"),
        ("fr", "n° ", "1A-"),
    ] {
        let short = time(language, format!("{cue}{}", unit.repeat(10_000)));
        let long = time(language, format!("{cue}{}", unit.repeat(40_000)));
        assert!(
            long < short * 8 + std::time::Duration::from_millis(50),
            "[{language}] {cue}{unit:?}: {short:?} for 10,000, {long:?} for 40,000"
        );
    }
}

/// A range of times ends at its second time, so a long chain of them ("9:00-9:00-…") reads in
/// constant stack, on a thread of 2 MB.
#[test]
fn chains_of_ranges_of_times_do_not_overflow_the_stack() {
    let thread = std::thread::Builder::new()
        .stack_size(2 * 1024 * 1024)
        .spawn(|| {
            for (language, unit) in [
                ("en", "9:00-"),
                ("fr", "9h-"),
                ("de", "9:00-"),
                ("en", "9am-"),
            ] {
                let text = unit.repeat(20_000);
                assert_eq!(normalize(&text, language), text);
            }
        })
        .unwrap();
    thread.join().unwrap();
}

/// `cargo test -p tts-normalize --release -- --ignored --nocapture normalize_speed`
#[test]
#[ignore]
fn normalize_speed() {
    let sentence = "Le 25 juillet 1965, à 12h30, 1 000 personnes, soit 2,5 %, ont payé 45,50 €. ";
    let text = sentence.repeat(4096 / sentence.len());
    for (language, input) in [
        ("fr", sentence),
        ("fr", text.as_str()),
        (
            "en",
            "Hello there, this is a plain sentence without numbers.",
        ),
    ] {
        let runs = 2000;
        let started = std::time::Instant::now();
        for _ in 0..runs {
            std::hint::black_box(normalize(std::hint::black_box(input), language));
        }
        println!(
            "{language} {} chars: {:?} per call",
            input.chars().count(),
            started.elapsed() / runs
        );
    }
}
