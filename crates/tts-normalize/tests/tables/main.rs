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

#[test]
fn text_without_patterns_is_borrowed() {
    unchanged("en", &["", " ", "Hello world.", "No numbers here!"]);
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
