use super::{check, unchanged};

#[test]
fn basics() {
    check(
        "sw",
        &[
            (
                "Watu 1,000 walikuja mwaka 1965",
                "Watu elfu moja walikuja mwaka elfu moja mia tisa sitini na tano",
            ),
            ("25%", "asilimia ishirini na tano"),
            ("$45.99", "dola arobaini na tano na senti tisini na tisa"),
            ("2.5", "mbili nukta tano"),
            ("Yohana 3:16", "Yohana tatu, kumi na sita"),
            ("Bw. Juma, n.k.", "Bwana Juma, na kadhalika."),
            ("1-20", "moja hadi ishirini"),
        ],
    );
    // Swahili times count from 6 a.m.: they stay as written, and so do dates.
    unchanged("sw", &["saa 12:30", "15/03/2024", "Version 2.0.1", "1st"]);
}
