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
            ("2,5", "mbili nukta tano"),
            ("1.000", "elfu moja"),
            ("2.500", "elfu mbili mia tano"),
            ("1.000.000", "milioni moja"),
            ("1.250.000", "milioni moja elfu mia mbili hamsini"),
            ("25.000", "elfu ishirini na tano"),
            ("1.000,5", "elfu moja nukta tano"),
            ("10.250,5", "elfu kumi mia mbili hamsini nukta tano"),
            ("3.141", "tatu nukta moja nne moja"),
            ("2.375%", "asilimia mbili nukta tatu saba tano"),
            (
                "42.195 km",
                "kilomita arobaini na mbili nukta moja tisa tano",
            ),
            ("1.250 kg", "kilogramu moja nukta mbili tano sifuri"),
            ("$1.999", "dola moja nukta tisa tisa tisa"),
            ("1,250", "elfu moja mia mbili hamsini"),
            ("Asilimia 25% ya watu", "Asilimia ishirini na tano ya watu"),
            ("Tarehe 1/2.", "Tarehe moja Februari."),
            ("1,000.5", "elfu moja nukta tano"),
            ("0.125", "sifuri nukta moja mbili tano"),
            ("1/2", "nusu"),
            ("1/3", "theluthi"),
            ("2/3", "theluthi mbili"),
            ("1/4", "robo"),
            ("3/4", "robo tatu"),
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
            ("TSh 5,000", "shilingi za Tanzania elfu tano"),
            ("Tsh 2,000,000", "shilingi za Tanzania milioni mbili"),
            ("KSh 1,500", "shilingi za Kenya elfu moja mia tano"),
            ("Ksh 250", "shilingi za Kenya mia mbili hamsini"),
            ("USh 10,000", "shilingi za Uganda elfu kumi"),
            ("Sh. 200", "shilingi mia mbili"),
            ("Sh 50", "shilingi hamsini"),
            ("TZS 3,000", "shilingi za Tanzania elfu tatu"),
            ("KES 100", "shilingi za Kenya mia moja"),
            ("UGX 5000", "shilingi za Uganda elfu tano"),
            ("Bei ni TSh 500.", "Bei ni shilingi za Tanzania mia tano."),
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
            ("5000 FC", "faranga za Kongo elfu tano"),
            ("5.000 FC", "faranga za Kongo elfu tano"),
            ("FC 2.500", "faranga za Kongo elfu mbili mia tano"),
            ("1 FC", "faranga ya Kongo moja"),
            ("CDF 10,000", "faranga za Kongo elfu kumi"),
            (
                "Bei ni 1.500 FC.",
                "Bei ni faranga za Kongo elfu moja mia tano.",
            ),
            ("2,5 kg", "kilogramu mbili nukta tano"),
            ("5,50 €", "yuro tano na senti hamsini"),
            ("$5,50", "dola tano na senti hamsini"),
            ("KSh. 500", "shilingi za Kenya mia tano"),
            ("TSh. 1,000", "shilingi za Tanzania elfu moja"),
            ("TSh 2,000/=", "shilingi za Tanzania elfu mbili"),
            ("Bei ni KSh 500/=.", "Bei ni shilingi za Kenya mia tano."),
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
            "FCFA",
            "FC Barcelona",
            "2,000/=",
            "5000FCB",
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
            ("Dr. Mwakyembe", "Daktari Mwakyembe"),
            ("Mch. Mtikila", "Mchungaji Mtikila"),
            ("Mhe. Spika", "Mheshimiwa Spika"),
            ("Mwl. Nyerere", "Mwalimu Nyerere"),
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
            "mch. mkubwa",
            "Ni Dr.",
        ],
    );
}

#[test]
fn clock_times() {
    // The 24-hour clock is read the Swahili way, whose hours count from 6 o'clock, with the part
    // of the day where the clock is sure: a leading zero, 0 or 13 to 24, "am" or "pm".
    check(
        "sw",
        &[
            ("07:00", "saa moja asubuhi"),
            ("09:30", "saa tatu na nusu asubuhi"),
            ("12:00 pm", "saa sita mchana"),
            ("13:00", "saa saba mchana"),
            ("15:59", "saa kumi kasoro dakika moja mchana"),
            ("16:10", "saa kumi na dakika kumi jioni"),
            ("18:00", "saa kumi na mbili jioni"),
            ("19:30", "saa moja na nusu usiku"),
            ("00:00", "saa sita usiku"),
            ("24:00", "saa sita usiku"),
            ("03:20", "saa tisa na dakika ishirini usiku"),
            ("04:15", "saa kumi na robo alfajiri"),
            ("06:00", "saa kumi na mbili alfajiri"),
            ("08:45", "saa tatu kasorobo asubuhi"),
            ("08:55", "saa tatu kasoro dakika tano asubuhi"),
            ("17:45", "saa kumi na mbili kasorobo jioni"),
            ("14h", "saa nane mchana"),
            ("14h30", "saa nane na nusu mchana"),
            ("10:30 am", "saa nne na nusu asubuhi"),
            ("10:30 pm", "saa nne na nusu usiku"),
            ("10:30pm", "saa nne na nusu usiku"),
            ("12:00 am", "saa sita usiku"),
            ("12:15 PM", "saa sita na robo mchana"),
            ("saa 14:00", "saa nane mchana"),
            ("saa 14h", "saa nane mchana"),
            ("saa 10:30 pm", "saa nne na nusu usiku"),
            // An hour of 1 to 12 without a leading zero: the hour converted, no part of the day.
            ("10:30", "saa nne na nusu"),
            ("Kikao ni 1:00.", "Kikao ni saa saba."),
            ("12:00", "saa sita"),
            ("8:45", "saa tatu kasorobo"),
            ("8:55", "saa tatu kasoro dakika tano"),
            ("11:45", "saa sita kasorobo"),
            ("9:05", "saa tatu na dakika tano"),
            ("12h30", "saa sita na nusu"),
            ("Jumatatu 9:00", "Jumatatu saa tatu"),
            ("Mkutano 9:00", "Mkutano saa tatu"),
            ("Ibada ni 10:00.", "Ibada ni saa nne."),
            // The period of "a.m." stays only where it may end a sentence.
            ("10:30 p.m.", "saa nne na nusu usiku."),
            (
                "Tutaanza 10:30 a.m. kisha tutakula.",
                "Tutaanza saa nne na nusu asubuhi kisha tutakula.",
            ),
            (
                "Tutaanza 10:30 a.m. Kisha tutakula.",
                "Tutaanza saa nne na nusu asubuhi. Kisha tutakula.",
            ),
            ("(10:30 p.m.)", "(saa nne na nusu usiku)"),
            // A range or a list is read on one clock: the 24-hour one when one of its times is
            // sure, else each time alone, after the "saa" of the first.
            (
                "Ofisi saa 9:00-17:00.",
                "Ofisi saa tatu asubuhi hadi saa kumi na moja jioni.",
            ),
            (
                "Ofisi saa 8:00-12:00.",
                "Ofisi saa nane hadi saa kumi na mbili.",
            ),
            ("Saa 1:30-2:00.", "Saa moja na nusu hadi saa mbili."),
            (
                "Saa 2:30 na 3:30.",
                "Saa mbili na nusu na saa tatu na nusu.",
            ),
            ("1:30-2:00", "saa saba na nusu hadi saa nane"),
            (
                "Jumatatu 9:00 na 14:00",
                "Jumatatu saa tatu asubuhi na saa nane mchana",
            ),
            ("Saa 3:00 usiku hadi 5:00.", "Saa tatu usiku hadi saa tano."),
            (
                "Yohana 3:16 na 10:00",
                "Yohana tatu, kumi na sita na saa nne",
            ),
            (
                "Saa 8:00, 10:00 na 14:00.",
                "Saa mbili asubuhi, saa nne asubuhi na saa nane mchana.",
            ),
            (
                "Kuanzia 8:00 hadi 17:00",
                "Kuanzia saa mbili asubuhi hadi saa kumi na moja jioni",
            ),
            ("9:00-17:00", "saa tatu asubuhi hadi saa kumi na moja jioni"),
            ("9:00 - 11:00", "saa tatu - saa tano"),
            // "saa" before an hour of 1 to 12: Swahili time already, read as written.
            ("Saa 9:00", "Saa tisa"),
            ("saa 12:30", "saa kumi na mbili na nusu"),
            ("saa 6:10", "saa sita na dakika kumi"),
            // A part of the day after the time: read as written when it fits the Swahili hour,
            // converted when it fits the 24-hour one.
            ("saa 2:00 asubuhi", "saa mbili asubuhi"),
            ("Saa 2:30 usiku", "Saa mbili na nusu usiku"),
            ("2:00 asubuhi", "saa mbili asubuhi"),
            ("saa 4:45 asubuhi", "saa tano kasorobo asubuhi"),
            ("saa 1:00 magharibi", "saa moja magharibi"),
            ("7:00 adhuhuri", "saa saba adhuhuri"),
            ("11:00 alfajiri", "saa kumi na moja alfajiri"),
            ("saa 2:00-4:00 asubuhi", "saa mbili hadi saa nne asubuhi"),
            (
                "Tuliamka 5:00 alfajiri.",
                "Tuliamka saa kumi na moja alfajiri.",
            ),
            ("saa 12:00 mchana", "saa sita mchana"),
            ("14:00 mchana", "saa nane mchana"),
            ("6:00 asubuhi", "saa kumi na mbili asubuhi"),
            // On the 12-hour clock with the writer's part of the day.
            ("12:00 usiku", "saa sita usiku"),
            ("10:30 usiku", "saa nne na nusu usiku"),
            ("05:00 asubuhi", "saa kumi na moja asubuhi"),
            ("3:00 mchana", "saa tisa mchana"),
            // A lone hour is a number, and a duration stays one.
            ("saa 7 mchana", "saa saba mchana"),
            ("saa 2", "saa mbili"),
            ("dakika 45", "dakika arobaini na tano"),
        ],
    );
    unchanged(
        "sw",
        &[
            "14:00 asubuhi",
            "11:00 mchana",
            "8:00 jioni",
            "Ndege 8:00 hadi 10:00 jioni.",
            "Video ina 3:45 dakika.",
            "3:45 sekunde",
            "Matokeo 2:10",
            "mabao 3:00",
            "saa 3:00 jioni",
            "25:00",
            "12:60",
            "9:5",
            "14:00 am",
            "Saa 1:30:45",
            "16:9",
            "10:30am2",
        ],
    );
    keeps_sentences(
        "sw",
        &[
            "Tulifika 10:30 p.m. Kisha tukalala.",
            "Tulifika 10:30 p.m.",
            "Ni 14h. Twende.",
            "Tuliamka 5:00 alfajiri. Kisha.",
        ],
    );
}

#[test]
fn ordinals_and_roman_numerals() {
    check(
        "sw",
        &[
            ("7e", "wa saba"),
            ("7th", "wa saba"),
            ("1er", "wa kwanza"),
            ("1st", "wa kwanza"),
            ("2nd", "wa pili"),
            ("3rd", "wa tatu"),
            ("11th", "wa kumi na moja"),
            ("21st", "wa ishirini na moja"),
            ("mkutano wa 7e", "mkutano wa saba"),
            ("karne ya 19th", "karne ya kumi na tisa"),
            ("Louis XIV", "Louis wa kumi na nne"),
            ("Papa Yohane Paulo II", "Papa Yohane Paulo wa pili"),
            ("Malkia Elizabeth II", "Malkia Elizabeth wa pili"),
            ("sura III", "sura tatu"),
            ("Kidato IV", "Kidato cha nne"),
            ("kidato cha IV", "kidato cha nne"),
            ("Darasa la 7th", "Darasa la saba"),
            ("Darasa VII", "Darasa la saba"),
            ("Toleo II", "Toleo la pili"),
            ("Hatua 3rd", "Hatua ya tatu"),
            ("Awamu I", "Awamu ya kwanza"),
            ("Kitabu II", "Kitabu cha pili"),
            ("Mkutano 2nd", "Mkutano wa pili"),
            ("Mfalme Henry VIII", "Mfalme Henry wa nane"),
        ],
    );
    unchanged(
        "sw",
        &[
            "1th",
            "2st",
            "11st",
            "0e",
            "1e",
            "XIV",
            "I",
            "Vita vya Pili",
            "Vita vya Dunia II",
            "Dunia II",
            "Juma I",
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
            "x86_64",
            "http://example.com/2024",
            "Ukurasa wa 12a",
            "1.2.3",
            "MMXXIV",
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
    // After a book or the start of its name, "3,16" is no decimal; "ukurasa 1/2" is a page.
    unchanged(
        "sw",
        &[
            "1,2,3",
            "Yohana 3,16 inasema.",
            "Yoh 3,16.",
            "Mwanzo 1,1 inasema.",
            "Mat 5,3",
            "ukurasa 1/2",
            "kurasa 3/4",
        ],
    );
    check("sw", &[("Luka 2.5 km", "Luka kilomita mbili nukta tano")]);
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
    check(
        "sw",
        &[
            ("Yohana 3.16", "Yohana tatu, kumi na sita"),
            ("Alifika saa 6:10.", "Alifika saa sita na dakika kumi."),
            (
                "Soma Yohana 3:16 na 4:12.",
                "Soma Yohana tatu, kumi na sita na nne, kumi na mbili.",
            ),
            (
                "Yohana 3:16; 4:12 na 5:10.",
                "Yohana tatu, kumi na sita; nne, kumi na mbili na tano, kumi.",
            ),
            ("Petro 1.000.", "Petro elfu moja."),
            ("Marko 2.000 shilingi.", "Marko elfu mbili shilingi."),
            ("Ayubu 7.000 kondoo.", "Ayubu elfu saba kondoo."),
            ("Yohana 2.500 watu.", "Yohana elfu mbili mia tano watu."),
        ],
    );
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

#[test]
fn thousands_apart_by_a_space_and_abbreviated_books() {
    check(
        "sw",
        &[
            ("2 500 shilingi", "elfu mbili mia tano shilingi"),
            ("[2 500 shilingi]", "[elfu mbili mia tano shilingi]"),
            ("watu 10 000", "watu elfu kumi"),
            ("Yoh 3:16", "Yohana tatu, kumi na sita"),
            ("Rum. 8:28", "Warumi nane, ishirini na nane"),
            ("Mt 5:3", "Mathayo tano, tatu"),
            ("Mdo 2:38", "Matendo mbili, thelathini na nane"),
            ("1 Kor 13:4", "Wakorintho wa kwanza kumi na tatu, nne"),
            ("Ufu. 3:20", "Ufunuo tatu, ishirini"),
            ("Yoh 3,16; 4,1", "Yohana tatu, kumi na sita; nne, moja"),
            ("Yoh 10:00", "Yoh saa nne"),
            ("Yoh 10:30 asubuhi", "Yoh saa nne na nusu asubuhi"),
            ("Mch. 10:30", "Mch. saa nne na nusu"),
        ],
    );
    check("sw", &[("Mch. Yohana", "Mchungaji Yohana")]);
    unchanged("sw", &["Yoh 3,16", "Yoh."]);
}

#[test]
fn names_before_times_and_phones_after_a_country_code() {
    check(
        "sw",
        &[
            (
                "Zamu: Isa 10:30, Tim 9:15, Sam 8:45",
                "Zamu: Isa saa nne na nusu, Tim saa tatu na robo, Sam saa tatu kasorobo",
            ),
            ("Dan 10:30", "Dan saa nne na nusu"),
            ("Mal 3:10", "Malaki tatu, kumi"),
            ("Mat 6:33", "Mathayo sita, thelathini na tatu"),
            ("Yuda 1:24", "Yuda moja, ishirini na nne"),
            ("Isa 40:31", "Isa arobaini, thelathini na moja"),
            ("Isa. 40:31", "Isaya arobaini, thelathini na moja"),
            ("1 Sam 3:4", "Samweli wa kwanza tatu, nne"),
            ("Yuda 1:3", "Yuda moja, tatu"),
            ("Yoh 3:16", "Yohana tatu, kumi na sita"),
            ("Rum 8:28", "Warumi nane, ishirini na nane"),
            ("Mwa 1:1", "Mwanzo moja, moja"),
            ("Zab 23:1", "Zaburi ishirini na tatu, moja"),
            ("Mt 5:3", "Mathayo tano, tatu"),
            (
                "simu +255 712 345 678",
                "simu + mbili tano tano, saba moja mbili, tatu nne tano, sita saba nane",
            ),
        ],
    );
}

#[test]
fn references_with_a_space_at_the_separator() {
    check(
        "sw",
        &[
            ("(I Petro 5: 7)", "(Petro wa kwanza tano, saba)"),
            (
                "(II Kor 5. 18-19)",
                "(Wakorintho wa pili tano, kumi na nane hadi kumi na tisa)",
            ),
            ("(I Yohana 1 :9)", "(Yohana wa kwanza moja, tisa)"),
            ("(II Tim. 3)", "(Timotheo wa pili tatu)"),
            ("saa 6: 10", "saa sita: kumi"),
            (
                "Sura 5. 18 watu walikuja.",
                "Sura tano. kumi na nane watu walikuja.",
            ),
            (
                "Soma Yohana 5. 18 watu walikuja.",
                "Soma Yohana tano. kumi na nane watu walikuja.",
            ),
        ],
    );
    keeps_sentences(
        "sw",
        &[
            "Sura 5. 18 watu walikuja.",
            "Soma Yohana 5. 18 watu walikuja.",
        ],
    );
}

#[test]
fn a_verse_may_start_with_a_zero_after_a_book_name() {
    check(
        "sw",
        &[("Zaburi 119:05", "Zaburi mia moja kumi na tisa, tano")],
    );
}

#[test]
fn numbers_with_a_letter() {
    check(
        "sw",
        &[
            ("sura 3A", "sura tatu A"),
            ("Sh 12A", "shilingi 12A"),
            ("TSh 12A", "shilingi za Tanzania 12A"),
            ("TSh 2,000/=", "shilingi za Tanzania elfu mbili"),
        ],
    );
}
