use super::{check, unchanged};

#[test]
fn numbers() {
    check(
        "ha",
        &[
            ("0", "sifiri"),
            ("11", "goma sha ɗaya"),
            ("19", "goma sha tara"),
            ("21", "ashirin da ɗaya"),
            ("73", "saba'in da uku"),
            ("80", "tamanin"),
            ("90", "casa'in"),
            ("99", "casa'in da tara"),
            ("100", "ɗari"),
            ("101", "ɗari da ɗaya"),
            ("150", "ɗari da hamsin"),
            ("300", "ɗari uku"),
            ("1,000", "dubu"),
            ("1001", "dubu da ɗaya"),
            ("1100", "dubu da ɗari"),
            ("1963", "dubu da ɗari tara da sittin da uku"),
            ("2024", "dubu biyu da ashirin da huɗu"),
            ("2,500", "dubu biyu da ɗari biyar"),
            ("25000", "dubu ashirin da biyar"),
            ("1000000", "miliyan"),
            ("2,000,000", "miliyan biyu"),
            ("25%", "kashi ashirin da biyar cikin ɗari"),
            ("2.5%", "kashi biyu digo biyar cikin ɗari"),
            ("2.5", "biyu digo biyar"),
        ],
    );
    unchanged(
        "ha",
        &[
            "$5",
            "12:30",
            "1-20",
            "v1.2",
            "1,000,000,000",
            "-5",
            "15/03/2024",
        ],
    );
}

#[test]
fn capitals() {
    check(
        "ha",
        &[
            ("ƘASAR NAN TA ƊAUKI ƁANGARE.", "Ƙasar nan ta ɗauki ɓangare."),
            ("ALLAH YA ƁA MU LAFIYA.", "Allah ya ɓa mu lafiya."),
            ("a cikin ƘASAR mu", "a cikin Ƙasar mu"),
            ("ƳAƳA SUN ZO.", "Ƴaƴa sun zo."),
            ("Gwamnatin ECOWAS da AU.", "Gwamnatin Ecowas da AU."),
        ],
    );
    unchanged("ha", &["Ƙungiyar AU da UN."]);
}
