use super::{check, unchanged};

#[test]
fn basics() {
    check(
        "de",
        &[
            (
                "Am 25. Juli 1965 um 12:30 Uhr kamen 1.000 Menschen, also 2,5 %.",
                "Am fünfundzwanzigsten Juli neunzehnhundertfünfundsechzig um zwölf Uhr dreißig kamen eintausend Menschen, also zwei Komma fünf Prozent.",
            ),
            (
                "Das kostet 45,50 €.",
                "Das kostet fünfundvierzig Euro fünfzig.",
            ),
            ("Im 19. Jahrhundert", "Im neunzehnten Jahrhundert"),
            ("der 3. Oktober", "der dritte Oktober"),
            (
                "Nr. 5, z. B. 3 bis 4",
                "Nummer fünf, zum Beispiel drei bis vier",
            ),
            ("15.03.2024", "fünfzehnter März zweitausendvierundzwanzig"),
            (
                "am 15.03.2024",
                "am fünfzehnten März zweitausendvierundzwanzig",
            ),
            ("1 Uhr", "ein Uhr"),
            ("12.30 Uhr", "zwölf Uhr dreißig"),
            ("1 €", "ein Euro"),
            ("Ludwig XIV", "Ludwig der Vierzehnte"),
            ("Kapitel III", "Kapitel drei"),
            ("50 km/h", "fünfzig Kilometer pro Stunde"),
            ("A & B", "A und B"),
            ("§ 5", "Paragraf fünf"),
        ],
    );
    unchanged("de", &["2.5", "12.30", "Version 2.0.1", "x86_64"]);
}
