use super::{check, keeps_sentences, unchanged};

#[test]
fn numbers() {
    check(
        "sw",
        &[
            ("0", "sifuri"),
            ("7", "saba"),
            ("10", "kumi"),
            ("11", "kumi na moja"),
            ("21", "ishirini na moja"),
            ("99", "tisini na tisa"),
            ("100", "mia moja"),
            ("101", "mia moja na moja"),
            ("110", "mia moja kumi"),
            ("126", "mia moja ishirini na sita"),
            ("340", "mia tatu arobaini"),
            ("572", "mia tano sabini na mbili"),
            ("805", "mia nane na tano"),
            ("919", "mia tisa kumi na tisa"),
            ("1000", "elfu moja"),
            ("1005", "elfu moja na tano"),
            ("1050", "elfu moja na hamsini"),
            ("1100", "elfu moja mia moja"),
            ("1,200", "elfu moja mia mbili"),
            ("2024", "elfu mbili na ishirini na nne"),
            ("9362", "elfu tisa mia tatu sitini na mbili"),
            ("25,000", "elfu ishirini na tano"),
            ("100,000", "elfu mia moja"),
            ("100,100", "elfu mia moja mia moja"),
            ("1,000,000", "milioni moja"),
            ("1,000,005", "milioni moja na tano"),
            ("1,000,100", "milioni moja mia moja"),
            ("2,500,000", "milioni mbili elfu mia tano"),
            ("12,000,000", "milioni kumi na mbili"),
            ("100000000", "milioni mia moja"),
            ("1,000,000,000", "bilioni moja"),
            (
                "Watu 1,000 walikuja mwaka 1965",
                "Watu elfu moja walikuja mwaka elfu moja mia tisa sitini na tano",
            ),
            ("2.5", "mbili nukta tano"),
            ("0.75", "sifuri nukta saba tano"),
            ("3.14", "tatu nukta moja nne"),
            ("-5", "hasi tano"),
            ("25%", "asilimia ishirini na tano"),
            ("25 %", "asilimia ishirini na tano"),
            ("2.5%", "asilimia mbili nukta tano"),
            ("asilimia 40", "asilimia arobaini"),
            ("1-20", "moja hadi ishirini"),
            (
                "1965–1970",
                "elfu moja mia tisa sitini na tano hadi elfu moja mia tisa sabini",
            ),
            ("#1", "namba moja"),
            ("Juma & Amina", "Juma na Amina"),
            (
                "0712 345 678",
                "sifuri saba moja mbili, tatu nne tano, sita saba nane",
            ),
            ("Yohana 3:16", "Yohana tatu, kumi na sita"),
        ],
    );
}

#[test]
fn amounts_and_units() {
    check(
        "sw",
        &[
            ("$45.99", "dola arobaini na tano na senti tisini na tisa"),
            ("$1", "dola moja"),
            ("€20", "yuro ishirini"),
            ("£5", "pauni tano"),
            ("5000 FCFA", "faranga CFA elfu tano"),
            ("TSh 5,000", "shilingi elfu tano"),
            ("Tsh 2,000,000", "shilingi milioni mbili"),
            ("KSh 1,500", "shilingi elfu moja mia tano"),
            ("Ksh 250", "shilingi mia mbili hamsini"),
            ("USh 10,000", "shilingi elfu kumi"),
            ("Sh. 200", "shilingi mia mbili"),
            ("Sh 50", "shilingi hamsini"),
            ("TZS 3,000", "shilingi elfu tatu"),
            ("KES 100", "shilingi mia moja"),
            ("UGX 5000", "shilingi elfu tano"),
            ("Bei ni TSh 500.", "Bei ni shilingi mia tano."),
            ("5 km", "kilomita tano"),
            ("1 km", "kilomita moja"),
            ("2.5 kg", "kilogramu mbili nukta tano"),
            ("100 m", "mita mia moja"),
            ("60 km/h", "kilomita kwa saa sitini"),
            ("10 m/s", "mita kwa sekunde kumi"),
            ("1 l", "lita moja"),
            ("500 g", "gramu mia tano"),
            ("5 mg", "miligramu tano"),
            ("250 ml", "mililita mia mbili hamsini"),
            ("30 cm", "sentimita thelathini"),
            ("3 mm", "milimita tatu"),
            ("500 m²", "mita za mraba mia tano"),
            (
                "945,087 km²",
                "kilomita za mraba elfu mia tisa arobaini na tano na themanini na saba",
            ),
            ("1 km²", "kilomita ya mraba moja"),
        ],
    );
    // The shilling symbols are only read before a number; degrees and an amount written with "/="
    // stay as written.
    unchanged(
        "sw",
        &[
            "Ksh100",
            "bei kwa TSh.",
            "KSh",
            "Shamba",
            "Sh",
            "25°C",
            "30°",
            "5,000/=",
        ],
    );
}

#[test]
fn dates() {
    check(
        "sw",
        &[
            (
                "25/07/1965",
                "tarehe ishirini na tano Julai elfu moja mia tisa sitini na tano",
            ),
            (
                "tarehe 25/07/1965",
                "tarehe ishirini na tano Julai elfu moja mia tisa sitini na tano",
            ),
            (
                "Tarehe 01/01/2024",
                "Tarehe moja Januari elfu mbili na ishirini na nne",
            ),
            (
                "Alizaliwa 1965-07-25.",
                "Alizaliwa tarehe ishirini na tano Julai elfu moja mia tisa sitini na tano.",
            ),
            (
                "9.12.1961",
                "tarehe tisa Desemba elfu moja mia tisa sitini na moja",
            ),
            (
                "tarehe 25 Julai 1965",
                "tarehe ishirini na tano Julai elfu moja mia tisa sitini na tano",
            ),
        ],
    );
    unchanged("sw", &["32/13/2024", "25/07/65", "2024-13-01", "15/03"]);
}

#[test]
fn abbreviations() {
    check(
        "sw",
        &[
            ("Bw. Juma, n.k.", "Bwana Juma, na kadhalika."),
            ("Bi. Amina", "Bibi Amina"),
            ("Dkt. Mwakyembe", "Daktari Mwakyembe"),
            ("Prof. Shivji", "Profesa Shivji"),
            ("matunda, k.m. embe", "matunda, kwa mfano embe"),
            ("wanyama k.v. simba", "wanyama kama vile simba"),
            ("mf. hiki", "mfano hiki"),
            (
                "S.L.P. 9121, Dar es Salaam",
                "Sanduku la Posta elfu tisa mia moja ishirini na moja, Dar es Salaam",
            ),
            (
                "Vitabu, kalamu n.k. Kisha tukaondoka.",
                "Vitabu, kalamu na kadhalika. Kisha tukaondoka.",
            ),
            ("embe, ndizi n.k. zote", "embe, ndizi na kadhalika zote"),
        ],
    );
    // A title before a lowercase word or at the end, an initial and words that only start like an
    // abbreviation stay.
    unchanged(
        "sw",
        &[
            "bw. mkubwa",
            "Ni Bi.",
            "J. Bi.",
            "Bwana",
            "Bibi",
            "kmf",
            "n.kadhalika",
        ],
    );
}

#[test]
fn times_stay_as_written() {
    // Swahili counts hours from 6 a.m., and texts write times in either system. A lone hour is a
    // number, read as written.
    check("sw", &[("saa 7 mchana", "saa saba mchana")]);
    unchanged(
        "sw",
        &[
            "saa 12:30",
            "Saa 2:00 asubuhi",
            "Jumatatu 9:00",
            "Kuanzia 8:00 hadi 17:00",
            "14:00",
            "9:00-17:00",
            "12h30",
        ],
    );
}

#[test]
fn false_positives() {
    unchanged(
        "sw",
        &[
            "Version 2.0.1",
            "v1.2",
            "COVID-19",
            "1st",
            "x86_64",
            "http://example.com/2024",
            "Ukurasa wa 12a",
            "1.2.3",
            "MMXXIV",
            "Papa Yohane Paulo II",
            "",
            "Habari za asubuhi?",
        ],
    );
    keeps_sentences(
        "sw",
        &[
            "Watu 25 walikuja. Bei ni $45.99. Asilimia 2.5 tu!",
            "Tarehe 25/07/1965. Saa 12:30.",
            "Vitabu n.k. Kisha.",
        ],
    );
}

#[test]
fn amounts_with_a_scale_and_references() {
    check(
        "sw",
        &[
            ("$1.5 milioni", "dola milioni moja nukta tano"),
            ("$2 bilioni", "dola bilioni mbili"),
            ("€5 elfu", "yuro elfu tano"),
            ("Yohana 3:16", "Yohana tatu, kumi na sita"),
        ],
    );
    unchanged("sw", &["Mkutano 9:00", "Saa 9:00"]);
}

#[test]
fn capitals() {
    check(
        "sw",
        &[
            ("MUNGU NI MWEMA.", "Mungu ni mwema."),
            ("HATARI! USIVUKE BARABARA.", "Hatari! Usivuke barabara."),
            ("NG'OMBE WAMEPOTEA.", "Ng'ombe wamepotea."),
            ("Bwana YESU ni mwema.", "Bwana YESU ni mwema."),
            ("Bwana MUNGU ni mwema.", "Bwana Mungu ni mwema."),
            (
                "SOMA YOHANA 3:16 LEO.",
                "Soma Yohana tatu, kumi na sita leo.",
            ),
        ],
    );
    unchanged("sw", &["Umoja wa UN na AU, EAC na TZS."]);
}

/// Without the words of its grammar, a clause in capitals is read word by word, as before.
#[test]
fn clauses_in_capitals_without_function_words() {
    check(
        "sw",
        &[(
            "Alisema kwamba NDIYO HIVYO KABISA leo.",
            "Alisema kwamba Ndiyo Hivyo Kabisa leo.",
        )],
    );
}

#[test]
fn bible_references() {
    check(
        "sw",
        &[
            (
                "1 Yohana 5:18; 6:10",
                "Yohana wa kwanza tano, kumi na nane; sita, kumi",
            ),
            (
                "I Wakorintho 13:4",
                "Wakorintho wa kwanza kumi na tatu, nne",
            ),
            ("2 Petro 1:20", "Petro wa pili moja, ishirini"),
            (
                "Warumi 8:28, 31, 35",
                "Warumi nane, ishirini na nane, thelathini na moja, thelathini na tano",
            ),
        ],
    );
    unchanged("sw", &["Alifika saa 6:10."]);
}

#[test]
fn one_chapter_books() {
    check("sw", &[("3 Yohana 4", "Yohana wa tatu nne")]);
}

#[test]
fn abbreviated_months_durations_and_units() {
    check(
        "sw",
        &[
            (
                "25 Des. 2024",
                "ishirini na tano Desemba elfu mbili na ishirini na nne",
            ),
            ("45 min", "dakika arobaini na tano"),
            ("1 min 30 s", "dakika moja sekunde thelathini"),
            ("2 l", "lita mbili"),
        ],
    );
    unchanged("sw", &["Des", "Jan"]);
}

#[test]
fn amounts_with_a_scale_symbol_and_mixed_numbers() {
    check(
        "sw",
        &[
            ("$1.2M", "dola milioni moja nukta mbili"),
            ("$2.5k", "dola elfu mbili mia tano"),
            ("$3B", "dola bilioni tatu"),
            ("2 1/2", "mbili na nusu"),
            ("3 1/4", "tatu na robo"),
            ("3 3/4", "tatu na robo tatu"),
            (".5", "nukta tano"),
            ("3 x 5", "tatu x tano"),
            ("Ni $5-10 sasa.", "Ni dola tano hadi kumi sasa."),
            (
                "Ni $1.5-2M sasa.",
                "Ni dola moja nukta tano hadi milioni mbili sasa.",
            ),
            ("Ni $5-10k sasa.", "Ni dola tano hadi elfu kumi sasa."),
            ("5-10", "tano hadi kumi"),
        ],
    );
    unchanged("sw", &["5x", "24/7", "16:9"]);
}

#[test]
fn months_with_years() {
    check("sw", &[("Q3 2024", "Q3 elfu mbili na ishirini na nne")]);
    check(
        "sw",
        &[(
            "Mwezi 12/2024.",
            "Mwezi Desemba elfu mbili na ishirini na nne.",
        )],
    );
    unchanged("sw", &["Saa 1:30:45", "1:30:45", "13/2024"]);
}

#[test]
fn postal_codes_identifiers_codes_and_phones() {
    check(
        "sw",
        &[
            (
                "simu 0712 345 678",
                "simu sifuri saba moja mbili, tatu nne tano, sita saba nane",
            ),
            (
                "Tel. 0712345678",
                "Tel. sifuri saba moja mbili tatu nne tano sita saba nane",
            ),
        ],
    );
    keeps_sentences("sw", &["simu 0712 345 678. Asante."]);
}

#[test]
fn links_stay_as_written() {
    unchanged(
        "sw",
        &[
            "Andika kwa juma@mail.com",
            "www.mfano.co.tz",
            "@juma",
            "#Tanzania",
            "v2.3.1",
        ],
    );
}
