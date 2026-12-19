use super::{check, keeps_sentences, unchanged};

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
                "Cuesta veintiún euros, un euro, cuarenta y cinco euros con cincuenta céntimos.",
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

#[test]
fn cardinals() {
    check(
        "es",
        &[
            ("0", "cero"),
            ("1", "uno"),
            ("15", "quince"),
            ("16", "dieciséis"),
            ("21", "veintiuno"),
            ("22", "veintidós"),
            ("31", "treinta y uno"),
            ("99", "noventa y nueve"),
            ("100", "cien"),
            ("101", "ciento uno"),
            ("115", "ciento quince"),
            ("200", "doscientos"),
            ("500", "quinientos"),
            ("700", "setecientos"),
            ("900", "novecientos"),
            ("1001", "mil uno"),
            ("1200", "mil doscientos"),
            ("2000", "dos mil"),
            ("21.000", "veintiún mil"),
            ("101.000", "ciento un mil"),
            ("1.000.000", "un millón"),
            ("2.000.000", "dos millones"),
            ("1.500.000", "un millón quinientos mil"),
            ("21 000", "veintiún mil"),
            ("-5", "menos cinco"),
            ("007", "cero cero siete"),
        ],
    );
}

#[test]
fn gender_agreement() {
    check(
        "es",
        &[
            ("a la 1:00", "a la una"),
            ("a las 21:00", "a las veintiuna"),
            ("a las 21:15", "a las veintiuna y quince"),
            ("1 €", "un euro"),
            ("21 €", "veintiún euros"),
            ("31 $", "treinta y un dólares"),
            ("1 £", "una libra"),
            ("21 £", "veintiuna libras"),
            ("200 £", "doscientas libras"),
            ("1 km", "un kilómetro"),
            ("31 kg", "treinta y un kilogramos"),
            ("1 °C", "un grado Celsius"),
            ("21 °C", "veintiún grados Celsius"),
            ("2,1 °C", "dos coma uno grados Celsius"),
            ("-1 °C", "menos un grado Celsius"),
        ],
    );
}

#[test]
fn ordinals() {
    check(
        "es",
        &[
            ("1.º", "primero"),
            ("1.ª", "primera"),
            ("1º", "primero"),
            ("2ª", "segunda"),
            ("3.º", "tercero"),
            ("10.º", "décimo"),
            ("21.º", "vigesimoprimero"),
            ("el 1.er premio", "el primer premio"),
            ("el 3.er lugar", "el tercer lugar"),
            ("el 3er lugar", "el tercer lugar"),
            ("la 1.ª vez", "la primera vez"),
            ("1° de mayo", "primero de mayo"),
        ],
    );
    unchanged("es", &["2er", "4.er", "2°", "1ºb", "1.ºa"]);
}

#[test]
fn decimals_percent_and_currency() {
    check(
        "es",
        &[
            ("3,14", "tres coma catorce"),
            ("0,5", "cero coma cinco"),
            ("0,05", "cero coma cero cinco"),
            (
                "1.234,56",
                "mil doscientos treinta y cuatro coma cincuenta y seis",
            ),
            ("2,5%", "dos coma cinco por ciento"),
            ("10 %", "diez por ciento"),
            ("100 €", "cien euros"),
            ("0,50 €", "cincuenta céntimos"),
            ("0,01 €", "un céntimo"),
            ("1,01 €", "un euro con un céntimo"),
            ("$45", "cuarenta y cinco dólares"),
            ("$1,99", "un dólar con noventa y nueve centavos"),
            ("1.000.000 €", "un millón de euros"),
            ("2.000.000 €", "dos millones de euros"),
            ("15 EUR", "quince euros"),
            ("$5 mil", "cinco mil dólares"),
            ("$2,5 millones", "dos coma cinco millones de dólares"),
            ("$1 millón. Luego", "un millón de dólares. Luego"),
            ("$1 millón de", "un millón de dólares de"),
            ("$21 millones", "veintiún millones de dólares"),
            ("$2,1 millones", "dos coma uno millones de dólares"),
            ("10 USD", "diez dólares"),
        ],
    );
}

#[test]
fn times() {
    check(
        "es",
        &[
            ("a las 12:30", "a las doce y treinta"),
            ("a las 13:05", "a las trece y cinco"),
            ("a las 12:00", "a las doce"),
            ("de 9:00-17:00", "de nueve a diecisiete"),
        ],
    );
    unchanged("es", &["12:60", "25:00h", "12:3"]);
}

#[test]
fn dates_years_and_ranges() {
    check(
        "es",
        &[
            (
                "25 de julio de 1965",
                "veinticinco de julio de mil novecientos sesenta y cinco",
            ),
            ("1 de enero de 2000", "uno de enero de dos mil"),
            (
                "12/10/1492",
                "doce de octubre de mil cuatrocientos noventa y dos",
            ),
            ("2024-03-15", "quince de marzo de dos mil veinticuatro"),
            ("en 2024", "en dos mil veinticuatro"),
            ("en 1492", "en mil cuatrocientos noventa y dos"),
            ("1-20", "uno a veinte"),
            ("páginas 10-20", "páginas diez a veinte"),
            (
                "1965-1970",
                "mil novecientos sesenta y cinco a mil novecientos setenta",
            ),
            ("10-20 %", "diez a veinte por ciento"),
        ],
    );
    unchanged("es", &["20-1", "2024-13-45", "COVID-19", "0-5"]);
}

#[test]
fn references_units_and_symbols() {
    check(
        "es",
        &[
            ("Juan 3:16", "Juan tres, dieciséis"),
            ("Génesis 1:1-3", "Génesis uno, uno a tres"),
            ("50 km/h", "cincuenta kilómetros por hora"),
            ("3,5 kg", "tres coma cinco kilogramos"),
            ("1 m²", "un metro cuadrado"),
            ("100 m²", "cien metros cuadrados"),
            ("25 °C", "veinticinco grados Celsius"),
            ("-5 °C", "menos cinco grados Celsius"),
            ("3/4", "tres cuartos"),
            ("½", "un medio"),
            ("§ 53", "párrafo cincuenta y tres"),
            ("§§ 1-3", "párrafos uno a tres"),
            ("A & B", "A y B"),
            ("él y/o ella", "él y o ella"),
            ("2 + 2 = 4", "dos más dos igual a cuatro"),
            ("#1", "número uno"),
            ("~50", "aproximadamente cincuenta"),
        ],
    );
    unchanged("es", &["km/h", "A&B", "x+y", "y/", "a/b"]);
}

#[test]
fn roman_numerals() {
    check(
        "es",
        &[
            ("Luis XIV", "Luis catorce"),
            ("Felipe II", "Felipe segundo"),
            ("Felipe VI", "Felipe sexto"),
            ("Fernando VII", "Fernando séptimo"),
            ("Carlos V", "Carlos quinto"),
            ("Alfonso X", "Alfonso décimo"),
            ("Juan Carlos I", "Juan Carlos primero"),
            ("Isabel II", "Isabel segunda"),
            ("Juana I", "Juana primera"),
            ("Juan Pablo II", "Juan Pablo segundo"),
            ("Juan XXIII", "Juan veintitrés"),
            ("siglo XIX", "siglo diecinueve"),
            ("siglo XXI", "siglo veintiuno"),
            ("capítulo III", "capítulo tres"),
            ("Fase I", "Fase uno"),
            ("Tipo V", "Tipo cinco"),
            ("Anexo III", "Anexo tres"),
        ],
    );
    unchanged(
        "es",
        &[
            "I",
            "V",
            "X",
            "CV",
            "MIX",
            "Generación X",
            "Malcolm X",
            "Rayos X",
            "la XIV edición",
            "el XIX",
            "Yo soy",
            "IIII",
            "Luis XL",
        ],
    );
}

#[test]
fn abbreviations() {
    check(
        "es",
        &[
            ("Sra. López", "señora López"),
            ("Srta. Ruiz", "señorita Ruiz"),
            ("Dr. Pérez", "doctor Pérez"),
            ("Dra. Gil", "doctora Gil"),
            ("Dña. María", "doña María"),
            ("Dª María", "doña María"),
            ("n.º 5", "número cinco"),
            ("nº 5", "número cinco"),
            ("pág. 5", "página cinco"),
            ("págs. 5-7", "páginas cinco a siete"),
            ("art. 3", "artículo tres"),
            ("cap. 2", "capítulo dos"),
            ("vol. 2", "volumen dos"),
            ("p. ej. esto", "por ejemplo esto"),
            ("aprox. 5", "aproximadamente cinco"),
            ("EE. UU. y Francia", "Estados Unidos y Francia"),
            ("en EE. UU. Luego", "en Estados Unidos. Luego"),
            ("Avda. de América", "avenida de América"),
            ("en el 300 a. C.", "en el trescientos antes de Cristo."),
            ("el 79 d. C. y", "el setenta y nueve después de Cristo y"),
            (
                "300 a.C. y 79 d.C.",
                "trescientos antes de Cristo y setenta y nueve después de Cristo.",
            ),
            ("libros, etc. Y más", "libros, etcétera. Y más"),
            ("libros, etc., más", "libros, etcétera, más"),
        ],
    );
    unchanged(
        "es",
        &[
            "Sr",
            "el sr. de",
            "J. D. Salinger",
            "D. Juan",
            "la vitamina D. Luego",
            "pág. cinco",
            "Dra",
            "nº",
            "etcétera",
            "p. ejemplo",
        ],
    );
}

#[test]
fn false_positives() {
    unchanged(
        "es",
        &[
            "x86_64",
            "COVID-19",
            "MP3",
            "3D",
            "1,2,3",
            "B2B",
            "f(42)",
            "sin números aquí.",
        ],
    );
}

#[test]
fn sentence_ends_are_kept() {
    keeps_sentences(
        "es",
        &[
            "Nació en 1965. Murió en 2024.",
            "Costó 45,50 €. Luego, nada.",
            "Era el siglo XIX. Fin.",
            "Libros, cuadernos, etc. Después.",
            "¿A las 12:30? ¡Sí!",
        ],
    );
}

#[test]
fn numbers_agree_with_the_noun_after_them() {
    check(
        "es",
        &[
            ("1 casa", "una casa"),
            ("21 personas", "veintiuna personas"),
            ("200 personas", "doscientas personas"),
            ("1 vez", "una vez"),
            ("31 páginas", "treinta y una páginas"),
            ("1 libro", "un libro"),
            ("21 años", "veintiún años"),
            ("31 días", "treinta y un días"),
            ("21 millones de personas", "veintiún millones de personas"),
            ("1 Casa", "una Casa"),
        ],
    );
    check(
        "es",
        &[
            ("1 de mayo", "uno de mayo"),
            ("1 y 2", "uno y dos"),
            ("el 1 dice", "el uno dice"),
            ("01 casas", "cero uno casas"),
        ],
    );
}

#[test]
fn a_capitalized_word_before_a_time() {
    check("es", &[("Reunión 9:00", "Reunión nueve")]);
}

#[test]
fn capitals() {
    check(
        "es",
        &[
            (
                "PROHIBIDO FUMAR. SALIDA DE EMERGENCIA.",
                "Prohibido fumar. Salida de emergencia.",
            ),
            ("EL SEÑOR ES MI PASTOR.", "El señor es mi pastor."),
            ("¡ATENCIÓN! ÚLTIMA HORA.", "¡Atención! Última hora."),
            ("LO VI AYER Y ME SALUDÓ.", "Lo vi ayer y me saludó."),
            ("CAPÍTULO VI", "Capítulo seis"),
            ("EL REY ALFONSO XIII REINÓ.", "El rey Alfonso trece reinó."),
            ("SR. GARCÍA, LE ESPERAMOS.", "señor García, le esperamos."),
            ("el SEÑOR es mi pastor", "el Señor es mi pastor"),
            ("la ONU y la OTAN", "la ONU y la OTAN"),
            ("ÑANDÚ Y ÑOQUI", "Ñandú y ñoqui"),
        ],
    );
    check(
        "es",
        &[(
            "Felipe VI y la ONU, la UE y el PIB.",
            "Felipe sexto y la ONU, la UE y el PIB.",
        )],
    );
    unchanged("es", &["el MP3 y los PDFs"]);
}

#[test]
fn regnal_numerals_and_titles_in_capitals() {
    check(
        "es",
        &[
            ("EL SR. GARCÍA ESTÁ AQUÍ.", "El señor García está aquí."),
            (
                "EL REY FELIPE VI HABLÓ HOY.",
                "El rey Felipe sexto habló hoy.",
            ),
            ("YO VI LA CASA.", "Yo vi la casa."),
            ("CARLOS V Y FELIPE II.", "Carlos quinto y Felipe segundo."),
            ("NO GRACIAS.", "No gracias."),
        ],
    );
    unchanged("es", &["ONU, OTAN Y UE."]);
}

#[test]
fn clauses_in_capitals_for_emphasis() {
    check(
        "es",
        &[
            (
                "Y Jesús les respondió: YO SOY EL CAMINO Y LA VERDAD, nadie viene.",
                "Y Jesús les respondió: yo soy el camino y la verdad, nadie viene.",
            ),
            (
                "Miró el pastel y dijo NO ES PARA MÍ, gracias.",
                "Miró el pastel y dijo no es para mí, gracias.",
            ),
            (
                "Dicen que LA OTAN ENVÍA TROPAS a la frontera.",
                "Dicen que la otan envía tropas a la frontera.",
            ),
            (
                "Hablaron DE LA UE Y DE EEUU durante horas.",
                "Hablaron de la UE y de EEUU durante horas.",
            ),
            (
                "Dijeron que la UE PARA TODO el mundo es importante.",
                "Dijeron que la UE para todo el mundo es importante.",
            ),
            (
                "Dijo: YA ESO ES ASÍ, AÚN ESA CASA IBA BIEN, y se fue.",
                "Dijo: ya eso es así, aún esa casa iba bien, y se fue.",
            ),
            (
                "Dijo: ES ASI, OS LO DIGO, y se fue.",
                "Dijo: es así, os lo digo, y se fue.",
            ),
            (
                "Dijo: ES ASÍ, OS LO DIGO, y se fue.",
                "Dijo: es así, os lo digo, y se fue.",
            ),
        ],
    );
}

#[test]
fn lone_words_and_pairs_in_capitals() {
    check(
        "es",
        &[
            ("Y esto NO dice nada.", "Y esto no dice nada."),
            ("Hay UN solo Dios.", "Hay un solo Dios."),
            ("El es DIOS sobre todo.", "El es Dios sobre todo."),
            ("ÉL lo dijo.", "Él lo dijo."),
            ("NO, dijo él.", "No, dijo él."),
            ("Lean JUAN 3:16 hoy.", "Lean Juan tres, dieciséis hoy."),
            ("Llegó el 5 DE MAYO.", "Llegó el cinco de mayo."),
            ("Corrió 10 KM ayer.", "Corrió diez KM ayer."),
            (
                "En el CAPÍTULO IV, LUIS XIV leyó.",
                "En el capítulo cuatro, Luis catorce leyó.",
            ),
            ("HAY UN SOLO DIOS.", "Hay un solo dios."),
            ("Dijo: ES ASI, y se fue.", "Dijo: es así, y se fue."),
            ("Él es el ÚNICO Dios.", "Él es el Único Dios."),
            ("YO SOY el camino.", "Yo soy el camino."),
        ],
    );
    unchanged("es", &["Los EEUU, la UE, la ONU y la OTAN."]);
}

#[test]
fn phrases_of_common_and_long_words_in_capitals() {
    check(
        "es",
        &[("pero NO ESTABA en ellos.", "pero no estaba en ellos.")],
    );
}

#[test]
fn abbreviated_books_before_a_reference_in_capitals() {
    check(
        "es",
        &[
            (
                "Lean AP 22:18 hoy.",
                "Lean Apocalipsis veintidós, dieciocho hoy.",
            ),
            ("Lean ROM. 8:3 hoy.", "Lean Romanos ocho, tres hoy."),
            (
                "El PSG 2:1 contra el Madrid.",
                "El PSG dos, uno contra el Madrid.",
            ),
        ],
    );
}

#[test]
fn bible_references() {
    check(
        "es",
        &[
            (
                "1 Juan 5:18; 6:10",
                "primera de Juan cinco, dieciocho; seis, diez",
            ),
            ("I Corintios 13:4", "primera de Corintios trece, cuatro"),
            ("2 Reyes 2:11", "segundo de Reyes dos, once"),
            ("Jn 3,16", "Juan tres, dieciséis"),
            (
                "Ro 8:28, 31, 35",
                "Romanos ocho, veintiocho, treinta y uno, treinta y cinco",
            ),
            ("Juan 3:16a", "Juan tres, dieciséis"),
            ("Llegó a las 6:10.", "Llegó a las seis y diez."),
            ("Cuesta 3,16 euros.", "Cuesta tres coma dieciséis euros."),
            ("Juan Carlos I", "Juan Carlos primero"),
        ],
    );
}

#[test]
fn numbers_by_a_book_name() {
    check(
        "es",
        &[
            (
                "Juan sacó un 7,5 y Pedro 8,5.",
                "Juan sacó un siete coma cinco y Pedro ocho coma cinco.",
            ),
            ("1. Juan 3:16", "uno. Juan tres, dieciséis"),
        ],
    );
}

#[test]
fn first_names_by_a_number() {
    check(
        "es",
        &[
            (
                "Notas: Tim 8,5 y Jos 7,5.",
                "Notas: Tim ocho coma cinco y Jos siete coma cinco.",
            ),
            ("1 Ti 3:16", "primera de Timoteo tres, dieciséis"),
            ("3 Juan 4", "tercera de Juan cuatro"),
        ],
    );
}

#[test]
fn first_name_books_before_a_time_marker() {
    check(
        "es",
        &[
            ("Jos 7,5", "Jos siete coma cinco"),
            ("Jos 6:30 horas", "Jos seis y treinta horas"),
        ],
    );
}

#[test]
fn abbreviated_months_and_weekdays() {
    check(
        "es",
        &[
            ("25 dic. 2024", "veinticinco diciembre dos mil veinticuatro"),
            ("lun. 6 ene.", "lunes seis enero."),
            (
                "el 3 de ago. de 2020",
                "el tres de agosto de dos mil veinte",
            ),
            (
                "sáb. 14 sept. 2024",
                "sábado catorce septiembre dos mil veinticuatro",
            ),
        ],
    );
    check("es", &[("el mar 6 veces", "el mar seis veces")]);
    unchanged("es", &["El mar está en calma.", "Vie de tout."]);
}

#[test]
fn durations_and_more_units() {
    check(
        "es",
        &[
            ("1 h", "una hora"),
            ("21 h", "veintiuna horas"),
            ("1 h 20 min", "una hora y veinte minutos"),
            ("90 min", "noventa minutos"),
            ("1 min", "un minuto"),
            ("1,5 s", "uno coma cinco segundos"),
            ("30 seg", "treinta segundos"),
            ("1,5 h", "uno coma cinco horas"),
            ("1 GB", "un gigabyte"),
            ("16 GB", "dieciséis gigabytes"),
            ("2,4 GHz", "dos coma cuatro gigahercios"),
            ("33 cl", "treinta y tres centilitros"),
            ("1,80 m", "uno coma ochenta metros"),
            ("1,5 millones", "uno coma cinco millones"),
        ],
    );
}

#[test]
fn a_sentence_after_a_month_and_a_weekday_before_a_date() {
    check(
        "es",
        &[
            (
                "Fuimos al mar. 3 niños se perdieron.",
                "Fuimos al mar. tres niños se perdieron.",
            ),
            ("mar. 5 nov.", "martes cinco noviembre."),
            ("Esperé 1 min. y salí.", "Esperé un minuto y salí."),
        ],
    );
    keeps_sentences("es", &["Fuimos al mar. 3 niños se perdieron."]);
}

#[test]
fn a_sentence_after_a_day_and_month_or_a_unit() {
    check(
        "es",
        &[
            (
                "Llegó el 5 dic. 3 personas esperaban.",
                "Llegó el cinco dic. tres personas esperaban.",
            ),
            (
                "Corrió 5 km. después descansó.",
                "Corrió cinco kilómetros. después descansó.",
            ),
        ],
    );
}

#[test]
fn durations_after_a_preposition() {
    check(
        "es",
        &[("desde 1 h 20 min", "desde una hora y veinte minutos")],
    );
}

#[test]
fn amounts_mixed_numbers_signs_scores_and_ratios() {
    check(
        "es",
        &[
            ("1,2 M€", "uno coma dos millones de euros"),
            ("1 M€", "un millón de euros"),
            ("2,5 k€", "dos mil quinientos euros"),
            ("USD 100", "cien dólares"),
            ("2 1/2", "dos y medio"),
            ("3 1/4", "tres y un cuarto"),
            ("3 × 5", "tres por cinco"),
            ("2 x 3 m", "dos por tres metros"),
            ("10 - 3 = 7", "diez menos tres igual a siete"),
            ("3 < 4", "tres menor que cuatro"),
            ("±5", "más menos cinco"),
            ("5x", "cinco veces"),
            ("1x", "una vez"),
            ("21x", "veintiuna veces"),
            ("×2", "por dos"),
            ("24/7", "veinticuatro siete"),
            ("50/50", "cincuenta-cincuenta"),
            ("ganó 3-1", "ganó tres a uno"),
            ("una victoria 2-0", "una victoria dos a cero"),
            ("formato 16:9", "formato dieciséis a nueve"),
            ("una proporción de 3:1", "una proporción de tres a uno"),
            ("a las 16:30", "a las dieciséis y treinta"),
            ("Juan 3:16", "Juan tres, dieciséis"),
        ],
    );
    check(
        "es",
        &[
            ("El resultado 15:30", "El resultado quince y treinta"),
            (
                "ganó 10:30 de la mañana",
                "ganó diez y treinta de la mañana",
            ),
            ("R$ 5", "R$ cinco"),
            ("$1-21", "uno a veintiún dólares"),
        ],
    );
    unchanged("es", &["16:9", "3-1", "x86", "x2", "M€"]);
}

#[test]
fn times_with_seconds() {
    check(
        "es",
        &[
            (
                "A la 1:30:45.",
                "A la una, treinta minutos y cuarenta y cinco segundos.",
            ),
            ("a las 13:00:45", "a las trece, cuarenta y cinco segundos"),
            (
                "Corrió en 2:05:30.",
                "Corrió en dos horas, cinco minutos y treinta segundos.",
            ),
        ],
    );
    unchanged("es", &["a las 25:00:00", "12:61:00"]);
}

#[test]
fn ranges_of_times_and_hours() {
    check(
        "es",
        &[
            ("De 9 a 17 h.", "De nueve a diecisiete horas."),
            ("Abierto 9-17 h.", "Abierto nueve a diecisiete horas."),
            ("de 9h a 17h", "de nueve horas a diecisiete horas"),
            ("a las 17:00 h", "a las diecisiete horas"),
            ("a las 17 h", "a las diecisiete horas"),
            ("12h30", "doce horas y treinta"),
            ("tardó 3 h en llegar", "tardó tres horas en llegar"),
            ("1 h", "una hora"),
            ("tardó 30 h", "tardó treinta horas"),
        ],
    );
    unchanged("es", &["25:00h"]);
}

#[test]
fn months_with_years_quarters_and_decades() {
    check(
        "es",
        &[
            ("T5 2024", "T5 dos mil veinticuatro"),
            ("1T 2024", "1T dos mil veinticuatro"),
            ("17:00 h30", "diecisiete h30"),
        ],
    );
    check(
        "es",
        &[
            (
                "En 12/2024 fuimos.",
                "En diciembre de dos mil veinticuatro fuimos.",
            ),
            (
                "El T3 2024.",
                "El tercer trimestre de dos mil veinticuatro.",
            ),
            ("T1 2024", "Primer trimestre de dos mil veinticuatro"),
            ("T2 2024", "Segundo trimestre de dos mil veinticuatro"),
            ("Los años 60.", "Los años sesenta."),
        ],
    );
    unchanged("es", &["2010-11"]);
}

#[test]
fn ratios_of_three_numbers() {
    unchanged("es", &["fertilizante 10:10:10"]);
    check("es", &[("un T3 2024", "un T3 dos mil veinticuatro")]);
}

#[test]
fn clock_times_before_a_preposition() {
    check(
        "es",
        &[(
            "A las 13:30:45 en Madrid.",
            "A las trece, treinta minutos y cuarenta y cinco segundos en Madrid.",
        )],
    );
}

#[test]
fn postal_codes_identifiers_codes_and_phones() {
    check(
        "es",
        &[
            ("28001 Madrid", "dos ocho cero cero uno Madrid"),
            ("C.P. 28001", "C.P. dos ocho cero cero uno"),
            (
                "código postal 08001",
                "código postal cero ocho cero cero uno",
            ),
            (
                "Pedido 12345678",
                "Pedido uno dos tres cuatro cinco seis siete ocho",
            ),
            ("n.º 00123", "número cero cero uno dos tres"),
            ("n.º 12345", "número doce mil trescientos cuarenta y cinco"),
            (
                "Pedido n.º 12345",
                "Pedido número uno dos tres cuatro cinco",
            ),
            (
                "ISBN 978-84-376-0494-7",
                "ISBN nueve siete ocho, ocho cuatro, tres siete seis, cero cuatro nueve cuatro, siete",
            ),
            ("vuelo IB 3456", "vuelo IB tres cuatro cinco seis"),
            ("puerta B12", "puerta B doce"),
            (
                "Tel. 612 345 678",
                "Teléfono seis uno dos, tres cuatro cinco, seis siete ocho",
            ),
            (
                "Tel.: 91 123 45 67",
                "Teléfono: nueve uno, uno dos tres, cuatro cinco, seis siete",
            ),
            (
                "teléfono 612345678",
                "teléfono seis uno dos tres cuatro cinco seis siete ocho",
            ),
            (
                "612 345 678 habitantes",
                "seiscientos doce millones trescientos cuarenta y cinco mil seiscientos setenta y ocho habitantes",
            ),
            ("el 28001", "el veintiocho mil uno"),
        ],
    );
    unchanged("es", &["MP3 y COVID-19", "2010-11"]);
    keeps_sentences("es", &["Teléfono 612 345 678. Gracias."]);
}

#[test]
fn numbers_with_a_letter() {
    check(
        "es",
        &[
            ("n.º 132A", "número ciento treinta y dos A"),
            ("núm. 12B", "número doce B"),
            ("N.º 132A", "número ciento treinta y dos A"),
            ("Nº 132A", "número ciento treinta y dos A"),
            ("n.º 12A o 12B", "número doce A o doce B"),
        ],
    );
    unchanged("es", &["132A"]);
}

#[test]
fn identifiers_phones_and_postal_codes_next_to_counts() {
    check(
        "es",
        &[
            (
                "La ciudad cuenta 12345 habitantes.",
                "La ciudad cuenta doce mil trescientos cuarenta y cinco habitantes.",
            ),
            (
                "pedido n.º 12345678",
                "pedido número uno dos tres cuatro cinco seis siete ocho",
            ),
            (
                "912 345 678",
                "novecientos doce millones trescientos cuarenta y cinco mil seiscientos setenta y ocho",
            ),
        ],
    );
}

#[test]
fn correos_enlaces_usuarios_y_etiquetas() {
    check(
        "es",
        &[
            (
                "Escribe a juan@correo.es.",
                "Escribe a juan arroba correo punto es.",
            ),
            (
                "ana_lopez@mail.com",
                "ana guion bajo lopez arroba mail punto com",
            ),
            (
                "https://ejemplo.es/1965",
                "ejemplo punto es barra mil novecientos sesenta y cinco",
            ),
            (
                "www.ejemplo.es/a-b",
                "w w w punto ejemplo punto es barra a guion b",
            ),
            ("@usuario", "arroba usuario"),
            ("#Madrid", "hashtag Madrid"),
        ],
    );
    unchanged("es", &["C#", "ejemplo.es", "hola.es"]);
}

#[test]
fn versiones_y_archivos() {
    check(
        "es",
        &[
            ("versión 2.3.1", "versión dos punto tres punto uno"),
            ("v1.2.3", "versión uno punto dos punto tres"),
            ("el archivo informe.pdf", "el archivo informe punto PDF"),
        ],
    );
}

#[test]
fn direcciones() {
    check(
        "es",
        &[
            ("C/ Mayor 5", "calle Mayor cinco"),
            ("Pza. de España", "plaza de España"),
            ("Ctra. de Burgos", "carretera de Burgos"),
            ("Avda. de América", "avenida de América"),
        ],
    );
    unchanged("es", &["cuenta c/c", "C/ y", "c/ el"]);
}

#[test]
fn con_y_calle() {
    check(
        "es",
        &[
            ("c/ Mayor 5", "calle Mayor cinco"),
            ("c/ de Alcalá, 3", "calle de Alcalá, tres"),
            ("C/ IVA", "C/ iva"),
        ],
    );
    unchanged(
        "es",
        &[
            "El precio c/ IVA",
            "envío c/ DHL",
            "Pagos c/ Tarjeta",
            "c/ de Alcalá",
            "Llegamos a la Pza. Luego comimos.",
            "Tomamos la Ctra. Después paramos.",
        ],
    );
    keeps_sentences(
        "es",
        &[
            "Llegamos a la Pza. Luego comimos.",
            "Tomamos la Ctra. Después paramos.",
        ],
    );
}

#[test]
fn a_half_agrees_with_a_feminine_noun() {
    check(
        "es",
        &[
            ("2 1/2 tazas de harina", "dos y media tazas de harina"),
            ("1 1/2 horas", "una y media horas"),
            ("21 1/2 tazas", "veintiuna y media tazas"),
            ("2 3/4 tazas", "dos y tres cuartos tazas"),
            ("2 1/2 kilos", "dos y medio kilos"),
            ("2 1/2", "dos y medio"),
            ("3 1/2 libros", "tres y medio libros"),
        ],
    );
}

#[test]
fn abbreviated_books_read_with_their_names() {
    check(
        "es",
        &[
            (
                "Mar. 10:30, Jue. 10:30",
                "Mar. diez y treinta, Jue. diez y treinta",
            ),
            ("Mc.5,24", "Marcos cinco, veinticuatro"),
            ("Rom. 8:28", "Romanos ocho, veintiocho"),
            ("Ap 3:20", "Apocalipsis tres, veinte"),
            ("Mr 10:45", "Marcos diez, cuarenta y cinco"),
            ("Juan 3.16", "Juan tres, dieciséis"),
            ("(Jn.5.24)", "(Juan cinco, veinticuatro)"),
            ("1 Co 13:4", "primera de Corintios trece, cuatro"),
            ("Ef 5:18;6:10", "Efesios cinco, dieciocho; seis, diez"),
        ],
    );
    unchanged("es", &["Mr. Smith", "Ap.", "Os quiero"]);
}

#[test]
fn judges_and_thursday() {
    check(
        "es",
        &[
            ("Jue 6:12", "Jue seis y doce"),
            ("Jue 10:30", "Jue diez y treinta"),
            ("Jue. 10:30", "Jue. diez y treinta"),
            ("Jue 13:5", "Jue trece, cinco"),
            ("Jueces 6:12", "Jueces seis, doce"),
        ],
    );
}

#[test]
fn roman_numbered_books_and_comma_references() {
    check(
        "es",
        &[
            ("I Sam. 15:22", "primero de Samuel quince, veintidós"),
            (
                "Lea 1 Sam. 15:22.",
                "Lea primero de Samuel quince, veintidós.",
            ),
            ("II Cor.5:10", "segunda de Corintios cinco, diez"),
            ("Hechos 3,19-21", "Hechos tres, diecinueve a veintiuno"),
        ],
    );
    unchanged("es", &["Juan 1,7-2,3"]);
}

#[test]
fn weekdays_and_months_before_times_are_no_books() {
    check(
        "es",
        &[
            (
                "El 2 Mar. 10:30 salimos.",
                "El dos Mar. diez y treinta salimos.",
            ),
            ("el 3 Jue 10:30", "el tres Jue diez y treinta"),
            ("I Sam. 15:22", "primero de Samuel quince, veintidós"),
            (
                "Lea 1 Sam. 15:22.",
                "Lea primero de Samuel quince, veintidós.",
            ),
        ],
    );
}

#[test]
fn falling_ranges_after_a_book_are_numbers() {
    unchanged("es", &["Lucas 1,5-2", "Mateo 12,50-15"]);
    check(
        "es",
        &[("Juan 3,16-18", "Juan tres, dieciséis a dieciocho")],
    );
}

#[test]
fn references_with_a_space_at_the_separator() {
    check(
        "es",
        &[
            ("(I Pedro 5: 7)", "(primera de Pedro cinco, siete)"),
            (
                "(1 Tesalonicenses 1: 4-6)",
                "(primera de Tesalonicenses uno, cuatro a seis)",
            ),
            (
                "(II Cor 5. 18-19)",
                "(segunda de Corintios cinco, dieciocho a diecinueve)",
            ),
            ("(I Juan 1 :9)", "(primera de Juan uno, nueve)"),
            ("(II Tim. 3)", "(segunda de Timoteo tres)"),
            ("a las 6: 10", "a las seis: diez"),
            ("Juan tiene 2: 3 hijos", "Juan tiene dos: tres hijos"),
            (
                "Capítulo 5. 18 personas vinieron.",
                "Capítulo cinco. dieciocho personas vinieron.",
            ),
            (
                "Lee Juan 5. 18 hombres vinieron.",
                "Lee Juan cinco. dieciocho hombres vinieron.",
            ),
        ],
    );
    keeps_sentences(
        "es",
        &[
            "Capítulo 5. 18 personas vinieron.",
            "Lee Juan 5. 18 hombres vinieron.",
        ],
    );
}

#[test]
fn references_glued_or_after_a_first_name_with_a_period() {
    check(
        "es",
        &[
            ("Jos 1.3", "Jos uno, tres"),
            ("Juan 10:05", "Juan diez, cinco"),
        ],
    );
}

#[test]
fn a_verse_may_start_with_a_zero_after_a_book_name() {
    check("es", &[("Salmo 119:05", "Salmo ciento diecinueve, cinco")]);
}

#[test]
fn a_verse_of_three_digits_after_a_period() {
    check(
        "es",
        &[("Sal 119.105.", "Salmo ciento diecinueve, ciento cinco.")],
    );
}
