use super::{check, keeps_sentences, unchanged};

#[test]
fn basics() {
    check(
        "de",
        &[
            (
                "Am 25. Juli 1965 um 12:30 Uhr kamen 1.000 Menschen, also 2,5 %.",
                "Am fünfundzwanzigsten Juli neunzehnhundertfünfundsechzig um zwölf Uhr dreißig kamen tausend Menschen, also zwei Komma fünf Prozent.",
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
    unchanged("de", &["2.5", "12.30", "x86_64"]);
}

#[test]
fn cardinals() {
    check(
        "de",
        &[
            ("0", "null"),
            ("1", "eins"),
            ("7", "sieben"),
            ("11", "elf"),
            ("16", "sechzehn"),
            ("17", "siebzehn"),
            ("21", "einundzwanzig"),
            ("31", "einunddreißig"),
            ("70", "siebzig"),
            ("99", "neunundneunzig"),
            ("100", "hundert"),
            ("101", "hunderteins"),
            ("121", "hunderteinundzwanzig"),
            ("200", "zweihundert"),
            ("1000", "tausend"),
            ("1001 Nacht", "tausendeins Nacht"),
            ("2000", "zweitausend"),
            ("10000", "zehntausend"),
            ("100000", "hunderttausend"),
            ("1.000.000", "eine Million"),
            ("2 000 000", "zwei Millionen"),
            ("100 000 000", "hundert Millionen"),
            ("1 000 000 000", "eine Milliarde"),
            (
                "1.234.567",
                "eine Million zweihundertvierunddreißigtausendfünfhundertsiebenundsechzig",
            ),
            ("-4", "minus vier"),
            ("007", "null null sieben"),
            ("(42)", "(zweiundvierzig)"),
        ],
    );
    unchanged("de", &["COVID-19", "x86_64", "A4", "3D", "1.000.00"]);
}

#[test]
fn decimals_and_percent() {
    check(
        "de",
        &[
            ("3,14", "drei Komma eins vier"),
            ("0,05", "null Komma null fünf"),
            ("2,5", "zwei Komma fünf"),
            (
                "1.234,56",
                "tausendzweihundertvierunddreißig Komma fünf sechs",
            ),
            ("25 %", "fünfundzwanzig Prozent"),
            ("3,5%", "drei Komma fünf Prozent"),
            ("1 %", "ein Prozent"),
            ("21 %", "einundzwanzig Prozent"),
            ("1,1 %", "eins Komma eins Prozent"),
            ("10-20 %", "zehn bis zwanzig Prozent"),
        ],
    );
    // An English decimal point and IP addresses stay.
    unchanged("de", &["3.14", "192.168.1.1", "1,2,3"]);
}

#[test]
fn ordinals() {
    check(
        "de",
        &[
            ("am 1. Mai", "am ersten Mai"),
            ("am 3. Mai", "am dritten Mai"),
            ("am 7. Mai", "am siebten Mai"),
            ("am 8. Mai", "am achten Mai"),
            ("am 20. Mai", "am zwanzigsten Mai"),
            (
                "Am 3. Oktober 1990",
                "Am dritten Oktober neunzehnhundertneunzig",
            ),
            ("der 25. Dezember", "der fünfundzwanzigste Dezember"),
            ("vom 1. Mai bis 3. Juni", "vom ersten Mai bis dritten Juni"),
            ("den 2. Januar", "den zweiten Januar"),
            ("1. Mai", "erster Mai"),
            ("Das 25. Jubiläum", "Das fünfundzwanzigste Jubiläum"),
            ("zum 3. Mal", "zum dritten Mal"),
            ("der 2. Weltkrieg", "der zweite Weltkrieg"),
            ("im 2. Weltkrieg", "im zweiten Weltkrieg"),
            ("am 1. Tag", "am ersten Tag"),
            ("zur 3. Runde", "zur dritten Runde"),
            ("die 5. Klasse", "die fünfte Klasse"),
            ("im 21. Jahrhundert", "im einundzwanzigsten Jahrhundert"),
            ("des 20. Jahrhunderts", "des zwanzigsten Jahrhunderts"),
            ("im 19. Jh. war", "im neunzehnten Jahrhundert war"),
            ("Im 19. Jh.", "Im neunzehnten Jahrhundert."),
            ("seinem 80. Geburtstag", "seinem achtzigsten Geburtstag"),
            ("der 1. Platz", "der erste Platz"),
            ("im 3. Stock", "im dritten Stock"),
            ("die 9. Sinfonie", "die neunte Sinfonie"),
            ("das 100. Mal", "das hundertste Mal"),
        ],
    );
    // A number that ends a sentence or comes before a word that is no noun stays a cardinal.
    check(
        "de",
        &[
            ("Seite 5. Danach", "Seite fünf. Danach"),
            ("Er wurde 3. Sie", "Er wurde drei. Sie"),
            ("Es waren 5. Mai", "Es waren fünfter Mai"),
        ],
    );
    unchanged("de", &["5.Mai", "1.Liga"]);
}

#[test]
fn years_and_dates() {
    check(
        "de",
        &[
            ("1965", "neunzehnhundertfünfundsechzig"),
            ("1900", "neunzehnhundert"),
            ("1905", "neunzehnhundertfünf"),
            ("1100", "elfhundert"),
            ("1066", "tausendsechsundsechzig"),
            ("2000", "zweitausend"),
            ("2024", "zweitausendvierundzwanzig"),
            ("im Jahr 800", "im Jahr achthundert"),
            (
                "1965-1970",
                "neunzehnhundertfünfundsechzig bis neunzehnhundertsiebzig",
            ),
            ("15.03.2024", "fünfzehnter März zweitausendvierundzwanzig"),
            ("2024-03-15", "fünfzehnter März zweitausendvierundzwanzig"),
            ("15/03/2024", "fünfzehnter März zweitausendvierundzwanzig"),
            (
                "seit 01.09.1939",
                "seit ersten September neunzehnhundertneununddreißig",
            ),
            ("am 3.10.1990", "am dritten Oktober neunzehnhundertneunzig"),
        ],
    );
    unchanged("de", &["32.13.2024", "15.03.", "2024-13-45"]);
}

#[test]
fn times() {
    check(
        "de",
        &[
            ("um 8 Uhr", "um acht Uhr"),
            ("um 1 Uhr", "um ein Uhr"),
            ("um 20 Uhr", "um zwanzig Uhr"),
            ("12:30 Uhr", "zwölf Uhr dreißig"),
            ("um 12:30", "um zwölf Uhr dreißig"),
            ("um 13.45 Uhr", "um dreizehn Uhr fünfundvierzig"),
            ("1:00 Uhr", "ein Uhr"),
            ("0:15", "null Uhr fünfzehn"),
            ("8:05 Uhr", "acht Uhr fünf"),
            ("21:01", "einundzwanzig Uhr eins"),
            ("von 9:00-17:00 Uhr", "von neun Uhr bis siebzehn Uhr"),
            ("um 10:45.", "um zehn Uhr fünfundvierzig."),
        ],
    );
    unchanged("de", &["um 25:00", "um 12:60", "12:30:4", "12.3 Uhr"]);
}

#[test]
fn ranges_references_units_degrees_fractions() {
    check(
        "de",
        &[
            ("1-20", "eins bis zwanzig"),
            ("Seiten 10–12", "Seiten zehn bis zwölf"),
            ("5-10 km", "fünf bis zehn Kilometer"),
            ("Johannes 3:16", "Johannes drei, sechzehn"),
            ("Psalm 23:1-6", "Psalm dreiundzwanzig, eins bis sechs"),
            ("1 kg", "ein Kilogramm"),
            ("2,5 km", "zwei Komma fünf Kilometer"),
            ("1 m", "ein Meter"),
            ("100 m²", "hundert Quadratmeter"),
            ("5ml", "fünf Milliliter"),
            ("-5 °C", "minus fünf Grad Celsius"),
            ("25°", "fünfundzwanzig Grad"),
            ("1°", "ein Grad"),
            ("37,5 °C", "siebenunddreißig Komma fünf Grad Celsius"),
            ("1/2", "ein halb"),
            ("3/4", "drei Viertel"),
            ("½", "ein halb"),
        ],
    );
    unchanged("de", &["3-1", "5G", "4K", "COVID-19", "2010-11"]);
}

#[test]
fn currencies() {
    check(
        "de",
        &[
            ("5 €", "fünf Euro"),
            ("1,50 €", "ein Euro fünfzig"),
            ("1,01 €", "ein Euro eins"),
            ("0,99 €", "neunundneunzig Cent"),
            ("0,01 €", "ein Cent"),
            ("€ 12", "zwölf Euro"),
            ("101 €", "hundertein Euro"),
            ("21 €", "einundzwanzig Euro"),
            ("100 EUR", "hundert Euro"),
            ("$ 5", "fünf Dollar"),
            ("1 $", "ein Dollar"),
            ("2 £", "zwei Pfund"),
            ("1,5 Mio. Euro", "eins Komma fünf Millionen Euro"),
            ("3 Mrd. €", "drei Milliarden Euro"),
            ("Umsatz: 5 Mio. Danach", "Umsatz: fünf Millionen. Danach"),
            ("10.000 FCFA", "zehntausend CFA-Franc"),
        ],
    );
    unchanged("de", &["€", "100$abc"]);
}

#[test]
fn symbols() {
    check(
        "de",
        &[
            ("§ 5", "Paragraf fünf"),
            ("§§ 1-3", "Paragrafen eins bis drei"),
            ("§ 53-55", "Paragrafen dreiundfünfzig bis fünfundfünfzig"),
            ("A & B", "A und B"),
            ("und/oder", "und oder"),
            ("2 + 2 = 4", "zwei plus zwei gleich vier"),
            ("#1", "Nummer eins"),
            ("~50", "etwa fünfzig"),
        ],
    );
    unchanged("de", &["A&B", "C++", "§", "km/h"]);
}

#[test]
fn roman_numerals() {
    check(
        "de",
        &[
            ("Ludwig XIV", "Ludwig der Vierzehnte"),
            ("Heinrich VIII", "Heinrich der Achte"),
            ("Papst Johannes Paul II", "Papst Johannes Paul der Zweite"),
            ("Friedrich II", "Friedrich der Zweite"),
            ("Kapitel III", "Kapitel drei"),
            ("Teil II", "Teil zwei"),
            ("Anhang IV", "Anhang vier"),
            ("Staffel XII", "Staffel zwölf"),
            ("CIVIL", "Civil"),
        ],
    );
    // A single letter, a lowercase word before or a word that only looks like a numeral stays.
    unchanged("de", &["Karl V", "Malcolm X", "Vitamin C", "MIX", "XXL"]);
}

#[test]
fn abbreviations() {
    check(
        "de",
        &[
            ("Hr. Müller", "Herr Müller"),
            ("Hrn. Müller", "Herrn Müller"),
            ("Fr. Schmidt", "Frau Schmidt"),
            ("Frl. Meier", "Fräulein Meier"),
            ("Dr. Weber", "Doktor Weber"),
            ("Prof. Dr. Klein", "Professor Doktor Klein"),
            ("St. Pauli", "Sankt Pauli"),
            ("Nr. 5", "Nummer fünf"),
            ("S. 12", "Seite zwölf"),
            ("Abs. 2", "Absatz zwei"),
            ("Art. 3", "Artikel drei"),
            ("Kap. 4", "Kapitel vier"),
            ("Bd. 2", "Band zwei"),
            ("z. B. dies", "zum Beispiel dies"),
            ("z.B. dies", "zum Beispiel dies"),
            ("Z. B. dies", "Zum Beispiel dies"),
            ("d. h. dies", "das heißt dies"),
            ("D. h. dies", "Das heißt dies"),
            ("z. T. dies", "zum Teil dies"),
            ("u. a. dies", "unter anderem dies"),
            ("v. a. dies", "vor allem dies"),
            ("i. d. R. dies", "in der Regel dies"),
            ("bzw. dies", "beziehungsweise dies"),
            ("ca. 50", "circa fünfzig"),
            (
                "evtl. ggf. inkl. zzgl.",
                "eventuell gegebenenfalls inklusive zuzüglich",
            ),
            ("vgl. bspw.", "vergleiche beispielsweise"),
            ("300 v. Chr. und", "dreihundert vor Christus und"),
            ("800 n. Chr. Ende.", "achthundert nach Christus. Ende."),
            ("44 v.Chr. war", "vierundvierzig vor Christus war"),
            ("Äpfel usw. und", "Äpfel und so weiter und"),
            ("Äpfel usw.", "Äpfel und so weiter."),
            ("Äpfel o. Ä.", "Äpfel oder Ähnliches."),
            ("Äpfel etc. Dann", "Äpfel et cetera. Dann"),
            ("Fr. 3. Mai", "Freitag dritter Mai"),
        ],
    );
    // A title before a word that is no name stays; "Fr." before a date is Freitag.
    unchanged(
        "de",
        &["Hr. und", "Dr.", "St. ist", "Nr. eins", "S. ist", "usw.x"],
    );
}

#[test]
fn sentence_ends_are_kept() {
    keeps_sentences(
        "de",
        &[
            "Er kam 1965. Sie kam 1970.",
            "Es kostet 5 €. Danach 3,50 €.",
            "Das war im Jh. Danach nicht.",
            "Äpfel usw. Birnen usw.",
            "Seite 5. Danach Seite 6.",
            "Um 12:30 Uhr. Dann um 13 Uhr.",
            "Das war v.Chr. Dann n.Chr.",
            "Umsatz 5 Mio. Gewinn 1 Mio.",
        ],
    );
}

#[test]
fn one_before_a_noun_and_ordinal_gender() {
    check(
        "de",
        &[
            ("1 Person", "eine Person"),
            ("1 Mann", "ein Mann"),
            ("1 Kind", "ein Kind"),
            ("1 Stunde", "eine Stunde"),
            ("1 Junge kam", "ein Junge kam"),
            ("1 Zeitung", "eine Zeitung"),
            ("21 Personen", "einundzwanzig Personen"),
            ("er hat 1 gesehen", "er hat eins gesehen"),
            ("5. Klasse", "fünfte Klasse"),
            ("3. Mal", "drittes Mal"),
            ("1. Platz", "erster Platz"),
            ("ein 3. Mal", "ein drittes Mal"),
        ],
    );
}

#[test]
fn roman_period_quotes_and_references() {
    check(
        "de",
        &[
            ("Ludwig XIV. war König", "Ludwig der Vierzehnte war König"),
            ("Ludwig XIV., der König", "Ludwig der Vierzehnte, der König"),
            (
                "Das war Ludwig XIV. Danach",
                "Das war Ludwig der Vierzehnte. Danach",
            ),
            (
                "Er sagte „1965“.",
                "Er sagte „neunzehnhundertfünfundsechzig“.",
            ),
            ("‚5‘", "‚fünf‘"),
            ("Treffen 9:00", "Treffen neun Uhr"),
            ("Johannes 3.16", "Johannes drei, sechzehn"),
            ("Psalm 119:105", "Psalm hundertneunzehn, hundertfünf"),
        ],
    );
    unchanged("de", &["Kapitel 3.16", "Ludwig XIV.Danach"]);
}

/// In a sentence in capitals, German nouns are lowercased like any word: nothing tells them apart
/// without a dictionary, and their case does not change how they are read.
#[test]
fn capitals() {
    check(
        "de",
        &[
            ("DER HERR IST MEIN HIRTE.", "Der herr ist mein hirte."),
            (
                "RAUCHEN VERBOTEN! BITTE NICHT STÖREN.",
                "Rauchen verboten! Bitte nicht stören.",
            ),
            (
                "AM 25. JULI 1965 IM 19. JAHRHUNDERT.",
                "Am fünfundzwanzigsten Juli neunzehnhundertfünfundsechzig im neunzehnten Jahrhundert.",
            ),
            ("LUDWIG XIV. WAR KÖNIG.", "Ludwig der Vierzehnte war könig."),
            ("DIE STRASSE IST GESPERRT.", "Die strasse ist gesperrt."),
            ("HERR DR. MÜLLER KOMMT.", "Herr Doktor Müller kommt."),
            ("ÜBER UNS", "Über uns"),
            ("der HERR ist mein Hirte", "der Herr ist mein Hirte"),
            ("der HEILAND ist da", "der Heiland ist da"),
            ("Die Sitzung ist ABGESAGT.", "Die Sitzung ist Abgesagt."),
            ("GROẞE STRAẞE", "Große straße"),
            ("der ADAC hilft", "der ADAC hilft"),
        ],
    );
    unchanged(
        "de",
        &[
            "Die EU und die USA, die SPD und die CDU.",
            "Die PDFs und das MP3 auf dem iPhone.",
        ],
    );
}

#[test]
fn sentence_ends_in_capitals() {
    check(
        "de",
        &[
            (
                "Er ist 25. ICH WARTE HIER.",
                "Er ist fünfundzwanzig. Ich warte hier.",
            ),
            (
                "Er ist 25. ICH BIN MÜDE.",
                "Er ist fünfundzwanzig. Ich bin müde.",
            ),
            ("Z. B. HEUTE IST MONTAG.", "Zum Beispiel heute ist montag."),
            ("DIE STRAßE IST GESPERRT.", "Die straße ist gesperrt."),
            ("NEIN DANKE.", "Nein danke."),
            ("WO BIST DU?", "Wo bist du?"),
        ],
    );
    unchanged("de", &["ARD, ZDF UND RTL."]);
}

#[test]
fn a_lowercase_abbreviation_before_capitals() {
    check("de", &[("am Fr. GANZ SICHER.", "am Frau Ganz sicher.")]);
}

#[test]
fn clauses_in_capitals_for_emphasis() {
    check(
        "de",
        &[
            (
                "Und Jesus sprach: ICH BIN DER WEG UND DIE WAHRHEIT, niemand kommt.",
                "Und Jesus sprach: ich bin der Weg und die wahrheit, niemand kommt.",
            ),
            (
                "Die NATO TRUPPEN kamen vor dem Morgengrauen an.",
                "Die nato truppen kamen vor dem Morgengrauen an.",
            ),
            (
                "Sie sah den Kuchen an und sagte: NICHT FÜR MICH, danke.",
                "Sie sah den Kuchen an und sagte: nicht für mich, danke.",
            ),
            (
                "Drücken Sie OK ODER ESC, um fortzufahren.",
                "Drücken Sie OK oder ESC, um fortzufahren.",
            ),
            (
                "Sie sprachen von DER EU UND DER UNO am Montag.",
                "Sie sprachen von der EU und der UNO am Montag.",
            ),
            (
                "Sie sagen, EU UND USA SIND sich einig.",
                "Sie sagen, EU und USA sind sich einig.",
            ),
            (
                "Drücken Sie ESC DANN ENDE, um zu beenden.",
                "Drücken Sie ESC dann Ende, um zu beenden.",
            ),
            (
                "Er sagte: SO IST DAS DA OBEN, DER ALTE ORT, und ging.",
                "Er sagte: so ist das da oben, der alte Ort, und ging.",
            ),
            (
                "Er sagte: SO ALT IST DER ORT DA, und ging.",
                "Er sagte: so alt ist der Ort da, und ging.",
            ),
            (
                "Er sagte: ER ASS DAS BROT, und ging.",
                "Er sagte: er aß das Brot, und ging.",
            ),
            (
                "Er sagte: ER Aẞ DAS BROT, und ging.",
                "Er sagte: er aß das Brot, und ging.",
            ),
            (
                "Sie studiert an der TU BERLIN SEIT JAHREN, sagte sie.",
                "Sie studiert an der tu berlin seit jahren, sagte sie.",
            ),
        ],
    );
}

#[test]
fn lone_words_and_pairs_in_capitals() {
    check(
        "de",
        &[
            (
                "Diese drei NICHT drei Personen.",
                "Diese drei Nicht drei Personen.",
            ),
            (
                "Der IN des Vaters Schoß ist.",
                "Der in des Vaters Schoß ist.",
            ),
            ("Denn der HERR ist gut.", "Denn der Herr ist gut."),
            ("GOTT ist gut, sagte er.", "Gott ist gut, sagte er."),
            ("Er hat ein HAUS gebaut.", "Er hat ein Haus gebaut."),
            ("Er ist der EINE GOTT.", "Er ist der eine Gott."),
            ("DU bist es.", "Du bist es."),
            ("TU ES jetzt, sagte er.", "Tu es jetzt, sagte er."),
            (
                "Lies JOHANNES 3:16 heute.",
                "Lies Johannes drei, sechzehn heute.",
            ),
            (
                "Er kam AM 25. JULI an.",
                "Er kam am fünfundzwanzigsten Juli an.",
            ),
            ("Er lief 10 KM weit.", "Er lief zehn KM weit."),
            (
                "Im KAPITEL IV kam LUDWIG XIV.",
                "Im Kapitel vier kam Ludwig der Vierzehnte.",
            ),
            ("DER HERR IST MEIN HIRTE.", "Der herr ist mein hirte."),
            (
                "Er sagte: ICH BIN DER WEG, und ging.",
                "Er sagte: ich bin der Weg, und ging.",
            ),
            ("Die DREI sind EINS.", "Die drei sind eins."),
            ("Er wohnt im HAUS am See.", "Er wohnt im Haus am See."),
        ],
    );
    unchanged(
        "de",
        &[
            "Er studiert an der TU Berlin.",
            "Die USA, die EU, die UNO und die BBC.",
        ],
    );
}

#[test]
fn phrases_of_common_and_long_words_in_capitals() {
    check(
        "de",
        &[
            (
                "Dieser Jesus ist BEIDES, HERR UND CHRISTUS.",
                "Dieser Jesus ist beides, Herr und christus.",
            ),
            (
                "Diese Hoffnung ist ER SELBST.",
                "Diese Hoffnung ist er selbst.",
            ),
        ],
    );
    unchanged("de", &["Er sah die CIA, NSA UND FBI."]);
}

#[test]
fn abbreviated_books_before_a_reference_in_capitals() {
    check(
        "de",
        &[
            ("Lies RÖM. 8:3 heute.", "Lies Römer acht, drei heute."),
            (
                "Lies HEBR. 13:8 heute.",
                "Lies Hebräer dreizehn, acht heute.",
            ),
            (
                "Der BVB 2:1 gegen Bayern.",
                "Der BVB zwei, eins gegen Bayern.",
            ),
            (
                "Ein Bild in HD 16:9 heute.",
                "Ein Bild in HD sechzehn, neun heute.",
            ),
        ],
    );
}

#[test]
fn short_sentences_of_common_words_in_capitals() {
    check(
        "de",
        &[("Wer war es? ER! Natürlich.", "Wer war es? Er! Natürlich.")],
    );
}

#[test]
fn bible_references() {
    check(
        "de",
        &[
            ("1 Johannes 5,18", "erster Johannes fünf, achtzehn"),
            ("I Petrus 1,20", "erster Petrus eins, zwanzig"),
            (
                "Joh 3,16-18; 4,1",
                "Johannes drei, sechzehn bis achtzehn; vier, eins",
            ),
            ("1. Kor 13,4", "erster Korinther dreizehn, vier"),
            ("Röm 8,28", "Römer acht, achtundzwanzig"),
            ("Röm 8,28.31", "Römer acht, achtundzwanzig, einunddreißig"),
            ("2. Mose 20,1-17", "zweite Mose zwanzig, eins bis siebzehn"),
            ("1. Könige 3,5", "erste Könige drei, fünf"),
            (
                "1 Johannes 5:18; 6:10",
                "erster Johannes fünf, achtzehn; sechs, zehn",
            ),
            ("Er kam um 6:10 Uhr.", "Er kam um sechs Uhr zehn."),
            (
                "Es kostet 3,16 Euro.",
                "Es kostet drei Komma eins sechs Euro.",
            ),
            ("Am 3,5 Prozent", "Am drei Komma fünf Prozent"),
            ("Der 1. Mai", "Der erste Mai"),
        ],
    );
    unchanged("de", &["Joh 3,16x"]);
}

#[test]
fn numbers_and_times_by_a_book_name() {
    check(
        "de",
        &[
            (
                "Ich war zum 1. Mal 3 Tage dort.",
                "Ich war zum ersten Mal drei Tage dort.",
            ),
            ("Beim 3. Mal 7 Tore", "Beim dritten Mal sieben Tore"),
            (
                "Das 2. Mal 3,5 Liter.",
                "Das zweite Mal drei Komma fünf Liter.",
            ),
            (
                "Lies Röm 8,28. 30 Leute kamen.",
                "Lies Römer acht, achtundzwanzig. dreißig Leute kamen.",
            ),
            (
                "Noten: Markus 2,3 und Lukas 1,7.",
                "Noten: Markus zwei Komma drei und Lukas eins Komma sieben.",
            ),
            (
                "Lukas 1,85 m groß.",
                "Lukas eins Komma acht fünf Meter groß.",
            ),
            ("Johannes 3,16", "Johannes drei Komma eins sechs"),
            ("Hi 3,5", "Hi drei Komma fünf"),
            ("Ri 3,5", "Ri drei Komma fünf"),
            ("Gen 3,5", "Gen drei Komma fünf"),
            ("Dan 3,5", "Dan drei Komma fünf"),
            ("Röm. 3,5 Prozent", "Röm. drei Komma fünf Prozent"),
            (
                "Er erhob Klage. 3,5 Millionen Euro fehlen.",
                "Er erhob Klage. drei Komma fünf Millionen Euro fehlen.",
            ),
            ("MAL 3:10 HEUTE.", "Mal drei Uhr zehn heute."),
            ("1 Gen 3 Tage", "ein Gen drei Tage"),
        ],
    );
}

#[test]
fn first_names_by_a_number() {
    check(
        "de",
        &[
            (
                "Noten: Tim 2,3 und Jan 1,7.",
                "Noten: Tim zwei Komma drei und Jan eins Komma sieben.",
            ),
            ("Johannes 3,16; 4,1", "Johannes drei, sechzehn; vier, eins"),
            ("1 Tim 3,16", "erster Timotheus drei, sechzehn"),
            ("2 Johannes 12", "zweiter Johannes zwölf"),
        ],
    );
    unchanged("de", &["Note Lukas 1,7-2,3 im Schnitt."]);
}

#[test]
fn first_name_books_before_a_time_marker() {
    check(
        "de",
        &[
            ("Phil 6:30 Uhr", "Phil sechs Uhr dreißig"),
            ("Phil 4,13", "Phil vier Komma eins drei"),
            ("Tim 2,3", "Tim zwei Komma drei"),
        ],
    );
}

#[test]
fn abbreviated_months_and_weekdays() {
    check(
        "de",
        &[
            (
                "25. Dez. 2024",
                "fünfundzwanzigster Dezember zweitausendvierundzwanzig",
            ),
            (
                "am 3. Okt. 1990",
                "am dritten Oktober neunzehnhundertneunzig",
            ),
            ("Mo., 6. Jan.", "Montag, sechster Januar."),
            (
                "So 6. Jan. 2025",
                "Sonntag sechster Januar zweitausendfünfundzwanzig",
            ),
            ("seit Feb. 2024", "seit Februar zweitausendvierundzwanzig"),
        ],
    );
    unchanged("de", &["So ist es.", "Do it.", "Mi casa.", "Jan kommt."]);
}

#[test]
fn durations_and_more_units() {
    check(
        "de",
        &[
            ("1 h", "eine Stunde"),
            ("3 h", "drei Stunden"),
            ("1,5 h", "eins Komma fünf Stunden"),
            ("90 min", "neunzig Minuten"),
            ("1 Min.", "eine Minute."),
            ("1,5 s", "eins Komma fünf Sekunden"),
            ("1 Std. 20 Min.", "eine Stunde zwanzig Minuten."),
            ("1 h 20 min", "eine Stunde zwanzig Minuten"),
            ("2 Std", "zwei Stunden"),
            ("30 Sek", "dreißig Sekunden"),
            ("1 GB", "ein Gigabyte"),
            ("16 GB", "sechzehn Gigabyte"),
            ("3,2 GHz", "drei Komma zwei Gigahertz"),
            ("33 cl", "dreiunddreißig Zentiliter"),
            ("2 l", "zwei Liter"),
            ("1,80 m", "eins Komma acht null Meter"),
        ],
    );
    check("de", &[("um 12.30 Uhr", "um zwölf Uhr dreißig")]);
    unchanged("de", &["12h30"]);
}

#[test]
fn abbreviated_months_in_capitals() {
    check(
        "de",
        &[(
            "AM 25. DEZ. 2024 KAM ER.",
            "Am fünfundzwanzigsten Dezember zweitausendvierundzwanzig kam er.",
        )],
    );
}

#[test]
fn a_sentence_after_a_month_and_hours_as_a_time() {
    check(
        "de",
        &[
            (
                "Ich sprach mit Jan. 3 Leute kamen.",
                "Ich sprach mit Jan. drei Leute kamen.",
            ),
            ("Er hat 1 Min. gewartet.", "Er hat eine Minute gewartet."),
            (
                "Er hat 2 Sek. gebraucht.",
                "Er hat zwei Sekunden gebraucht.",
            ),
            ("Um 12 h ist Pause", "Um zwölf h ist Pause"),
            ("ab 9 h", "ab neun h"),
        ],
    );
}

#[test]
fn a_sentence_after_a_day_and_month_and_a_time_in_hours_and_minutes() {
    check(
        "de",
        &[
            (
                "Er kam am 3. Jan. 5 Leute warteten.",
                "Er kam am drei. Jan. fünf Leute warteten.",
            ),
            ("Um 14 h 30 min", "Um vierzehn Stunden dreißig Minuten"),
        ],
    );
}

#[test]
fn durations_after_a_preposition() {
    check(
        "de",
        &[
            (
                "Nach 1 Std. 30 Min. kam er.",
                "Nach eine Stunde dreißig Minuten kam er.",
            ),
            ("Seit 2 h 10 min", "Seit zwei Stunden zehn Minuten"),
        ],
    );
}

#[test]
fn amounts_mixed_numbers_signs_scores_and_ratios() {
    check(
        "de",
        &[
            ("1,2 Mio. €", "eins Komma zwei Millionen Euro"),
            ("1 Mio. €", "eine Million Euro"),
            ("1 Mio €", "eine Million Euro"),
            ("2,5 Mrd. $", "zwei Komma fünf Milliarden Dollar"),
            ("2,5 k€", "zweitausendfünfhundert Euro"),
            ("1 Tsd. €", "tausend Euro"),
            (
                "Er zahlte €1,2 Mio. Dann ging er.",
                "Er zahlte eins Komma zwei Millionen Euro. Dann ging er.",
            ),
            ("2 1/2", "zweieinhalb"),
            ("1 1/2 Stunden", "eineinhalb Stunden"),
            ("21 1/2", "einundzwanzigeinhalb"),
            ("3 1/4", "dreieinviertel"),
            ("3 3/4", "dreidreiviertel"),
            ("3 × 5", "drei mal fünf"),
            ("10 - 3 = 7", "zehn minus drei gleich sieben"),
            ("3 < 4", "drei kleiner als vier"),
            ("±5", "plus minus fünf"),
            ("5x", "fünf mal"),
            ("1x", "ein mal"),
            ("×2", "mal zwei"),
            ("24/7", "vierundzwanzig sieben"),
            ("50/50", "fifty-fifty"),
            ("gewann 3:1", "gewann drei zu eins"),
            ("mit 3:1 gewonnen", "mit drei zu eins gewonnen"),
            ("ein 2:0 Sieg", "ein zwei zu null Sieg"),
            ("im Format 16:9", "im Format sechzehn zu neun"),
            ("um 16:30", "um sechzehn Uhr dreißig"),
            ("Joh 3:16", "Johannes drei, sechzehn"),
        ],
    );
    check(
        "de",
        &[
            (
                "Sie verloren 2-3 Spiele.",
                "Sie verloren zwei bis drei Spiele.",
            ),
            ("Er verlor 10-15 Kilo.", "Er verlor zehn bis fünfzehn Kilo."),
            (
                "Stand 14:00 Uhr: alles gut.",
                "Stand vierzehn Uhr: alles gut.",
            ),
            ("Stand 15:30 Uhr", "Stand fünfzehn Uhr dreißig"),
            ("Sieg 18:00 Uhr", "Sieg achtzehn Uhr"),
            (
                "Es kostet €5 Mio. im Jahr.",
                "Es kostet fünf Millionen Euro im Jahr.",
            ),
            (
                "Es kostet €5 Mio. Dann.",
                "Es kostet fünf Millionen Euro. Dann.",
            ),
            ("R$ 5", "R$ fünf"),
            (
                "Er zahlte € 5 Mrd., dann ging er.",
                "Er zahlte fünf Milliarden Euro, dann ging er.",
            ),
            ("(€ 5 Mio.) dafür", "(fünf Millionen Euro) dafür"),
            ("€ 5 Mio.; dann", "fünf Millionen Euro; dann"),
            ("€5 Mio.: viel", "fünf Millionen Euro: viel"),
            ("€5 Mio.!", "fünf Millionen Euro!"),
            ("€5 Mio.", "fünf Millionen Euro."),
            (
                "Kiel gewann 21:19 gegen Flensburg",
                "Kiel gewann einundzwanzig zu neunzehn gegen Flensburg",
            ),
            (
                "gewann 21:19, 22:20",
                "gewann einundzwanzig zu neunzehn, zweiundzwanzig zu zwanzig",
            ),
            ("Endstand 21:19", "Endstand einundzwanzig Uhr neunzehn"),
            ("Format 12:30", "Format zwölf zu dreißig"),
            ("Im Maßstab 1:10", "Im Maßstab eins zu zehn"),
            (
                "Modell im Maßstab 1:18",
                "Modell im Maßstab eins zu achtzehn",
            ),
            (
                "Mischungsverhältnis 1:50",
                "Mischungsverhältnis eins zu fünfzig",
            ),
            (
                "Er verlor 2:15 auf den Sieger.",
                "Er verlor zwei Uhr fünfzehn auf den Sieger.",
            ),
            ("gewann 10:30 morgens", "gewann zehn Uhr dreißig morgens"),
        ],
    );
    unchanged("de", &["16:9", "3:1", "Joh 3,16x", "4x4", "x2"]);
    keeps_sentences(
        "de",
        &[
            "Er zahlte €1,2 Mio. Dann 5x. Ende.",
            "Es kostet €5 Mio. Dann € 5 Mio., dann.",
        ],
    );
}

#[test]
fn times_with_seconds() {
    check(
        "de",
        &[
            (
                "Um 1:30:45 Uhr.",
                "Um ein Uhr dreißig und fünfundvierzig Sekunden.",
            ),
            (
                "um 13:30:45",
                "um dreizehn Uhr dreißig und fünfundvierzig Sekunden",
            ),
            (
                "Er lief 2:05:30.",
                "Er lief zwei Stunden fünf Minuten dreißig Sekunden.",
            ),
        ],
    );
    unchanged("de", &["um 25:00:00", "12:61:00", "Maßstab 1:10:20"]);
}

#[test]
fn ranges_of_times() {
    check(
        "de",
        &[
            ("Geöffnet 9-17 Uhr.", "Geöffnet neun bis siebzehn Uhr."),
            ("9:00-17:00 Uhr", "neun Uhr bis siebzehn Uhr"),
        ],
    );
}

#[test]
fn months_with_years_quarters_and_decades() {
    check("de", &[("Q5 2024", "Q5 zweitausendvierundzwanzig")]);
    check(
        "de",
        &[
            ("Im 12/2024.", "Im Dezember zweitausendvierundzwanzig."),
            (
                "Am 2024/12/25.",
                "Am fünfundzwanzigsten Dezember zweitausendvierundzwanzig.",
            ),
            (
                "Im Q3 2024 stiegen sie.",
                "Im dritten Quartal zweitausendvierundzwanzig stiegen sie.",
            ),
            (
                "Q4 2023 war gut",
                "Viertes Quartal zweitausenddreiundzwanzig war gut",
            ),
            ("im 4. Quartal", "im vierten Quartal"),
            ("Die 60er Jahre.", "Die sechziger Jahre."),
            ("Die 1960er Jahre.", "Die neunzehnhundertsechziger Jahre."),
            ("die 1960er-Jahre", "die neunzehnhundertsechziger Jahre"),
            ("In den 60ern.", "In den sechzigern."),
            ("die 68er", "die achtundsechziger"),
            ("ein 5er", "ein fünfer"),
            ("die 2010er", "die zweitausendzehner"),
            (
                "1965-66",
                "neunzehnhundertfünfundsechzig bis neunzehnhundertsechsundsechzig",
            ),
        ],
    );
    unchanged("de", &["60erJahre", "Q3", "05er", "12345er", "2010-11"]);
}

#[test]
fn quarters_names_clock_times_and_ratios_in_context() {
    check(
        "de",
        &[
            (
                "Am 25.12.2024 13:30:45",
                "Am fünfundzwanzigsten Dezember zweitausendvierundzwanzig dreizehn Uhr dreißig und fünfundvierzig Sekunden",
            ),
            (
                "Der Audi Q3 2024 kommt.",
                "Der Audi Q3 zweitausendvierundzwanzig kommt.",
            ),
            (
                "ein Q3 2024 Modell",
                "ein Q3 zweitausendvierundzwanzig Modell",
            ),
            ("die 60er und 70er", "die sechziger und siebziger"),
        ],
    );
    unchanged("de", &["Dünger 10:10:10", "NPK 20:20:20"]);
}

#[test]
fn clock_times_before_a_preposition() {
    check(
        "de",
        &[
            (
                "Der Zug fährt um 13:30:45 nach Hamburg.",
                "Der Zug fährt um dreizehn Uhr dreißig und fünfundvierzig Sekunden nach Hamburg.",
            ),
            (
                "Um 13:30:45 in Berlin.",
                "Um dreizehn Uhr dreißig und fünfundvierzig Sekunden in Berlin.",
            ),
            (
                "Q3 2024 war gut",
                "Drittes Quartal zweitausendvierundzwanzig war gut",
            ),
        ],
    );
}

#[test]
fn postal_codes_identifiers_codes_and_phones() {
    check(
        "de",
        &[
            (
                "Hauptstr. 5, 10115 Berlin",
                "Hauptstraße fünf, eins null eins eins fünf Berlin",
            ),
            ("10115 Berlin", "eins null eins eins fünf Berlin"),
            (
                "Unter den Linden 77, 10117 Berlin",
                "Unter den Linden siebenundsiebzig, eins null eins eins sieben Berlin",
            ),
            (
                "60311 Frankfurt am Main",
                "sechs null drei eins eins Frankfurt am Main",
            ),
            ("PLZ 10115", "PLZ eins null eins eins fünf"),
            ("Nr. 12345", "Nummer zwölftausenddreihundertfünfundvierzig"),
            ("Nr. 123456", "Nummer eins zwei drei vier fünf sechs"),
            (
                "Bestellung Nr. 12345",
                "Bestellung Nummer eins zwei drei vier fünf",
            ),
            ("[7 000 Mann]", "[siebentausend Mann]"),
            (
                "Konto 12345678",
                "Konto eins zwei drei vier fünf sechs sieben acht",
            ),
            (
                "Kundennummer 00123",
                "Kundennummer null null eins zwei drei",
            ),
            (
                "ISBN 978-3-16-148410-0",
                "ISBN neun sieben acht, drei, eins sechs, eins vier acht vier eins null, null",
            ),
            (
                "IBAN DE89 3704 0044 0532 0130 00",
                "IBAN DE acht neun, drei sieben null vier, null null vier vier, null fünf drei zwei, null eins drei null, null null",
            ),
            ("Flug LH 400", "Flug LH vier null null"),
            ("Raum 4B", "Raum vier B"),
            ("Gleis 9B", "Gleis neun B"),
            (
                "Tel.: 030 1234567",
                "Telefon: null drei null, eins zwei drei vier fünf sechs sieben",
            ),
            (
                "030 12345678",
                "null drei null, eins zwei drei vier fünf sechs sieben acht",
            ),
            (
                "0171-1234567",
                "null eins sieben eins, eins zwei drei vier fünf sechs sieben",
            ),
            (
                "Es kamen, 12345 Menschen.",
                "Es kamen, zwölftausenddreihundertfünfundvierzig Menschen.",
            ),
            ("12345 Euro", "zwölftausenddreihundertfünfundvierzig Euro"),
            ("Es kamen 10000 Menschen.", "Es kamen zehntausend Menschen."),
        ],
    );
    unchanged("de", &["MP3 und COVID-19", "2010-11", "Gleis B"]);
    keeps_sentences("de", &["Telefon: 030 1234567. Danke."]);
}

#[test]
fn numbers_with_a_letter() {
    check(
        "de",
        &[
            ("Nr. 132A", "Nummer hundertzweiunddreißig A"),
            ("Kapitel 3A", "Kapitel drei A"),
            ("S. 12A", "Seite zwölf A"),
            ("Nr. 12A oder 12B", "Nummer zwölf A oder zwölf B"),
        ],
    );
    unchanged("de", &["132A", "64-0206B", "S 12A", "Nr 12A"]);
}

#[test]
fn identifiers_phones_and_postal_codes_next_to_counts() {
    check(
        "de",
        &[
            (
                "Kundennummer 123456 bitte angeben.",
                "Kundennummer eins zwei drei vier fünf sechs bitte angeben.",
            ),
            (
                "Konto 12345678 ist leer.",
                "Konto eins zwei drei vier fünf sechs sieben acht ist leer.",
            ),
            (
                "(2024) 12 345 Menschen.",
                "(zweitausendvierundzwanzig) zwölftausenddreihundertfünfundvierzig Menschen.",
            ),
            (
                "Tel. (030) 1234567",
                "Telefon null drei null, eins zwei drei vier fünf sechs sieben",
            ),
            (
                "Im Jahr 2024, 12345 Menschen, die kamen.",
                "Im Jahr zweitausendvierundzwanzig, zwölftausenddreihundertfünfundvierzig Menschen, die kamen.",
            ),
            (
                "Damals, 12345 Besucher, also viele.",
                "Damals, zwölftausenddreihundertfünfundvierzig Besucher, also viele.",
            ),
            (
                "10117 Berlin, Deutschland",
                "zehntausendeinhundertsiebzehn Berlin, Deutschland",
            ),
        ],
    );
    unchanged(
        "de",
        &[
            "Er verlor 250-1450 Euro.",
            "Von 250-1450 Metern.",
            "Zwischen 450-1750 Menschen.",
            "030/1234567",
        ],
    );
}

#[test]
fn adressen_links_handles_und_hashtags() {
    check(
        "de",
        &[
            ("Schreib an max@web.de.", "Schreib an max at web Punkt de."),
            (
                "max_mustermann@gmx.net",
                "max Unterstrich mustermann at gmx Punkt net",
            ),
            (
                "www.beispiel.de/kontakt",
                "w w w Punkt beispiel Punkt de Schrägstrich kontakt",
            ),
            (
                "https://bahn.de/a-b",
                "bahn Punkt de Schrägstrich a Bindestrich b",
            ),
            ("@handle", "at handle"),
            ("#Bundestag", "Hashtag Bundestag"),
        ],
    );
    unchanged("de", &["C#", "beispiel.de", "Ende.De nada"]);
}

#[test]
fn versionen_und_dateinamen() {
    check(
        "de",
        &[
            ("Version 2.3", "Version zwei Punkt drei"),
            ("Version 2.0.1", "Version zwei Punkt null Punkt eins"),
            ("v1.2.3", "Version eins Punkt zwei Punkt drei"),
            ("datei.txt", "datei Punkt TXT"),
        ],
    );
    check(
        "de",
        &[(
            "am 25.07.1965",
            "am fünfundzwanzigsten Juli neunzehnhundertfünfundsechzig",
        )],
    );
}

#[test]
fn strassen() {
    check(
        "de",
        &[
            ("Hauptstr. 5", "Hauptstraße fünf"),
            ("Bahnhofstr. 12, Berlin", "Bahnhofstraße zwölf, Berlin"),
            ("in der Hauptstr., wo", "in der Hauptstraße, wo"),
            ("in der Hauptstr. Dann", "in der Hauptstraße. Dann"),
            ("in der Berliner Str. 5", "in der Berliner Straße fünf"),
            ("St. Peter", "Sankt Peter"),
        ],
    );
    unchanged(
        "de",
        &[
            "Instr.",
            "Str.",
            "hauptstr.",
            "Hauptstr",
            "Hauptstr.5",
            "Str. Peter",
        ],
    );
    check(
        "de",
        &[
            ("Instr. 5", "Instr. fünf"),
            ("Str. 5", "Str. fünf"),
            ("hauptstr. 5", "hauptstr. fünf"),
        ],
    );
}

#[test]
fn strassen_und_andere_abkuerzungen() {
    check(
        "de",
        &[
            ("Neustr. 3", "Neustraße drei"),
            ("Steinstr. 4", "Steinstraße vier"),
            (
                "Die Lindenstr.\n\nDann gingen wir.",
                "Die Lindenstraße.\n\nDann gingen wir.",
            ),
            (
                "Die Version 1.12.2024",
                "Die Version erster Dezember zweitausendvierundzwanzig",
            ),
        ],
    );
    unchanged(
        "de",
        &[
            "Konstr. von",
            "Demonstr. am",
            "Die Industr. wächst",
            "Die Registr. ist",
        ],
    );
    keeps_sentences(
        "de",
        &["Die Lindenstr.\n\nDann gingen wir.", "In der Hauptstr."],
    );
}

#[test]
fn a_date_after_a_weekday_and_a_preposition() {
    check(
        "de",
        &[
            ("Am Mo., 6. Jan.", "Am Montag, sechsten Januar."),
            ("am Mo. 6. Jan. kam er", "am Montag sechsten Januar kam er"),
            (
                "vom Fr., 10. Jan. bis zum So., 12. Jan.",
                "vom Freitag, zehnten Januar bis zum Sonntag, zwölften Januar.",
            ),
            ("Am Montag, 6. Januar", "Am Montag, sechsten Januar"),
            ("Der Mo., 6. Jan. war", "Der Montag, sechste Januar war"),
            ("Montag, 6. Januar", "Montag, sechster Januar"),
            ("Mo., 6. Jan. war", "Montag, sechster Januar war"),
        ],
    );
}

#[test]
fn abbreviated_books_read_with_their_names() {
    check(
        "de",
        &[
            (
                "Öffnungszeiten: Mo. 10:30, Mi. 10:30",
                "Öffnungszeiten: Mo. zehn Uhr dreißig, Mi. zehn Uhr dreißig",
            ),
            ("Termin: Mi. 14:00 Uhr", "Termin: Mi. vierzehn Uhr"),
            ("Kla. 10:00", "Kla. zehn Uhr"),
            ("Kla. 12.30 Uhr", "Kla. zwölf Uhr dreißig"),
            ("Kla. 3.22", "Klagelieder drei, zweiundzwanzig"),
            ("Röm. 8,28", "Römer acht, achtundzwanzig"),
            ("Röm. 8:28", "Römer acht, achtundzwanzig"),
            ("Offb. 3,20", "Offenbarung drei, zwanzig"),
            ("1. Kor 13,4", "erster Korinther dreizehn, vier"),
            ("(Joh.3.16)", "(Johannes drei, sechzehn)"),
            ("Eph 5,18;6,10", "Epheser fünf, achtzehn; sechs, zehn"),
        ],
    );
    check(
        "de",
        &[
            ("Mi 10:30", "Mi zehn Uhr dreißig"),
            ("Röm. 8 Leute", "Röm. acht Leute"),
        ],
    );
    unchanged("de", &["Röm.", "Offb"]);
}

#[test]
fn phone_numbers_after_a_country_code() {
    unchanged("de", &["+1 000 Besucher", "+1.000 Besucher"]);
    check(
        "de",
        &[(
            "+49 30 1234567",
            "plus vier neun, drei null, eins zwei drei vier fünf sechs sieben",
        )],
    );
}

#[test]
fn roman_numbered_books_and_comma_references() {
    check(
        "de",
        &[
            ("I Sam. 15,22", "erster Samuel fünfzehn, zweiundzwanzig"),
            ("II Kor.5,10", "zweiter Korinther fünf, zehn"),
            ("Markus 2,3-5", "Markus zwei, drei bis fünf"),
            ("Markus 2,3", "Markus zwei Komma drei"),
        ],
    );
    unchanged("de", &["Lukas 1,7-2,3", "Lukas 2,3-5 kg"]);
}

#[test]
fn weekdays_and_months_before_times_are_no_books() {
    check(
        "de",
        &[
            (
                "Am 2 Mo. 10:30 kommt er.",
                "Am zwei Mo. zehn Uhr dreißig kommt er.",
            ),
            (
                "Treffen jeden 1. Mo. 19:30",
                "Treffen jeden eins. Mo. neunzehn Uhr dreißig",
            ),
            ("2. Mo. 20:30", "zwei. Mo. zwanzig Uhr dreißig"),
            ("2. Mo. 20:3", "zweite Mose zwanzig, drei"),
            ("1. Mo. 3:15-17", "erste Mose drei, fünfzehn bis siebzehn"),
            ("Lies 1. Mo. 3,15", "Lies erste Mose drei, fünfzehn"),
            ("1. Mo. 1,1", "erste Mose eins, eins"),
            ("Am 2 Mär. 10:30", "Am zwei Mär. zehn Uhr dreißig"),
            ("Lies 1 Mo. 3,15", "Lies erste Mose drei, fünfzehn"),
            ("Am 2. Mo. 10:00 Uhr", "Am zwei. Mo. zehn Uhr"),
            ("1 Mo. 3,15", "erste Mose drei, fünfzehn"),
            ("2. Mo. 20,3", "zweite Mose zwanzig, drei"),
            ("5. Mose 6,4-9", "fünfte Mose sechs, vier bis neun"),
            ("4. Mose 3,5", "vierte Mose drei, fünf"),
            ("5. Mo. 6,4", "fünfte Mose sechs, vier"),
            ("6. Mose 3,5", "sechster Mose drei Komma fünf"),
        ],
    );
}

#[test]
fn falling_ranges_after_a_book_are_numbers() {
    unchanged("de", &["Markus 12,50-15", "Hiob 3,5-4"]);
    check(
        "de",
        &[("Johannes 3,16-18", "Johannes drei, sechzehn bis achtzehn")],
    );
}

#[test]
fn references_with_a_space_at_the_separator() {
    check(
        "de",
        &[
            ("(1. Petrus 5, 7)", "(erster Petrus fünf, sieben)"),
            (
                "(2. Kor 5. 18-19)",
                "(zweiter Korinther fünf, achtzehn bis neunzehn)",
            ),
            ("(1. Joh 1 :9)", "(erster Johannes eins, neun)"),
            ("(2. Tim. 3)", "(zweiter Timotheus drei)"),
            ("um 6: 10", "um sechs: zehn"),
            ("Johannes hat 2: 3 Kinder", "Johannes hat zwei: drei Kinder"),
            (
                "Kapitel 5. 18 Leute kamen.",
                "Kapitel fünf. achtzehn Leute kamen.",
            ),
            (
                "Er liest Johannes 5. 18 Leute kamen.",
                "Er liest Johannes fünf. achtzehn Leute kamen.",
            ),
        ],
    );
    keeps_sentences(
        "de",
        &[
            "Kapitel 5. 18 Leute kamen.",
            "Er liest Johannes 5. 18 Leute kamen.",
        ],
    );
}

#[test]
fn a_verse_may_start_with_a_zero_after_a_book_name() {
    check(
        "de",
        &[
            ("1. Mo. 3,05", "erste Mose drei, fünf"),
            ("Ps 119,05", "Psalm hundertneunzehn, fünf"),
            ("Röm 8,01", "Römer acht, eins"),
        ],
    );
}
