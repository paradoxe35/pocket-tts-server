use super::{check, unchanged};

#[test]
fn basics() {
    check(
        "pt",
        &[
            (
                "Em 25 de julho de 1965, às 12h30, 1.000 pessoas, 2,5 %.",
                "Em vinte e cinco de julho de mil novecentos e sessenta e cinco, às doze horas e trinta, mil pessoas, dois vírgula cinco por cento.",
            ),
            (
                "Custa 1 €, 2 £, 45,50 €.",
                "Custa um euro, duas libras, quarenta e cinco euros e cinquenta.",
            ),
            (
                "O Sr. Silva, o 1º e a 2ª",
                "O senhor Silva, o primeiro e a segunda",
            ),
            (
                "15/03/2024, nº 7",
                "quinze de março de dois mil e vinte e quatro, número sete",
            ),
            ("16, 17, 19", "dezesseis, dezessete, dezenove"),
            ("às 1:00, 21h", "às uma, vinte e uma horas"),
            (
                "João Paulo II, Luís XIV, século XIX",
                "João Paulo segundo, Luís quatorze, século dezenove",
            ),
            ("1 kg", "um quilograma"),
        ],
    );
    unchanged("pt", &["3.5", "1°", "Version 2.0.1"]);
}
