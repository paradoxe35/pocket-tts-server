use super::{check, keeps_sentences, unchanged};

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
                "Costa un euro, quarantacinque euro e cinquanta centesimi.",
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

#[test]
fn cardinals() {
    check(
        "it",
        &[
            ("0", "zero"),
            ("1", "uno"),
            ("21", "ventuno"),
            ("23", "ventitré"),
            ("28", "ventotto"),
            ("31", "trentuno"),
            ("88", "ottantotto"),
            ("100", "cento"),
            ("101", "centouno"),
            ("103", "centotré"),
            ("108", "centotto"),
            ("1001", "milleuno"),
            ("1100", "millecento"),
            ("1200", "milleduecento"),
            ("2000", "duemila"),
            ("2300", "duemilatrecento"),
            ("21.000", "ventunmila"),
            ("31.000", "trentunmila"),
            ("81000", "ottantunmila"),
            ("1.021.000", "un milione e ventunmila"),
            ("1.000.000", "un milione"),
            ("1.500.000", "un milione e cinquecentomila"),
            ("2.000.000", "due milioni"),
            ("-5", "meno cinque"),
        ],
    );
}

#[test]
fn gender_agreement() {
    check(
        "it",
        &[
            ("alle 1:00", "alle una"),
            ("alle 21:00", "alle ventuno"),
            ("1 €", "un euro"),
            ("21 €", "ventuno euro"),
            ("1 £", "una sterlina"),
            ("21 £", "ventuno sterline"),
            ("1 km", "un chilometro"),
            ("1 °C", "un grado Celsius"),
            ("2,1 °C", "due virgola uno gradi Celsius"),
        ],
    );
}

#[test]
fn ordinals() {
    check(
        "it",
        &[
            ("1º", "primo"),
            ("1ª", "prima"),
            ("2ª", "seconda"),
            ("11º", "undicesimo"),
            ("21º", "ventunesimo"),
            ("1° piano", "primo piano"),
        ],
    );
    unchanged("it", &["2°", "21°", "1ºb", "1°x"]);
}

#[test]
fn decimals_percent_and_currency() {
    check(
        "it",
        &[
            ("3,14", "tre virgola quattordici"),
            ("0,5", "zero virgola cinque"),
            (
                "1.234,56",
                "milleduecentotrentaquattro virgola cinquantasei",
            ),
            ("2,5%", "due virgola cinque per cento"),
            ("10 %", "dieci per cento"),
            ("10 €", "dieci euro"),
            ("0,50 €", "cinquanta centesimi"),
            ("0,01 €", "un centesimo"),
            ("1,01 €", "un euro e un centesimo"),
            ("$45", "quarantacinque dollari"),
            ("$1,99", "un dollaro e novantanove centesimi"),
            ("1.000.000 €", "un milione di euro"),
            ("2.000.000 €", "due milioni di euro"),
            ("21.000 €", "ventunmila euro"),
            ("€ 2,5 milioni", "due virgola cinque milioni di euro"),
            ("€ 1 milione", "un milione di euro"),
            ("$3 miliardi. Poi", "tre miliardi di dollari. Poi"),
        ],
    );
}

#[test]
fn times() {
    check(
        "it",
        &[
            ("alle 12:30", "alle dodici e trenta"),
            ("alle 13:05", "alle tredici e cinque"),
            ("alle 13:45", "alle tredici e quarantacinque"),
            ("alle 12:00", "alle dodici"),
            ("alle 9:00-17:00", "alle nove a diciassette"),
        ],
    );
    unchanged("it", &["12:60", "12:3", "12h30"]);
}

#[test]
fn dates_years_and_ranges() {
    check(
        "it",
        &[
            (
                "25 luglio 1965",
                "venticinque luglio millenovecentosessantacinque",
            ),
            ("1 gennaio", "primo gennaio"),
            ("1° gennaio", "primo gennaio"),
            ("1º maggio 2000", "primo maggio duemila"),
            ("8 marzo", "otto marzo"),
            ("11 settembre 2001", "undici settembre duemilauno"),
            ("01/01/2000", "primo gennaio duemila"),
            ("nel 2024", "nel duemilaventiquattro"),
            (
                "dal 1915 al 1918",
                "dal millenovecentoquindici al millenovecentodiciotto",
            ),
            ("1-20", "da uno a venti"),
            ("pagine 10-20", "pagine da dieci a venti"),
            ("dal 10-20", "dal dieci a venti"),
            ("tra 1-20", "tra uno e venti"),
            ("10-20 %", "da dieci a venti per cento"),
            (
                "1965-1970",
                "da millenovecentosessantacinque a millenovecentosettanta",
            ),
        ],
    );
    unchanged("it", &["20-1", "2024-13-45", "COVID-19"]);
}

#[test]
fn references_units_and_symbols() {
    check(
        "it",
        &[
            ("Giovanni 3:16", "Giovanni tre, sedici"),
            ("Genesi 1:1-3", "Genesi uno, uno a tre"),
            ("1 km", "un chilometro"),
            ("3,5 kg", "tre virgola cinque chilogrammi"),
            ("1 m²", "un metro quadrato"),
            ("25 °C", "venticinque gradi Celsius"),
            ("-5 °C", "meno cinque gradi Celsius"),
            ("1/2", "un mezzo"),
            ("3/4", "tre quarti"),
            ("§ 53", "paragrafo cinquantatré"),
            ("§§ 1-3", "paragrafi uno a tre"),
            ("A & B", "A e B"),
            ("lui e/o lei", "lui e o lei"),
            ("2 + 2 = 4", "due più due uguale a quattro"),
            ("#1", "numero uno"),
            ("~50", "circa cinquanta"),
        ],
    );
    unchanged("it", &["A&B", "e/", "km/h", "a/b"]);
}

#[test]
fn roman_numerals() {
    check(
        "it",
        &[
            ("Luigi XIV", "Luigi quattordicesimo"),
            ("Vittorio Emanuele II", "Vittorio Emanuele secondo"),
            ("Elisabetta II", "Elisabetta seconda"),
            ("Giovanni XXIII", "Giovanni ventitreesimo"),
            ("Carlo V", "Carlo quinto"),
            ("Leone X", "Leone decimo"),
            ("XIX secolo", "diciannovesimo secolo"),
            ("il XIX secolo", "il diciannovesimo secolo"),
            ("secolo XIX", "secolo diciannovesimo"),
            ("capitolo III", "capitolo tre"),
            ("Fase I", "Fase uno"),
        ],
    );
    unchanged(
        "it",
        &[
            "I",
            "X",
            "CV",
            "MIX",
            "Generazione X",
            "Malcolm X",
            "Raggi X",
            "la XIV edizione",
            "Luigi XL",
        ],
    );
}

#[test]
fn abbreviations() {
    check(
        "it",
        &[
            ("Sig.ra Bianchi", "signora Bianchi"),
            ("Sig.na Verdi", "signorina Verdi"),
            ("Sig.ri Rossi", "signori Rossi"),
            ("Dott. Neri", "dottor Neri"),
            ("Dott.ssa Gallo", "dottoressa Gallo"),
            ("Prof. Eco", "professor Eco"),
            ("Prof.ssa Levi", "professoressa Levi"),
            ("Ing. Ferrari", "ingegner Ferrari"),
            ("Avv. Conti", "avvocato Conti"),
            ("Arch. Piano", "architetto Piano"),
            ("S. Pietro", "San Pietro"),
            ("n. 5", "numero cinque"),
            ("nr. 5", "numero cinque"),
            ("pag. 5", "pagina cinque"),
            ("pagg. 5-7", "pagine da cinque a sette"),
            ("art. 3", "articolo tre"),
            ("cap. 2", "capitolo due"),
            ("vol. 1", "volume uno"),
            ("p. es. questo", "per esempio questo"),
            ("nel 300 a.C. e", "nel trecento avanti Cristo e"),
            ("nel 79 d.C.", "nel settantanove dopo Cristo."),
            ("nel 300 a. C. e", "nel trecento avanti Cristo e"),
            ("libri, ecc. E poi", "libri, eccetera. E poi"),
        ],
    );
    unchanged(
        "it",
        &["Sig", "il sig. di", "n. cinque", "pag. cinque", "eccetera"],
    );
}

#[test]
fn false_positives() {
    unchanged(
        "it",
        &[
            "x86_64",
            "COVID-19",
            "MP3",
            "3D",
            "1,2,3",
            "f(42)",
            "nessun numero qui.",
        ],
    );
}

#[test]
fn sentence_ends_are_kept() {
    keeps_sentences(
        "it",
        &[
            "Nato nel 1965. Morto nel 2024.",
            "Costa 45,50 €. Poi, niente.",
            "Era il XIX secolo. Fine.",
            "Libri, quaderni, ecc. Poi.",
            "Alle 12:30? Sì!",
        ],
    );
}

#[test]
fn numbers_agree_with_the_noun_after_them() {
    check(
        "it",
        &[
            ("1 casa", "una casa"),
            ("1 persona", "una persona"),
            ("21 persone", "ventuno persone"),
            ("1 anno", "un anno"),
            ("1 libro", "un libro"),
            ("1 milione", "un milione"),
            ("1 e 2", "uno e due"),
        ],
    );
}

#[test]
fn a_capitalized_word_before_a_time() {
    check("it", &[("Riunione 9:00", "Riunione nove")]);
}

#[test]
fn capitals() {
    check(
        "it",
        &[
            (
                "IL FIGLIO DELL'UOMO È VENUTO.",
                "Il figlio dell'uomo è venuto.",
            ),
            ("il figlio DELL'UOMO", "il figlio dell'uomo"),
            ("la gloria DELL'ALTISSIMO", "la gloria dell'Altissimo"),
            (
                "VIETATO L'INGRESSO AI NON ADDETTI.",
                "Vietato l'ingresso ai non addetti.",
            ),
            (
                "IO VI AMO. CI VEDIAMO DOMANI.",
                "Io vi amo. Ci vediamo domani.",
            ),
            ("LI HO VISTI.", "Li ho visti."),
            (
                "IL XIX SECOLO E PAPA PIO XII.",
                "Il diciannovesimo secolo e papa Pio dodicesimo.",
            ),
            ("CAPITOLO VI", "Capitolo sei"),
            ("C'È UN PROBLEMA.", "C'è un problema."),
            ("ALL'INIZIO ERA IL VERBO.", "All'inizio era il verbo."),
            ("la RAI e il SIGNORE", "la RAI e il Signore"),
        ],
    );
    check(
        "it",
        &[
            ("la RAI, la FIAT e l'ONU", "la RAI, la FIAT e l'ONU"),
            ("Pio XII e l'MP3", "Pio dodicesimo e l'MP3"),
        ],
    );
}

#[test]
fn regnal_numerals_in_capitals() {
    check(
        "it",
        &[
            ("IO VI AMO.", "Io vi amo."),
            (
                "VITTORIO EMANUELE III ERA RE.",
                "Vittorio Emanuele terzo era re.",
            ),
            ("NO GRAZIE.", "No grazie."),
        ],
    );
}

#[test]
fn clauses_in_capitals_for_emphasis() {
    check(
        "it",
        &[
            (
                "E Gesù rispose loro: IO SONO LA VIA E LA VERITÀ, nessuno viene.",
                "E Gesù rispose loro: io sono la via e la verità, nessuno viene.",
            ),
            (
                "Dicono che LA NATO INVIA TRUPPE al confine.",
                "Dicono che la nato invia truppe al confine.",
            ),
            (
                "Hanno parlato DELLA UE E DEL FMI per ore.",
                "Hanno parlato della UE e del FMI per ore.",
            ),
            (
                "Ha guardato la torta e ha detto NON FA PER ME, grazie.",
                "Ha guardato la torta e ha detto non fa per me, grazie.",
            ),
            (
                "Dicono che UE E GLI USA SONO d'accordo.",
                "Dicono che UE e gli USA sono d'accordo.",
            ),
            (
                "Premi ESC POI ESCI per chiudere.",
                "Premi ESC poi esci per chiudere.",
            ),
            (
                "Ha detto: ORA BASTA DAVVERO, e se n'è andato.",
                "Ha detto: ora basta davvero, e se n'è andato.",
            ),
        ],
    );
}

#[test]
fn lone_words_and_pairs_in_capitals() {
    check(
        "it",
        &[
            ("Questo NON è vero.", "Questo non è vero."),
            ("C'è un solo DIO.", "C'è un solo Dio."),
            (
                "Il figlio DELL'UOMO è venuto.",
                "Il figlio dell'uomo è venuto.",
            ),
            ("AI MIEI amici.", "Ai miei amici."),
            (
                "Leggete GIOVANNI 3:16 oggi.",
                "Leggete Giovanni tre, sedici oggi.",
            ),
            ("Arrivò il 5 MAGGIO.", "Arrivò il cinque maggio."),
            ("Ha corso 10 KM ieri.", "Ha corso dieci KM ieri."),
            (
                "Nel CAPITOLO IV, LUIGI XIV lesse.",
                "Nel capitolo quattro, Luigi quattordicesimo lesse.",
            ),
            ("C'È UN SOLO DIO.", "C'è un solo dio."),
            ("IO VI AMO.", "Io vi amo."),
            ("IO SONO la via.", "Io sono la via."),
            ("Non è PIÙ qui.", "Non è più qui."),
        ],
    );
    unchanged(
        "it",
        &[
            "La AI cambia tutto.",
            "Gli USA, la UE, la ONU e la NATO.",
            "Non CI credo.",
        ],
    );
}

#[test]
fn phrases_of_common_and_long_words_in_capitals() {
    check(
        "it",
        &[("Questo fa UN UNICO Dio.", "Questo fa un unico Dio.")],
    );
}

#[test]
fn acronyms_and_contractions_in_capitals() {
    check(
        "it",
        &[
            ("C'È UN Dio.", "C'è un Dio."),
            ("Non C'È niente.", "Non c'è niente."),
            ("Non C’È niente.", "Non c’è niente."),
            ("DOV'È il libro?", "Dov'è il libro?"),
        ],
    );
    unchanged("it", &["Il prodotto ha la marcatura CE."]);
}

#[test]
fn abbreviated_books_before_a_reference_in_capitals() {
    check(
        "it",
        &[
            (
                "come è dichiarato in MAL. 4:6, ricondurrà i cuori.",
                "come è dichiarato in Malachia quattro, sei, ricondurrà i cuori.",
            ),
            ("Leggete ROM. 8:3 oggi.", "Leggete Romani otto, tre oggi."),
            (
                "Arriva ALLE 10:30 domani.",
                "Arriva alle dieci e trenta domani.",
            ),
            (
                "Leggete APOC. 22:18 oggi.",
                "Leggete Apocalisse ventidue, diciotto oggi.",
            ),
            (
                "Il PSG 2:1 contro la Roma.",
                "Il PSG due, uno contro la Roma.",
            ),
        ],
    );
}

#[test]
fn bible_references() {
    check(
        "it",
        &[
            (
                "1 Giovanni 5:18; 6:10",
                "prima Giovanni cinque, diciotto; sei, dieci",
            ),
            ("I Corinzi 13:4", "prima Corinzi tredici, quattro"),
            ("2 Re 2:11", "secondo Re due, undici"),
            ("1 Sam 3:4", "primo Samuele tre, quattro"),
            ("Gv 3,16", "Giovanni tre, sedici"),
            (
                "Rm 8:28, 31, 35",
                "Romani otto, ventotto, trentuno, trentacinque",
            ),
            ("Arrivò alle 6:10.", "Arrivò alle sei e dieci."),
            ("Costa 3,16 euro.", "Costa tre virgola sedici euro."),
        ],
    );
}

#[test]
fn numbers_by_a_book_name() {
    check("it", &[("Marco 3,5", "Marco tre virgola cinque")]);
}

#[test]
fn first_names_by_a_number() {
    check(
        "it",
        &[
            ("Sal 3,5", "Sal tre virgola cinque"),
            ("3 Giovanni 4", "terza Giovanni quattro"),
        ],
    );
    unchanged("it", &["Sal 23,1-6"]);
}

#[test]
fn first_name_books_before_a_time_marker() {
    check(
        "it",
        &[
            ("Sal 22:18", "Sal ventidue, diciotto"),
            ("Sal 6:30 ore", "Sal sei e trenta ore"),
        ],
    );
}

#[test]
fn abbreviated_months_and_weekdays() {
    check(
        "it",
        &[
            ("25 dic. 2024", "venticinque dicembre duemilaventiquattro"),
            ("lun. 6 gen.", "lunedì sei gennaio."),
            ("1 mag. 2024", "primo maggio duemilaventiquattro"),
            (
                "sab. 14 set. 2024",
                "sabato quattordici settembre duemilaventiquattro",
            ),
        ],
    );
    unchanged("it", &["Mar Mediterraneo.", "Set di carte."]);
}

#[test]
fn durations_and_more_units() {
    check(
        "it",
        &[
            ("2 h", "due ore"),
            ("2 h 30 min", "due ore e trenta minuti"),
            ("90 min", "novanta minuti"),
            ("1 min", "un minuto"),
            ("1,5 s", "uno virgola cinque secondi"),
            ("30 sec", "trenta secondi"),
            ("1,5 h", "uno virgola cinque ore"),
            ("16 GB", "sedici gigabyte"),
            ("3,2 GHz", "tre virgola due gigahertz"),
            ("33 cl", "trentatré centilitri"),
            ("1,80 m", "uno virgola ottanta metri"),
            ("1,5 milioni", "uno virgola cinque milioni"),
        ],
    );
    unchanged("it", &["12h30"]);
}

#[test]
fn a_sentence_after_a_month_and_set_as_a_word() {
    check(
        "it",
        &[
            (
                "Andammo al mar. 3 bambini si persero.",
                "Andammo al mar. tre bambini si persero.",
            ),
            ("Ha perso 2 set.", "Ha perso due set."),
            (
                "Hanno giocato 5 set, poi basta.",
                "Hanno giocato cinque set, poi basta.",
            ),
            ("Il 2 set", "Il due set"),
            ("Ha vinto 6-4 al 3 set", "Ha vinto 6-4 al tre set"),
            ("mar. 5 nov.", "martedì cinque novembre."),
            ("il 2 set. 2024", "il due settembre duemilaventiquattro"),
        ],
    );
    keeps_sentences("it", &["Andammo al mar. 3 bambini si persero."]);
}

#[test]
fn a_sentence_after_a_day_and_month_or_a_unit() {
    check(
        "it",
        &[
            (
                "È arrivato il 5 dic. 3 persone aspettavano.",
                "È arrivato il cinque dic. tre persone aspettavano.",
            ),
            (
                "Ha corso 5 km. poi si è fermato.",
                "Ha corso cinque chilometri. poi si è fermato.",
            ),
        ],
    );
}

#[test]
fn amounts_mixed_numbers_signs_scores_and_ratios() {
    check(
        "it",
        &[
            ("1,2 mln €", "uno virgola due milioni di euro"),
            ("1 mln €", "un milione di euro"),
            ("3 mld €", "tre miliardi di euro"),
            ("1,2 M€", "uno virgola due milioni di euro"),
            ("2,5 k€", "duemilacinquecento euro"),
            ("2 1/2", "due e mezzo"),
            ("3 1/4", "tre e un quarto"),
            ("3 × 5", "tre per cinque"),
            ("10 - 3 = 7", "dieci meno tre uguale a sette"),
            ("3 < 4", "tre minore di quattro"),
            ("±5", "più o meno cinque"),
            ("5x", "cinque volte"),
            ("1x", "una volta"),
            ("×2", "per due"),
            ("24/7", "ventiquattro su sette"),
            ("50/50", "cinquanta e cinquanta"),
            ("ha vinto 3-1", "ha vinto tre a uno"),
            ("formato 16:9", "formato sedici a nove"),
            ("alle 16:30", "alle sedici e trenta"),
            ("Giovanni 3:16", "Giovanni tre, sedici"),
        ],
    );
    check(
        "it",
        &[
            (
                "Hanno perso 2-3 partite.",
                "Hanno perso da due a tre partite.",
            ),
            ("Ha perso 2-3 chili.", "Ha perso da due a tre chili."),
            ("€ 5 mln., disse", "cinque milioni di euro, disse"),
            (
                "ha vinto 10:30 di mattina",
                "ha vinto dieci e trenta di mattina",
            ),
        ],
    );
    unchanged("it", &["16:9", "3-1", "x86", "x2", "mln", "R$ 5x"]);
}

#[test]
fn times_with_seconds() {
    check(
        "it",
        &[
            (
                "Alle 13:30:45.",
                "Alle tredici, trenta minuti e quarantacinque secondi.",
            ),
            (
                "Ha corso in 2:05:30.",
                "Ha corso in due ore, cinque minuti e trenta secondi.",
            ),
        ],
    );
    unchanged("it", &["alle 25:00:00", "12:61:00"]);
}

#[test]
fn months_with_years_quarters_and_decades() {
    check("it", &[("T5 2024", "T5 duemilaventiquattro")]);
    check(
        "it",
        &[
            ("Nel 12/2024.", "Nel dicembre duemilaventiquattro."),
            ("Q1 2024", "Primo trimestre duemilaventiquattro"),
            ("T2 2024", "Secondo trimestre duemilaventiquattro"),
            ("Gli anni 60.", "Gli anni sessanta."),
            ("Aperto 9:00-17:00.", "Aperto nove a diciassette."),
        ],
    );
    unchanged("it", &["13/2024", "2010-11"]);
}

#[test]
fn ratios_of_three_numbers() {
    unchanged("it", &["concime 10:10:10"]);
    check("it", &[("un T3 2024", "un T3 duemilaventiquattro")]);
}

#[test]
fn clock_times_before_a_preposition() {
    check(
        "it",
        &[(
            "Alle 13:30:45 in Roma.",
            "Alle tredici, trenta minuti e quarantacinque secondi in Roma.",
        )],
    );
}

#[test]
fn postal_codes_identifiers_codes_and_phones() {
    check(
        "it",
        &[
            ("00184 Roma", "zero zero uno otto quattro Roma"),
            ("20121 Milano", "due zero uno due uno Milano"),
            ("CAP 20121", "CAP due zero uno due uno"),
            (
                "ordine n. 12345",
                "ordine numero uno due tre quattro cinque",
            ),
            (
                "Conto 12345678",
                "Conto uno due tre quattro cinque sei sette otto",
            ),
            ("volo AZ 610", "volo AZ sei uno zero"),
            ("binario 9B", "binario nove B"),
            (
                "Tel. 333 123 4567",
                "Telefono tre tre tre, uno due tre, quattro cinque sei sette",
            ),
            (
                "06 1234 5678",
                "zero sei, uno due tre quattro, cinque sei sette otto",
            ),
        ],
    );
    unchanged("it", &["MP3 e COVID-19", "2010-11"]);
    keeps_sentences("it", &["Telefono 333 123 4567. Grazie."]);
}

#[test]
fn identifiers_phones_and_postal_codes_next_to_counts() {
    check(
        "it",
        &[
            (
                "conto n. 12345678",
                "conto numero uno due tre quattro cinque sei sette otto",
            ),
            (
                "Il negozio conto 12345 pezzi.",
                "Il negozio conto dodicimilatrecentoquarantacinque pezzi.",
            ),
        ],
    );
}

#[test]
fn indirizzi_link_utenti_e_hashtag() {
    check(
        "it",
        &[
            (
                "Scrivi a mario@posta.it.",
                "Scrivi a mario chiocciola posta punto it.",
            ),
            (
                "mario.rossi@mail.com",
                "mario punto rossi chiocciola mail punto com",
            ),
            (
                "https://esempio.it/1965",
                "esempio punto it barra millenovecentosessantacinque",
            ),
            (
                "www.esempio.it/a_b",
                "w w w punto esempio punto it barra a trattino basso b",
            ),
            ("@utente", "chiocciola utente"),
            ("#Roma", "hashtag Roma"),
        ],
    );
    unchanged("it", &["C#", "esempio.it", "io.io"]);
}

#[test]
fn versioni_e_file() {
    check(
        "it",
        &[
            ("versione 2.3", "versione due punto tre"),
            ("v1.2.3", "versione uno punto due punto tre"),
            ("il file nota.txt", "il file nota punto TXT"),
        ],
    );
}

#[test]
fn indirizzi_stradali() {
    check(
        "it",
        &[
            ("V.le Europa 5", "viale Europa cinque"),
            ("P.zza della Repubblica", "piazza della Repubblica"),
            ("P.za Garibaldi", "piazza Garibaldi"),
            ("P.le Roma", "piazzale Roma"),
            ("C.so Vittorio Emanuele", "corso Vittorio Emanuele"),
            ("S. Pietro", "San Pietro"),
        ],
    );
    unchanged(
        "it",
        &["V.le", "P.zza e", "C.so alto", "P.za", "p.za", "S.ch"],
    );
}

#[test]
fn abbreviated_books_read_with_their_names() {
    check(
        "it",
        &[
            ("Mar. 10:30", "Mar. dieci e trenta"),
            ("Gv 3:16", "Giovanni tre, sedici"),
            ("Rm 8,28", "Romani otto, ventotto"),
            ("1 Cor 13,4", "prima Corinzi tredici, quattro"),
        ],
    );
    unchanged("it", &["Gv.", "Ne ho"]);
}

#[test]
fn falling_ranges_after_a_book_are_numbers() {
    unchanged("it", &["Luca 1,5-2", "Matteo 12,50-15"]);
    check(
        "it",
        &[
            ("Giovanni 3,16-18", "Giovanni tre, sedici a diciotto"),
            ("Il 2 Mar. 10:30", "Il due Mar. dieci e trenta"),
        ],
    );
}

#[test]
fn references_with_a_space_at_the_separator() {
    check(
        "it",
        &[
            ("(I Pietro 5: 7)", "(prima Pietro cinque, sette)"),
            (
                "(II Cor 5. 18-19)",
                "(seconda Corinzi cinque, diciotto a diciannove)",
            ),
            ("(I Giovanni 1 :9)", "(prima Giovanni uno, nove)"),
            ("(II Tim. 3)", "(seconda Timoteo tre)"),
            ("alle 6: 10", "alle sei: dieci"),
            (
                "Capitolo 5. 18 persone vennero.",
                "Capitolo cinque. diciotto persone vennero.",
            ),
            (
                "Legge Giovanni 5. 18 uomini vennero.",
                "Legge Giovanni cinque. diciotto uomini vennero.",
            ),
        ],
    );
    keeps_sentences(
        "it",
        &[
            "Capitolo 5. 18 persone vennero.",
            "Legge Giovanni 5. 18 uomini vennero.",
        ],
    );
}

#[test]
fn references_glued_or_after_a_first_name_with_a_period() {
    check("it", &[("Sal 23.1", "Sal ventitré, uno")]);
}

#[test]
fn numbers_with_a_letter() {
    check(
        "it",
        &[
            ("n. 132A", "numero centotrentadue A"),
            ("n. 12A o 12B", "numero dodici A o dodici B"),
        ],
    );
    unchanged("it", &["132A", "n 12A"]);
}
