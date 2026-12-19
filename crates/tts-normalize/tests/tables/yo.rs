use super::{check, unchanged};

#[test]
fn numbers() {
    check(
        "yo",
        &[
            ("0", "òdo"),
            ("1", "ọ̀kan"),
            ("5", "àrún"),
            ("10", "ẹ̀wá"),
            ("11", "ọ̀kànlá"),
            ("13", "ẹ̀tàlá"),
            ("14", "ẹ̀rìnlá"),
            ("15", "ẹ̀ẹ́dógún"),
            ("16", "ẹ̀rìndínlógún"),
            ("19", "ọ̀kàndínlógún"),
            ("20", "ogún"),
            ("21", "ọ̀kànlélógún"),
            ("24", "ẹ̀rìnlélógún"),
            ("25", "ẹ̀ẹ́dọ́gbọ̀n"),
            ("28", "èjìdínlọ́gbọ̀n"),
            ("30", "ọgbọ̀n"),
            ("33", "ẹ̀tàlélọ́gbọ̀n"),
            ("35", "àrùndínlógójì"),
            ("40", "ogójì"),
            ("45", "àrùndínláàádọ́ta"),
            ("50", "àádọ́ta"),
            ("52", "èjìléláàádọ́ta"),
            ("55", "àrùndínlọ́gọ́ta"),
            ("60", "ọgọ́ta"),
            ("61", "ọ̀kànlélọ́gọ́ta"),
            ("70", "àádọ́rin"),
            ("80", "ọgọ́rin"),
            ("81", "ọ̀kànlélọ́gọ́rin"),
            ("90", "àádọ́rùn"),
            ("99", "ọ̀kàndínlọ́gọ́rùn"),
            ("100", "ọgọ́rùn"),
            ("Ọmọ 3 ni.", "Ọmọ ẹ̀ta ni."),
        ],
    );
    // Past a hundred, and decimals, percentages and negative numbers, stay as written.
    unchanged(
        "yo",
        &[
            "101",
            "150",
            "1965",
            "25%",
            "2.5",
            "-5",
            "1,000",
            "v1.2",
            "12:30",
            "₦50",
            "25/12/1965",
            "1/2",
            "10:30 pm",
        ],
    );
}

#[test]
fn capitals() {
    check(
        "yo",
        &[
            ("ỌLỌ́RUN Ẹ̀KỌ́ ṢE PÀTÀKÌ.", "Ọlọ́run ẹ̀kọ́ ṣe pàtàkì."),
            ("ọmọ ỌLỌ́RUN dára", "ọmọ Ọlọ́run dára"),
            ("E KÚ ÀÁRỌ̀ O.", "E kú àárọ̀ o."),
            ("Ìjọba ECOWAS àti AU.", "Ìjọba Ecowas àti AU."),
        ],
    );
    unchanged("yo", &["Ìjọba AU àti UN."]);
}

#[test]
fn short_sentences_in_capitals() {
    check("yo", &[("Ì́WÉ̀ MI", "Ì́wé̀ mi"), ("ÌWÉ MI DÀ?", "Ìwé mi dà?")]);
}
