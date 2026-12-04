use super::{check, unchanged};

#[test]
fn basics() {
    check(
        "yo",
        &[
            ("45", "àrùndínláàádọ́ta"),
            ("21", "ọ̀kan lé lógún"),
            ("20", "ogún"),
            ("100", "ọgọ́rùn"),
        ],
    );
    // Past a hundred, and decimals and percentages, stay as written.
    unchanged("yo", &["150", "1965", "25%", "2.5"]);
}
