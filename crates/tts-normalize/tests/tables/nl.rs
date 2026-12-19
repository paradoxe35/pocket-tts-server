use super::{check, keeps_sentences, unchanged};

#[test]
fn basics() {
    check(
        "nl",
        &[
            (
                "Op 25 juli 1965 om 12:30 kwamen 1.000 mensen, 2,5 %.",
                "Op vijfentwintig juli negentienvijfenzestig om twaalf uur dertig kwamen duizend mensen, twee komma vijf procent.",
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
                "Willem de Derde, hoofdstuk drie",
            ),
            ("A & B, 3 m", "A en B, drie meter"),
        ],
    );
    unchanged("nl", &["3.5", "1ste2", "Version 2.0.1", "2ste", "1de"]);
}

#[test]
fn cardinals() {
    check(
        "nl",
        &[
            ("0", "nul"),
            ("1", "één"),
            ("11", "elf"),
            ("16", "zestien"),
            ("21", "eenentwintig"),
            ("31", "eenendertig"),
            ("23", "drieëntwintig"),
            ("99", "negenennegentig"),
            ("100", "honderd"),
            ("101", "honderdeen"),
            ("121", "honderdeenentwintig"),
            ("1000", "duizend"),
            ("1001", "duizend één"),
            ("2000", "tweeduizend"),
            ("21000", "eenentwintigduizend"),
            ("1.234", "duizend tweehonderdvierendertig"),
            ("1.100", "duizend honderd"),
            ("1.999 mensen", "duizend negenhonderdnegenennegentig mensen"),
            ("1.000.000", "één miljoen"),
            ("2.500.000", "twee miljoen vijfhonderdduizend"),
            ("100 000 000", "honderd miljoen"),
            ("1 000 000 000", "één miljard"),
            ("-4", "min vier"),
            ("007", "nul nul zeven"),
        ],
    );
    unchanged("nl", &["COVID-19", "x86_64", "A4", "3D"]);
}

#[test]
fn decimals_and_percent() {
    check(
        "nl",
        &[
            ("3,14", "drie komma veertien"),
            ("0,05", "nul komma nul vijf"),
            ("2,50", "twee komma vijftig"),
            (
                "1.234,56",
                "duizend tweehonderdvierendertig komma zesenvijftig",
            ),
            ("25 %", "vijfentwintig procent"),
            ("3,5%", "drie komma vijf procent"),
            ("10-20 %", "tien tot twintig procent"),
        ],
    );
    unchanged("nl", &["192.168.1.1", "1,2,3"]);
}

#[test]
fn ordinals() {
    check(
        "nl",
        &[
            ("de 1e", "de eerste"),
            ("de 1ste", "de eerste"),
            ("de 2de", "de tweede"),
            ("de 3de", "de derde"),
            ("de 4e", "de vierde"),
            ("de 8ste", "de achtste"),
            ("de 19de", "de negentiende"),
            ("de 20ste", "de twintigste"),
            ("de 100ste", "de honderdste"),
            ("de 101ste", "de honderdeerste"),
            ("de 102de", "de honderdtweede"),
            ("de 1000ste", "de duizendste"),
            ("de 1000000ste", "de miljoenste"),
            ("de 19e eeuw", "de negentiende eeuw"),
            ("de XIXe eeuw", "de negentiende eeuw"),
            ("de XIX eeuw", "de negentiende eeuw"),
            ("de XIXde eeuw", "de negentiende eeuw"),
            ("de Ve Republiek", "de vijfde Republiek"),
        ],
    );
    // The suffix must fit the number.
    unchanged("nl", &["2ste", "1de", "102ste", "20de", "1e2", "XXde"]);
}

#[test]
fn years_and_dates() {
    check(
        "nl",
        &[
            ("1965", "negentienvijfenzestig"),
            ("in 1900", "in negentienhonderd"),
            ("in 1905", "in negentienhonderdvijf"),
            ("1100", "elfhonderd"),
            ("2000", "tweeduizend"),
            ("2008", "tweeduizend acht"),
            ("in 2024", "in tweeduizend vierentwintig"),
            ("3 oktober 1990", "drie oktober negentiennegentig"),
            ("1 mei", "één mei"),
            ("1965-1970", "negentienvijfenzestig tot negentienzeventig"),
            ("15-03-2024", "vijftien maart tweeduizend vierentwintig"),
            ("15.03.2024", "vijftien maart tweeduizend vierentwintig"),
            ("2024-03-15", "vijftien maart tweeduizend vierentwintig"),
            ("300 v. Chr.", "driehonderd voor Christus."),
        ],
    );
    unchanged("nl", &["32-13-2024", "2024-13-45"]);
}

#[test]
fn times() {
    check(
        "nl",
        &[
            ("om 8 uur", "om acht uur"),
            ("om 1 uur", "om één uur"),
            ("om 12:30", "om twaalf uur dertig"),
            ("12.30 uur", "twaalf uur dertig"),
            ("om 13.45 uur", "om dertien uur vijfenveertig"),
            ("1:00 uur", "één uur"),
            ("0:15", "nul uur vijftien"),
            ("van 9:00-17:00 uur", "van negen uur tot zeventien uur"),
            ("om 10:45.", "om tien uur vijfenveertig."),
        ],
    );
    unchanged("nl", &["om 25:00", "12:30:4", "12.30", "12.3 uur"]);
}

#[test]
fn ranges_references_units_degrees_fractions() {
    check(
        "nl",
        &[
            ("1-20", "één tot twintig"),
            ("pagina's 10–12", "pagina's tien tot twaalf"),
            ("5-10 km", "vijf tot tien kilometer"),
            ("Johannes 3:16", "Johannes drie, zestien"),
            ("Psalm 23:1-6", "Psalm drieëntwintig, één tot zes"),
            ("1 kg", "één kilogram"),
            ("2,5 km", "twee komma vijf kilometer"),
            ("100 m²", "honderd vierkante meter"),
            ("-5 °C", "min vijf graden Celsius"),
            ("1°", "één graad"),
            ("25°", "vijfentwintig graden"),
            ("37,5 °C", "zevenendertig komma vijf graden Celsius"),
            ("1/2", "een half"),
            ("3/4", "drie kwart"),
            ("½", "een half"),
        ],
    );
    unchanged("nl", &["3-1", "5G", "2010-11"]);
}

#[test]
fn currencies() {
    check(
        "nl",
        &[
            ("€ 5", "vijf euro"),
            ("5 €", "vijf euro"),
            ("€ 1,50", "één euro vijftig"),
            ("€ 0,99", "negenennegentig cent"),
            ("€ 0,01", "één cent"),
            ("€12", "twaalf euro"),
            ("100 EUR", "honderd euro"),
            ("$ 5", "vijf dollar"),
            ("2 £", "twee pond"),
            ("2 mln. euro", "twee miljoen euro"),
            ("3 mld. Daarna", "drie miljard. Daarna"),
        ],
    );
    unchanged("nl", &["€", "100$abc"]);
}

#[test]
fn symbols() {
    check(
        "nl",
        &[
            ("§ 5", "paragraaf vijf"),
            ("§§ 1-3", "paragrafen één tot drie"),
            ("A & B", "A en B"),
            ("en/of", "en of"),
            ("2 + 2 = 4", "twee plus twee is gelijk aan vier"),
            ("#1", "nummer één"),
            ("~50", "ongeveer vijftig"),
        ],
    );
    unchanged("nl", &["A&B", "C++", "§"]);
}

#[test]
fn roman_numerals() {
    check(
        "nl",
        &[
            ("Willem III", "Willem de Derde"),
            ("Lodewijk XIV", "Lodewijk de Veertiende"),
            ("paus Johannes Paulus II", "paus Johannes Paulus de Tweede"),
            ("hoofdstuk III", "hoofdstuk drie"),
            ("bijlage IV", "bijlage vier"),
            ("Deel II", "Deel twee"),
        ],
    );
    unchanged(
        "nl",
        &["Karel V", "Malcolm X", "deel", "MIX", "XXL", "Lie", "Vee"],
    );
}

#[test]
fn abbreviations() {
    check(
        "nl",
        &[
            ("dhr. Jansen", "de heer Jansen"),
            ("Dhr. Jansen", "De heer Jansen"),
            ("mevr. de Vries", "mevrouw de Vries"),
            ("Mevr. Smit", "Mevrouw Smit"),
            ("dr. Bakker", "doctor Bakker"),
            ("Dr. Bakker", "doctor Bakker"),
            ("prof. Smit", "professor Smit"),
            ("prof. dr. Smit", "professor doctor Smit"),
            ("drs. Visser", "doctorandus Visser"),
            ("ir. Visser", "ingenieur Visser"),
            ("mr. Visser", "meester Visser"),
            ("St. Nicolaas", "Sint Nicolaas"),
            ("nr. 5", "nummer vijf"),
            ("Nr. 5", "nummer vijf"),
            ("blz. 12", "bladzijde twaalf"),
            ("art. 3", "artikel drie"),
            ("bijv. dit", "bijvoorbeeld dit"),
            ("Bijv. dit", "Bijvoorbeeld dit"),
            ("d.w.z. dit", "dat wil zeggen dit"),
            ("o.a. dit", "onder andere dit"),
            ("m.a.w. dit", "met andere woorden dit"),
            ("i.p.v. dit", "in plaats van dit"),
            ("m.b.t. dit", "met betrekking tot dit"),
            ("1 t/m 5", "één tot en met vijf"),
            ("ca. 50", "circa vijftig"),
            ("evt. incl. excl.", "eventueel inclusief exclusief"),
            ("300 v. Chr. en", "driehonderd voor Christus en"),
            ("800 n. Chr. Einde.", "achthonderd na Christus. Einde."),
            ("44 v.Chr. was", "vierenveertig voor Christus was"),
            ("appels enz. en", "appels enzovoort en"),
            ("appels enz.", "appels enzovoort."),
            ("appels e.d. Dan", "appels en dergelijke. Dan"),
        ],
    );
    unchanged(
        "nl",
        &["dr.x", "prof.x", "nr. een", "enz.x", "mr. de", "mr", "t/mx"],
    );
}

#[test]
fn sentence_ends_are_kept() {
    keeps_sentences(
        "nl",
        &[
            "Hij kwam in 1965. Zij kwam in 1970.",
            "Het kost € 5. Daarna € 3,50.",
            "Appels enz. Peren enz.",
            "Om 12:30 uur. Dan om 13 uur.",
            "In 300 v.Chr. Dan 300 n.Chr.",
            "Omzet 5 mln. Winst 1 mln.",
            "De 19e eeuw. De 20ste eeuw.",
        ],
    );
}

#[test]
fn a_capitalized_word_before_a_time() {
    check("nl", &[("Vergadering 9:00", "Vergadering negen uur")]);
}

#[test]
fn capitals() {
    check(
        "nl",
        &[
            (
                "DE IJSSEL STROOMT. HET IJSSELMEER.",
                "De ijssel stroomt. Het ijsselmeer.",
            ),
            ("IJSSELMEER IN DE ZOMER", "IJsselmeer in de zomer"),
            ("de IJSSEL stroomt", "de IJssel stroomt"),
            (
                "VERBODEN TOEGANG VOOR ONBEVOEGDEN.",
                "Verboden toegang voor onbevoegden.",
            ),
            ("DE HEER IS MIJN HERDER.", "De heer is mijn herder."),
            ("HOOFDSTUK IV", "Hoofdstuk vier"),
            ("WILLEM III WAS KONING.", "Willem de Derde was koning."),
        ],
    );
    unchanged("nl", &["de EU en de NS, het MP3 en de PDFs"]);
}

#[test]
fn short_sentences_in_capitals() {
    check(
        "nl",
        &[
            ("IJSLAND IS MOOI.", "IJsland is mooi."),
            ("HET IJS IS KOUD.", "Het ijs is koud."),
            ("WILLEM III WAS KONING.", "Willem de Derde was koning."),
            ("NEE DANK JE.", "Nee dank je."),
        ],
    );
}

#[test]
fn words_that_look_like_numerals_with_a_suffix() {
    check(
        "nl",
        &[("HET HUIS HEEFT EEN VIDE.", "Het huis heeft een vide.")],
    );
    unchanged("nl", &["Het huis heeft een VIDE boven de woonkamer."]);
}

#[test]
fn numerals_with_a_suffix_before_a_word_in_capitals() {
    check(
        "nl",
        &[
            ("DE VE REPUBLIEK IS FRANS.", "De vijfde republiek is frans."),
            ("DE IIE KLAS IS VOL.", "De tweede klas is vol."),
            (
                "HET HUIS HEEFT EEN VIDE BOVEN DE WOONKAMER.",
                "Het huis heeft een vide boven de woonkamer.",
            ),
            ("DE VIDE KLAS IS VOL.", "De vide klas is vol."),
        ],
    );
}

#[test]
fn a_numeral_with_a_suffix_in_a_sentence_in_capitals() {
    check(
        "nl",
        &[("DE XXSTE EEUW IS MOOI.", "De twintigste eeuw is mooi.")],
    );
}

#[test]
fn clauses_in_capitals_for_emphasis() {
    check(
        "nl",
        &[
            (
                "En Jezus antwoordde: IK BEN DE WEG EN DE WAARHEID, niemand komt.",
                "En Jezus antwoordde: ik ben de weg en de waarheid, niemand komt.",
            ),
            (
                "Ze keek naar de taart en zei NIET VOOR MIJ, dank je.",
                "Ze keek naar de taart en zei niet voor mij, dank je.",
            ),
            (
                "De NAVO TROEPEN kwamen aan bij de grens.",
                "De navo troepen kwamen aan bij de grens.",
            ),
            (
                "Ze spraken VAN DE EU EN HET IMF urenlang.",
                "Ze spraken van de EU en het IMF urenlang.",
            ),
            (
                "Druk op OK OF ESC om door te gaan.",
                "Druk op OK of ESC om door te gaan.",
            ),
            (
                "Druk op ESC DAN STOP om te sluiten.",
                "Druk op ESC dan stop om te sluiten.",
            ),
            (
                "Hij zei: OOK AL ZO ER NU TE ERG IS, en ging weg.",
                "Hij zei: ook al zo er nu te erg is, en ging weg.",
            ),
            (
                "Hij zei: AT GE ENG LA, en ging.",
                "Hij zei: at ge eng la, en ging.",
            ),
        ],
    );
}

#[test]
fn lone_words_and_pairs_in_capitals() {
    check(
        "nl",
        &[
            (
                "Deze drie NIET drie personen.",
                "Deze drie niet drie personen.",
            ),
            ("Er is maar EEN God.", "Er is maar een God."),
            ("Er is maar ÉÉN God.", "Er is maar één God."),
            ("GOD is goed.", "God is goed."),
            (
                "Lees JOHANNES 3:16 vandaag.",
                "Lees Johannes drie, zestien vandaag.",
            ),
            ("Hij kwam op 5 MEI.", "Hij kwam op vijf mei."),
            ("Hij liep 10 KM gisteren.", "Hij liep tien KM gisteren."),
            (
                "In HOOFDSTUK IV las LODEWIJK XIV.",
                "In Hoofdstuk vier las Lodewijk de Veertiende.",
            ),
            ("ER IS MAAR EEN GOD.", "Er is maar een god."),
            ("NEE, zei hij.", "Nee, zei hij."),
            ("Hij is de HEER.", "Hij is de heer."),
            ("IK BEN de weg.", "Ik ben de weg."),
        ],
    );
    unchanged("nl", &["De EU, de VS, de VN en de NAVO."]);
}

#[test]
fn phrases_of_common_and_long_words_in_capitals() {
    check(
        "nl",
        &[(
            "dat er EEN WOORD veranderd werd.",
            "dat er een woord veranderd werd.",
        )],
    );
}

#[test]
fn abbreviated_books_before_a_reference_in_capitals() {
    check(
        "nl",
        &[
            (
                "zoals gezegd wordt in MAL. 4:6 en verder.",
                "zoals gezegd wordt in Maleachi vier, zes en verder.",
            ),
            (
                "Lees ROM. 8:3 vandaag.",
                "Lees Romeinen acht, drie vandaag.",
            ),
            (
                "Hij komt OM 10:30 thuis.",
                "Hij komt om tien uur dertig thuis.",
            ),
            ("Het PSG 2:1 tegen Ajax.", "Het PSG twee, één tegen Ajax."),
        ],
    );
}

#[test]
fn bible_references() {
    check(
        "nl",
        &[
            (
                "1 Johannes 5:18; 6:10",
                "eerste Johannes vijf, achttien; zes, tien",
            ),
            ("I Korintiërs 13:4", "eerste Korintiërs dertien, vier"),
            ("2 Kon 2:11", "tweede Koningen twee, elf"),
            ("Joh 3,16", "Johannes drie, zestien"),
            (
                "Rom 8:28, 31, 35",
                "Romeinen acht, achtentwintig, eenendertig, vijfendertig",
            ),
            ("Hij kwam om 6:10.", "Hij kwam om zes uur tien."),
            ("Het kost 3,16 euro.", "Het kost drie komma zestien euro."),
        ],
    );
}

#[test]
fn numbers_by_a_book_name() {
    check(
        "nl",
        &[
            ("Johannes 3,5 punten", "Johannes drie komma vijf punten"),
            ("Hand 3,5", "Hand drie komma vijf"),
        ],
    );
}

#[test]
fn first_names_by_a_number() {
    check(
        "nl",
        &[
            (
                "Cijfers: Tim 7,5 en Jan 6,8.",
                "Cijfers: Tim zeven komma vijf en Jan zes komma acht.",
            ),
            ("2 Johannes 12", "tweede Johannes twaalf"),
        ],
    );
}

#[test]
fn first_name_books_before_a_time_marker() {
    check(
        "nl",
        &[
            ("Luc 2:11", "Luc twee, elf"),
            ("Luc 6:30 uur", "Luc zes uur dertig"),
        ],
    );
}

#[test]
fn abbreviated_months_and_weekdays() {
    check(
        "nl",
        &[
            (
                "25 dec. 2024",
                "vijfentwintig december tweeduizend vierentwintig",
            ),
            ("ma 6 jan.", "maandag zes januari."),
            ("3 mrt 2024", "drie maart tweeduizend vierentwintig"),
        ],
    );
    check("nl", &[("Jan 3 keer", "Jan drie keer")]);
    unchanged("nl", &["Jan komt.", "Ma is thuis."]);
}

#[test]
fn durations_and_more_units() {
    check(
        "nl",
        &[
            ("1 h", "één uur"),
            ("2 h 30 min", "twee uur dertig minuten"),
            ("90 min", "negentig minuten"),
            ("1 min", "één minuut"),
            ("1,5 s", "één komma vijf seconden"),
            ("16 GB", "zestien gigabyte"),
            ("33 cl", "drieëndertig centiliter"),
            ("1,80 m", "één komma tachtig meter"),
            ("1,5 miljoen", "één komma vijf miljoen"),
        ],
    );
}

#[test]
fn a_sentence_after_a_month_and_a_name() {
    check(
        "nl",
        &[
            (
                "Ik sprak met Jan. 3 mensen kwamen.",
                "Ik sprak met Jan. drie mensen kwamen.",
            ),
            ("Ik zag Jan 6 jan.", "Ik zag Jan zes januari."),
            ("5 min 3 is 2", "vijf min drie is twee"),
        ],
    );
    unchanged("nl", &["Ik sprak met Jan. Hij kwam."]);
}

#[test]
fn a_sentence_after_a_day_and_month_or_a_unit() {
    check(
        "nl",
        &[
            (
                "Hij kwam op 5 dec. 3 mensen wachtten.",
                "Hij kwam op vijf dec. drie mensen wachtten.",
            ),
            (
                "Hij liep 5 km. daarna rustte hij.",
                "Hij liep vijf kilometer. daarna rustte hij.",
            ),
        ],
    );
}

#[test]
fn durations_after_a_preposition() {
    check("nl", &[("tot 2 h 30 min", "tot twee uur dertig minuten")]);
}

#[test]
fn amounts_mixed_numbers_signs_scores_and_ratios() {
    check(
        "nl",
        &[
            ("€ 1,2 mln", "één komma twee miljoen euro"),
            ("1 mln €", "één miljoen euro"),
            ("3 mld €", "drie miljard euro"),
            ("2 1/2", "tweeënhalf"),
            ("1 1/2", "anderhalf"),
            ("3 1/2", "drieënhalf"),
            ("5 1/2", "vijfenhalf"),
            ("4 1/4", "vier en een kwart"),
            ("3 × 5", "drie bij vijf"),
            ("3 x 5 = 15", "drie keer vijf is gelijk aan vijftien"),
            ("2 x 3 m", "twee bij drie meter"),
            ("10 - 3 = 7", "tien min drie is gelijk aan zeven"),
            ("3 < 4", "drie kleiner dan vier"),
            ("±5", "plus of min vijf"),
            ("5x", "vijf keer"),
            ("×2", "keer twee"),
            ("24/7", "vierentwintig zeven"),
            ("50/50", "fifty-fifty"),
            ("won 3-1", "won drie tegen één"),
            ("met 3-1 gewonnen", "met drie tegen één gewonnen"),
            ("verhouding 16:9", "verhouding zestien op negen"),
            ("om 16:30", "om zestien uur dertig"),
            ("Johannes 3:16", "Johannes drie, zestien"),
        ],
    );
    check(
        "nl",
        &[
            (
                "Ze verloren 2-3 wedstrijden.",
                "Ze verloren twee tot drie wedstrijden.",
            ),
            ("Hij verloor 2-3 kilo.", "Hij verloor twee tot drie kilo."),
            ("Stand 15:30.", "Stand vijftien uur dertig."),
            (
                "Het kost €1,2 mln. per jaar.",
                "Het kost één komma twee miljoen euro per jaar.",
            ),
            ("R$ 5", "R$ vijf"),
            ("€ 5 mln., zei hij", "vijf miljoen euro, zei hij"),
        ],
    );
    unchanged("nl", &["16:9", "3-1", "x86", "x2", "mln"]);
}

#[test]
fn times_with_seconds() {
    check(
        "nl",
        &[
            (
                "om 13:30:45 uur",
                "om dertien uur dertig en vijfenveertig seconden",
            ),
            (
                "Hij liep 2:05:30.",
                "Hij liep twee uur vijf minuten dertig seconden.",
            ),
        ],
    );
    unchanged("nl", &["om 25:00:00", "12:61:00"]);
}

#[test]
fn months_with_years_quarters_and_decades() {
    check("nl", &[("Q5 2024", "Q5 tweeduizend vierentwintig")]);
    check(
        "nl",
        &[
            ("In 12/2024.", "In december tweeduizend vierentwintig."),
            ("Q2 2024", "Tweede kwartaal van tweeduizend vierentwintig"),
            ("K2 2024", "K2 tweeduizend vierentwintig"),
            ("De jaren 60.", "De jaren zestig."),
            ("Van 9-17 uur.", "Van negen tot zeventien uur."),
        ],
    );
    unchanged("nl", &["13/2024"]);
}

#[test]
fn quarters_as_names() {
    check(
        "nl",
        &[
            ("De K3 2024 show.", "De K3 tweeduizend vierentwintig show."),
            ("K3 2024 tour.", "K3 tweeduizend vierentwintig tour."),
        ],
    );
    unchanged("nl", &["kunstmest 10:10:10"]);
}

#[test]
fn clock_times_before_a_preposition() {
    check(
        "nl",
        &[(
            "Om 13:30:45 in Amsterdam.",
            "Om dertien uur dertig en vijfenveertig seconden in Amsterdam.",
        )],
    );
}

#[test]
fn postal_codes_identifiers_codes_and_phones() {
    check(
        "nl",
        &[
            ("1012 AB Amsterdam", "één nul één twee AB Amsterdam"),
            ("1012AB Amsterdam", "één nul één twee AB Amsterdam"),
            ("postcode 1012 AB", "postcode één nul één twee AB"),
            (
                "bestelnummer 12345678",
                "bestelnummer één twee drie vier vijf zes zeven acht",
            ),
            (
                "rekening 12345678",
                "rekening één twee drie vier vijf zes zeven acht",
            ),
            ("vlucht KL 1234", "vlucht KL één twee drie vier"),
            ("spoor 5B", "spoor vijf B"),
            (
                "Tel. 06-12345678",
                "Telefoon nul zes, één twee drie vier vijf zes zeven acht",
            ),
            (
                "020-1234567",
                "nul twee nul, één twee drie vier vijf zes zeven",
            ),
            (
                "06 12345678",
                "nul zes, één twee drie vier vijf zes zeven acht",
            ),
            ("1234 AB", "twaalfvierendertig AB"),
            (
                "Er waren, 12345 Mensen.",
                "Er waren, twaalfduizend driehonderdvijfenveertig Mensen.",
            ),
        ],
    );
    unchanged("nl", &["MP3 en COVID-19", "2010-11"]);
    keeps_sentences("nl", &["Telefoon 06-12345678. Dank je."]);
}

#[test]
fn identifiers_phones_and_postal_codes_next_to_counts() {
    check("nl", &[("1012 AB", "duizend twaalf AB")]);
}

#[test]
fn adressen_links_namen_en_hashtags() {
    check(
        "nl",
        &[
            (
                "Mail naar jan@post.nl.",
                "Mail naar jan apenstaartje post punt nl.",
            ),
            (
                "jan_de-vries@mail.com",
                "jan underscore de streepje vries apenstaartje mail punt com",
            ),
            (
                "www.voorbeeld.nl/contact",
                "w w w punt voorbeeld punt nl schuine streep contact",
            ),
            ("voorbeeld.nl", "voorbeeld punt nl"),
            ("@gebruiker", "apenstaartje gebruiker"),
            ("#Amsterdam", "hashtag Amsterdam"),
        ],
    );
    unchanged("nl", &["C#", "Kerk.de was"]);
}

#[test]
fn versies_bestanden_en_straten() {
    check(
        "nl",
        &[
            ("versie 2.3.1", "versie twee punt drie punt één"),
            ("v1.2.3", "versie één punt twee punt drie"),
            ("het bestand notitie.docx", "het bestand notitie punt DOCX"),
            ("Kerkstr. 12, Amsterdam", "Kerkstraat twaalf, Amsterdam"),
            ("St. Jan", "Sint Jan"),
        ],
    );
    unchanged("nl", &["Kerkstr", "Kerkstr.12"]);
}

#[test]
fn geen_straten_of_domeinen() {
    check(
        "nl",
        &[
            ("Adminstr. 3", "Adminstr. drie"),
            ("Registr. 5", "Registr. vijf"),
        ],
    );
    unchanged("nl", &["Hij was er.net op tijd"]);
}

#[test]
fn abbreviated_books_read_with_their_names() {
    check(
        "nl",
        &[
            ("Za. 10:30", "Za. tien uur dertig"),
            ("Rom. 8:28", "Romeinen acht, achtentwintig"),
            ("Hand 2:38", "Handelingen twee, achtendertig"),
            ("Mk 1:1", "Markus één, één"),
        ],
    );
    unchanged("nl", &["Hand in hand", "Rom."]);
}

#[test]
fn falling_ranges_after_a_book_are_numbers() {
    unchanged("nl", &["Lucas 1,5-2", "Mattheüs 12,50-15"]);
    check(
        "nl",
        &[("Johannes 3,16-18", "Johannes drie, zestien tot achttien")],
    );
}

#[test]
fn references_with_a_space_at_the_separator() {
    check(
        "nl",
        &[
            ("(I Petrus 5: 7)", "(eerste Petrus vijf, zeven)"),
            (
                "(II Kor 5. 18-19)",
                "(tweede Korintiërs vijf, achttien tot negentien)",
            ),
            ("(I Johannes 1 :9)", "(eerste Johannes één, negen)"),
            ("(II Tim. 3)", "(tweede Timoteüs drie)"),
            ("om 6: 10", "om zes: tien"),
            (
                "Hoofdstuk 5. 18 mensen kwamen.",
                "Hoofdstuk vijf. achttien mensen kwamen.",
            ),
            (
                "Lees Johannes 5. 18 mensen kwamen.",
                "Lees Johannes vijf. achttien mensen kwamen.",
            ),
        ],
    );
    keeps_sentences(
        "nl",
        &[
            "Hoofdstuk 5. 18 mensen kwamen.",
            "Lees Johannes 5. 18 mensen kwamen.",
        ],
    );
}

#[test]
fn a_verse_may_start_with_a_zero_after_a_book_name() {
    check("nl", &[("Psalm 119:05", "Psalm honderdnegentien, vijf")]);
}

#[test]
fn numbers_with_a_letter() {
    check(
        "nl",
        &[
            ("nr. 132A", "nummer honderdtweeëndertig A"),
            ("Nr. 12A tot 13B", "nummer twaalf A tot dertien B"),
            ("nr. 12A of 12B", "nummer twaalf A of twaalf B"),
        ],
    );
    unchanged("nl", &["132A", "nr 12A"]);
}
