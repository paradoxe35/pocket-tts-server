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
            ("3.141", "uku digo ɗaya huɗu ɗaya"),
            ("1.000", "ɗaya digo sifiri sifiri sifiri"),
            ("1,000.5", "dubu digo biyar"),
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
        &[
            "$5",
            "v1.2",
            "1,000,000,000",
            "-5",
            "1/3",
            "3/4",
            "1,2,3",
            "2,5",
            "1.000,5",
        ],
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
            // After "ƙarfe", a weekday or a word of time; the part of the day only where the clock
            // is sure.
            ("ƙarfe 10:30", "ƙarfe goma da rabi"),
            ("ƙarfe 10:15", "ƙarfe goma da kwata"),
            ("ƙarfe 8:10", "ƙarfe takwas da minti goma"),
            ("ƙarfe 5:45", "ƙarfe shida saura kwata"),
            ("ƙarfe 12:00", "ƙarfe goma sha biyu"),
            ("ƙarfe 1:00", "ƙarfe ɗaya"),
            ("ƙarfe 08:10", "ƙarfe takwas da minti goma na safe"),
            ("ƙarfe 15:25", "ƙarfe uku da minti ashirin da biyar na rana"),
            ("ƙarfe 16:51", "ƙarfe biyar saura minti tara na yamma"),
            ("ƙarfe 14:00", "ƙarfe biyu na rana"),
            ("ƙarfe 18:00", "ƙarfe shida na yamma"),
            ("ƙarfe 22:30", "ƙarfe goma da rabi na dare"),
            ("ƙarfe 00:00", "ƙarfe goma sha biyu na dare"),
            ("ƙarfe 02:00", "ƙarfe biyu na dare"),
            ("Ƙarfe 9:00", "Ƙarfe tara"),
            ("misalin ƙarfe 10:30", "misalin ƙarfe goma da rabi"),
            ("Litinin 9:00", "Litinin ƙarfe tara"),
            ("Litinin 09:00", "Litinin ƙarfe tara na safe"),
            // With "am" or "pm", which are the cue.
            ("10:30 pm", "ƙarfe goma da rabi na dare"),
            ("7:00am", "ƙarfe bakwai na safe"),
            ("Mun iso 10:30 pm", "Mun iso ƙarfe goma da rabi na dare"),
            (
                "Mun iso 10:30 p.m. sai muka kwana.",
                "Mun iso ƙarfe goma da rabi na dare sai muka kwana.",
            ),
            (
                "Mun iso 10:30 p.m. Sai muka kwana.",
                "Mun iso ƙarfe goma da rabi na dare. Sai muka kwana.",
            ),
            ("Mun iso 10:30 p.m.", "Mun iso ƙarfe goma da rabi na dare."),
            // A part of the day that is written, which must fit the hour.
            ("Karfe 8:00 na safe", "Karfe takwas na safe"),
            ("20:00 na dare", "ƙarfe takwas na dare"),
            ("ƙarfe 1:00 na dare", "ƙarfe ɗaya na dare"),
            ("ƙarfe 8:00 na dare", "ƙarfe takwas na dare"),
            // Ranges and lists are read on one clock, with their parts of the day.
            (
                "daga 8:00 zuwa 17:00",
                "daga ƙarfe takwas na safe zuwa ƙarfe biyar na yamma",
            ),
            (
                "ƙarfe 8:00, 10:00 da 14:00",
                "ƙarfe takwas na safe, ƙarfe goma na safe da ƙarfe biyu na rana",
            ),
            ("ƙarfe 10", "ƙarfe goma"),
            ("ƙarfe 8:00 da 10:00", "ƙarfe takwas da ƙarfe goma"),
            (
                "ƙarfe 8:00 zuwa 10:00 na dare",
                "ƙarfe takwas zuwa ƙarfe goma na dare",
            ),
        ],
    );
    // Without a cue, "3:16" may be a chapter and verse; a part of the day that cannot say the hour
    // leaves it as written.
    unchanged(
        "ha",
        &[
            "10:30",
            "14:00",
            "Mun iso 10:30",
            "Yohanna 3:16",
            "yohanna 3:16",
            "Yahaya 3:16; 4:12.",
            "Yahaya 3:16, 4:12.",
            "Duba (3:16).",
            "Littafin Ayuba, 10:30.",
            "3:16 ya ce Allah.",
            "ƙarfe 13:30 na safe",
            "ƙarfe 10:00 na rana",
            "25:00",
            "ƙarfe 12:60",
            "16:9",
            "14:00 pm",
            "1:30:45",
            "Kafin 2:1, 3:0",
            "Mat. 5:3",
            "ƙarfe 3:45 minti",
            "Yahaya 3:16 da 4:12",
            "ƙarfe 8:00 zuwa 10:00 na rana",
        ],
    );
    keeps_sentences("ha", &["Mun iso 10:30 p.m. Sai muka kwana."]);
}

#[test]
fn percentages_after_their_word() {
    check(
        "ha",
        &[
            (
                "Kashi 25% na mutane.",
                "Kashi ashirin da biyar cikin ɗari na mutane.",
            ),
            ("kashi 25%", "kashi ashirin da biyar cikin ɗari"),
        ],
    );
}
