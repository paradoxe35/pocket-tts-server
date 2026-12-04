use super::{check, unchanged};

#[test]
fn basics() {
    check(
        "it",
        &[
            (
                "Il 25 luglio 1965, alle 12:30, 1.000 persone, il 2,5 %.",
                "Il venticinque luglio millenovecentosessantacinque, alle dodici e trenta, mille persone, il due virgola cinque per cento.",
            ),
            (
                "Costa 1 €, 45,50 €.",
                "Costa un euro, quarantacinque euro e cinquanta.",
            ),
            (
                "Il Sig. Rossi, il 1º e la 2ª",
                "Il signor Rossi, il primo e la seconda",
            ),
            (
                "15/03/2024, n. 7, ecc.",
                "quindici marzo duemilaventiquattro, numero sette, eccetera.",
            ),
            (
                "Pio XII, XIX secolo, capitolo III",
                "Pio dodicesimo, diciannovesimo secolo, capitolo tre",
            ),
            ("50 km/h", "cinquanta chilometri all'ora"),
        ],
    );
    unchanged("it", &["3.5", "25°", "Version 2.0.1"]);
}
