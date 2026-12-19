use super::{check, keeps_sentences, unchanged};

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
            ("2,5", "biyu digo biyar"),
            ("1.000", "dubu"),
            ("2.500.000", "miliyan biyu da dubu ɗari biyar"),
            ("1.000,5", "dubu digo biyar"),
            ("1/2", "rabi"),
            ("1/4", "kwata"),
            ("2 1/2", "biyu da rabi"),
            ("3 1/4", "uku da kwata"),
            ("1-20", "ɗaya zuwa ashirin"),
            (
                "1965–1970",
                "dubu da ɗari tara da sittin da biyar zuwa dubu da ɗari tara da saba'in",
            ),
        ],
    );
    // Dollars and other currencies, negative numbers and thirds stay as written.
    unchanged(
        "ha",
        &["$5", "v1.2", "1,000,000,000", "-5", "1/3", "3/4", "1,2,3"],
    );
}

#[test]
fn amounts_and_dates() {
    check(
        "ha",
        &[
            ("₦500", "naira ɗari biyar"),
            ("₦1", "naira ɗaya"),
            ("₦5,000", "naira dubu biyar"),
            ("₦500.50", "naira ɗari biyar da kobo hamsin"),
            ("NGN 2,500", "naira dubu biyu da ɗari biyar"),
            ("₦2 miliyan", "naira miliyan biyu"),
            ("Kudin ya kai ₦500.", "Kudin ya kai naira ɗari biyar."),
            (
                "25/12/1965",
                "ashirin da biyar ga watan Disamba, dubu da ɗari tara da sittin da biyar",
            ),
            (
                "15/03/2024",
                "goma sha biyar ga watan Maris, dubu biyu da ashirin da huɗu",
            ),
            (
                "2024-06-12",
                "goma sha biyu ga watan Yuni, dubu biyu da ashirin da huɗu",
            ),
        ],
    );
    unchanged("ha", &["₦", "NGN", "32/13/2024", "25/12/65", "N500"]);
}

#[test]
fn clock_times() {
    check(
        "ha",
        &[
            ("10:30", "ƙarfe goma da rabi na safe"),
            ("10:15", "ƙarfe goma da kwata na safe"),
            ("8:10", "ƙarfe takwas da minti goma na safe"),
            ("15:25", "ƙarfe uku da minti ashirin da biyar na rana"),
            ("5:45", "ƙarfe shida saura kwata na safe"),
            ("16:51", "ƙarfe biyar saura minti tara na yamma"),
            ("12:00", "ƙarfe goma sha biyu na rana"),
            ("12:30", "ƙarfe goma sha biyu da rabi na rana"),
            ("14:00", "ƙarfe biyu na rana"),
            ("18:00", "ƙarfe shida na yamma"),
            ("22:30", "ƙarfe goma da rabi na dare"),
            ("00:00", "ƙarfe goma sha biyu na dare"),
            ("02:00", "ƙarfe biyu na dare"),
            ("10:30 pm", "ƙarfe goma da rabi na dare"),
            ("7:00am", "ƙarfe bakwai na safe"),
            ("ƙarfe 10:30", "ƙarfe goma da rabi na safe"),
            ("misalin ƙarfe 10:30", "misalin ƙarfe goma da rabi na safe"),
            ("Mun iso 10:30 pm", "Mun iso ƙarfe goma da rabi na dare"),
            ("Karfe 8:00 na safe", "Karfe takwas na safe"),
            ("20:00 na dare", "ƙarfe takwas na dare"),
            (
                "daga 8:00 zuwa 17:00",
                "daga ƙarfe takwas na safe zuwa ƙarfe biyar na yamma",
            ),
            ("ƙarfe 10", "ƙarfe goma"),
            ("Litinin 9:00", "Litinin ƙarfe tara na safe"),
            ("Ƙarfe 9:00", "Ƙarfe tara na safe"),
        ],
    );
    unchanged(
        "ha",
        &[
            "25:00",
            "12:60",
            "16:9",
            "14:00 pm",
            "1:30:45",
            "Yohanna 3:16",
            "yohanna 3:16",
            "Mun iso 10:30",
        ],
    );
    keeps_sentences("ha", &["Mun iso 10:30 p.m. Sai muka kwana."]);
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
