use super::{check, unchanged};

#[test]
fn basics() {
    check(
        "nl",
        &[
            (
                "Op 25 juli 1965 om 12:30 kwamen 1.000 mensen, 2,5 %.",
                "Op vijfentwintig juli negentienhonderd vijfenzestig om twaalf uur dertig kwamen duizend mensen, twee komma vijf procent.",
            ),
            ("Het kost € 45,50.", "Het kost vijfenveertig euro vijftig."),
            (
                "Dhr. Jansen, de 1e en 8ste, 2de",
                "De heer Jansen, de eerste en achtste, tweede",
            ),
            (
                "15-03-2024, nr. 7, bijv. 3.",
                "vijftien maart tweeduizend vierentwintig, nummer zeven, bijvoorbeeld drie.",
            ),
            (
                "Willem III, hoofdstuk III",
                "Willem de derde, hoofdstuk drie",
            ),
            ("A & B, 3 m", "A en B, drie meter"),
        ],
    );
    unchanged("nl", &["3.5", "1ste2", "Version 2.0.1", "2ste", "1de"]);
}
