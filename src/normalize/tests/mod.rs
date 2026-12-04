//! The shared test harness. Each language has a file of table-driven tests built on `check`
//! (what a text becomes), `unchanged` (false-positive guards) and `keeps_sentences`.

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

use super::normalize;
use std::borrow::Cow;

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
    assert!(super::lang::get("en").is_some() && super::lang::get("amh").is_some());
    assert!(super::lang::get("zu").is_none());
}

#[test]
fn text_without_patterns_is_borrowed() {
    unchanged("en", &["", " ", "Hello world.", "No numbers here!"]);
}

/// `cargo test --release -- --ignored --nocapture normalize_speed`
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
