use super::{check, unchanged};

#[test]
fn basics() {
    check(
        "es",
        &[
            (
                "El 25 de julio de 1965, a las 12:30, 1.000 personas, el 2,5 %.",
                "El veinticinco de julio de mil novecientos sesenta y cinco, a las doce y treinta, mil personas, el dos coma cinco por ciento.",
            ),
            (
                "Cuesta 21 €, 1 €, 45,50 €.",
                "Cuesta veintiún euros, un euro, cuarenta y cinco euros con cincuenta.",
            ),
            (
                "El Sr. García, el 1.º y la 2.ª",
                "El señor García, el primero y la segunda",
            ),
            ("el 1er día", "el primer día"),
            ("15/03/2024", "quince de marzo de dos mil veinticuatro"),
            ("núm. 7, la 1:00", "número siete, la una"),
            (
                "Felipe II, Alfonso XIII, siglo XIX",
                "Felipe segundo, Alfonso trece, siglo diecinueve",
            ),
            ("21 km", "veintiún kilómetros"),
            ("1/2", "un medio"),
        ],
    );
    unchanged("es", &["3.5", "25°", "Version 2.0.1"]);
}
