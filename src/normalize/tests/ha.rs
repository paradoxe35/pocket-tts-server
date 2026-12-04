use super::{check, unchanged};

#[test]
fn basics() {
    check(
        "ha",
        &[
            ("1963", "dubu da ɗari tara da sittin da uku"),
            ("11", "goma sha ɗaya"),
            ("21", "ashirin da ɗaya"),
            ("73", "saba'in da uku"),
            ("150", "ɗari da hamsin"),
            ("300", "ɗari uku"),
            ("1,000", "dubu"),
            ("2024", "dubu biyu da ashirin da huɗu"),
            ("25000", "dubu ashirin da biyar"),
            ("1000000", "miliyan"),
            ("0", "sifiri"),
            ("25%", "kashi ashirin da biyar cikin ɗari"),
            ("2.5", "biyu digo biyar"),
        ],
    );
    unchanged("ha", &["$5", "12:30", "1-20", "v1.2"]);
}
