//! Spanish.

use crate::language::{
    BASIC, Currency, Data, Language, abbreviations, n2words, replace_last_word, starts_name,
    strip_zeros,
};
use n2words::FormKind;

pub(crate) struct Spanish;

/// The books of the Bible, for "Juan 3:16".
const BIBLE_BOOKS: &[&str] = &[
    "Génesis",
    "Éxodo",
    "Levítico",
    "Números",
    "Deuteronomio",
    "Josué",
    "Jueces",
    "Rut",
    "Samuel",
    "Reyes",
    "Crónicas",
    "Esdras",
    "Nehemías",
    "Ester",
    "Job",
    "Salmo",
    "Salmos",
    "Proverbios",
    "Eclesiastés",
    "Cantares",
    "Isaías",
    "Jeremías",
    "Lamentaciones",
    "Ezequiel",
    "Daniel",
    "Oseas",
    "Joel",
    "Amós",
    "Abdías",
    "Jonás",
    "Miqueas",
    "Nahúm",
    "Habacuc",
    "Sofonías",
    "Hageo",
    "Zacarías",
    "Malaquías",
    "Mateo",
    "Marcos",
    "Lucas",
    "Juan",
    "Hechos",
    "Romanos",
    "Corintios",
    "Gálatas",
    "Efesios",
    "Filipenses",
    "Colosenses",
    "Tesalonicenses",
    "Timoteo",
    "Tito",
    "Filemón",
    "Hebreos",
    "Santiago",
    "Pedro",
    "Judas",
    "Apocalipsis",
];

/// Their usual abbreviations and the names read for them, for "Jn 3:16".
const BOOK_ABBREVIATIONS: &[(&str, &str)] = &[
    ("Ti", "Timoteo"),
    ("Gn", "Génesis"),
    ("Gén", "Génesis"),
    ("Éx", "Éxodo"),
    ("Ex", "Éxodo"),
    ("Lv", "Levítico"),
    ("Lev", "Levítico"),
    ("Nm", "Números"),
    ("Núm", "Números"),
    ("Dt", "Deuteronomio"),
    ("Jos", "Josué"),
    ("Jue", "Jueces"),
    ("Rt", "Rut"),
    ("Sam", "Samuel"),
    ("Re", "Reyes"),
    ("Cr", "Crónicas"),
    ("Esd", "Esdras"),
    ("Neh", "Nehemías"),
    ("Est", "Ester"),
    ("Sal", "Salmo"),
    ("Pr", "Proverbios"),
    ("Prov", "Proverbios"),
    ("Ec", "Eclesiastés"),
    ("Ecl", "Eclesiastés"),
    ("Cnt", "Cantares"),
    ("Is", "Isaías"),
    ("Jer", "Jeremías"),
    ("Lm", "Lamentaciones"),
    ("Lam", "Lamentaciones"),
    ("Ez", "Ezequiel"),
    ("Dn", "Daniel"),
    ("Os", "Oseas"),
    ("Jl", "Joel"),
    ("Am", "Amós"),
    ("Abd", "Abdías"),
    ("Jon", "Jonás"),
    ("Miq", "Miqueas"),
    ("Nah", "Nahúm"),
    ("Hab", "Habacuc"),
    ("Sof", "Sofonías"),
    ("Hag", "Hageo"),
    ("Zac", "Zacarías"),
    ("Mal", "Malaquías"),
    ("Mt", "Mateo"),
    ("Mr", "Marcos"),
    ("Mc", "Marcos"),
    ("Lc", "Lucas"),
    ("Jn", "Juan"),
    ("Hch", "Hechos"),
    ("Ro", "Romanos"),
    ("Rom", "Romanos"),
    ("Co", "Corintios"),
    ("Cor", "Corintios"),
    ("Gá", "Gálatas"),
    ("Gál", "Gálatas"),
    ("Ef", "Efesios"),
    ("Fil", "Filipenses"),
    ("Flp", "Filipenses"),
    ("Col", "Colosenses"),
    ("Ts", "Tesalonicenses"),
    ("Tes", "Tesalonicenses"),
    ("Tim", "Timoteo"),
    ("Tit", "Tito"),
    ("Flm", "Filemón"),
    ("Heb", "Hebreos"),
    ("Stg", "Santiago"),
    ("Sant", "Santiago"),
    ("Pe", "Pedro"),
    ("Jud", "Judas"),
    ("Ap", "Apocalipsis"),
    ("Apoc", "Apocalipsis"),
];

static DATA: Data = Data {
    n2words: "es",
    basic: false,
    decimal: ',',
    groups: &['.', ' ', '\u{a0}', '\u{202f}'],
    point: "coma",
    fraction_by_digit: false,
    minus: "menos",
    to: "a",
    percent: "por ciento",
    months: [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ],
    short_months: &[
        ("ene", "enero"),
        ("feb", "febrero"),
        ("mar", "marzo"),
        ("abr", "abril"),
        ("may", "mayo"),
        ("jun", "junio"),
        ("jul", "julio"),
        ("ago", "agosto"),
        ("sept", "septiembre"),
        ("sep", "septiembre"),
        ("oct", "octubre"),
        ("nov", "noviembre"),
        ("dic", "diciembre"),
    ],
    short_weekdays: &[
        ("lun", "lunes"),
        ("mar", "martes"),
        ("mié", "miércoles"),
        ("jue", "jueves"),
        ("vie", "viernes"),
        ("sáb", "sábado"),
        ("dom", "domingo"),
    ],
    short_month_words: &["mar"],
    day_of: "de",
    hours_word: true,
    time_words: &[
        "a",
        "las",
        "la",
        "desde",
        "hasta",
        "de",
        "sobre",
        "y",
        "o",
        "entre",
        "hacia",
        "lunes",
        "martes",
        "miércoles",
        "jueves",
        "viernes",
        "sábado",
        "domingo",
    ],
    ordinal_suffixes: &[".er", ".º", ".ª", "º", "ª", "er", "°"],
    counting_nouns: &[
        "capítulo",
        "tomo",
        "parte",
        "libro",
        "acto",
        "volumen",
        "título",
        "artículo",
        "salmo",
        "siglo",
        "fase",
        "tipo",
        "grupo",
        "clase",
        "nivel",
        "anexo",
        "apéndice",
        "sección",
        "temporada",
        "episodio",
        "lección",
        "vol",
    ],
    abbreviations: abbreviations![
        "Tel." => "Teléfono" Phrase, "Telf." => "Teléfono" Phrase, "Tlf." => "Teléfono" Phrase,
        "Srta." => "señorita" Title, "Sra." => "señora" Title, "Sr." => "señor" Title,
        "Dra." => "doctora" Title, "Dr." => "doctor" Title, "Dña." => "doña" Title,
        "Dª" => "doña" Title, "Sta." => "santa" Title,
        "Sto." => "santo" Title, "Uds." => "ustedes" Phrase, "Ud." => "usted" Phrase,
        "Avda." => "avenida" Phrase, "núm." => "número" Number, "n.º" => "número" Number,
        "nº" => "número" Number, "Nº" => "número" Number, "N.º" => "número" Number, "págs." => "páginas" Number, "pág." => "página" Number,
        "art." => "artículo" Number, "cap." => "capítulo" Number, "vol." => "volumen" Number,
        "p. ej." => "por ejemplo" Phrase, "aprox." => "aproximadamente" Phrase,
        "EE. UU." => "Estados Unidos" PhraseEnd, "y/o" => "y o" Phrase,
        "a. C." => "antes de Cristo" PhraseEnd, "d. C." => "después de Cristo" PhraseEnd,
        "a.C." => "antes de Cristo" PhraseEnd, "d.C." => "después de Cristo" PhraseEnd,
        "etc." => "etcétera" PhraseEnd,
    ],
    currencies: [
        ["euro", "euros", "céntimo", "céntimos"],
        ["dólar", "dólares", "centavo", "centavos"],
        ["libra", "libras", "penique", "peniques"],
        ["franco CFA", "francos CFA", "", ""],
    ],
    scales: &["mil", "millón", "millones", "billón", "billones"],
    degrees: ["grado", "grados"],
    units: &[
        ("km/h", ["kilómetro por hora", "kilómetros por hora"]),
        ("m/s", ["metro por segundo", "metros por segundo"]),
        ("km²", ["kilómetro cuadrado", "kilómetros cuadrados"]),
        ("m²", ["metro cuadrado", "metros cuadrados"]),
        ("km", ["kilómetro", "kilómetros"]),
        ("cm", ["centímetro", "centímetros"]),
        ("mm", ["milímetro", "milímetros"]),
        ("mg", ["miligramo", "miligramos"]),
        ("ml", ["mililitro", "mililitros"]),
        ("kg", ["kilogramo", "kilogramos"]),
        ("m", ["metro", "metros"]),
        ("g", ["gramo", "gramos"]),
        ("l", ["litro", "litros"]),
        ("cl", ["centilitro", "centilitros"]),
        ("dl", ["decilitro", "decilitros"]),
        ("h", ["hora", "horas"]),
        ("min", ["minuto", "minutos"]),
        ("s", ["segundo", "segundos"]),
        ("seg", ["segundo", "segundos"]),
        ("ms", ["milisegundo", "milisegundos"]),
        ("KB", ["kilobyte", "kilobytes"]),
        ("kB", ["kilobyte", "kilobytes"]),
        ("MB", ["megabyte", "megabytes"]),
        ("GB", ["gigabyte", "gigabytes"]),
        ("TB", ["terabyte", "terabytes"]),
        ("MHz", ["megahercio", "megahercios"]),
        ("GHz", ["gigahercio", "gigahercios"]),
    ],
    abbreviated_units: &["min", "seg"],
    fractions: [
        "un medio",
        "un tercio",
        "dos tercios",
        "un cuarto",
        "tres cuartos",
    ],
    duration_and: true,
    and: "y",
    plus: "más",
    equals: "igual a",
    number_word: "número",
    about: "aproximadamente",
    section: ["párrafo", "párrafos"],
    books: BIBLE_BOOKS,
    book_abbreviations: BOOK_ABBREVIATIONS,
    book_first_names: &["Jos", "Sam", "Tim"],
    one_chapter_books: &["Juan"],
    numbered_books: &[
        ("Samuel", 2),
        ("Reyes", 2),
        ("Crónicas", 2),
        ("Corintios", 2),
        ("Tesalonicenses", 2),
        ("Timoteo", 2),
        ("Pedro", 2),
        ("Juan", 3),
    ],
    time_markers: &[
        "horas",
        "hora",
        "hrs",
        "h",
        "a.m.",
        "p.m.",
        "de la mañana",
        "de la tarde",
        "de la noche",
    ],
    roman_words: &["vi"],
    short_words: &[
        "de", "la", "que", "el", "no", "en", "es", "un", "se", "los", "me", "una", "por", "lo",
        "las", "con", "su", "mi", "para", "él", "está", "qué", "más", "te", "al", "le", "del",
        "ella", "si", "este", "yo", "como", "muy", "esta", "son", "tu", "pero", "hay", "ha",
        "todo", "eso", "fue", "ya", "casa", "nos", "aquí", "sus", "tan", "nada", "ser", "bien",
        "era", "he", "vez", "algo", "esto", "solo", "dos", "cómo", "hace", "ese", "sin", "soy",
        "día", "ir", "sé", "hoy", "vida", "va", "años", "creo", "esa", "dijo", "tú", "voy", "has",
        "poco", "mis", "así", "ver", "ni", "tres", "eres", "mí", "uno", "sabe", "cada", "han",
        "les", "hizo", "días", "agua", "ayer", "hora", "tus", "otra", "sí", "ti", "año", "toda",
        "vas", "gran", "otro", "sólo", "cuál", "país", "os", "buen", "mal", "aún", "dice", "sea",
        "casi", "niño", "allí", "dio", "Dios", "ahí", "sido", "vino", "da", "café", "amor", "hijo",
        "debe", "será", "idea", "unos", "leer", "gato", "ojos", "cosa", "diez", "mano", "vive",
        "vi", "tren", "van", "tal", "tipo", "pasó", "sino", "cama", "sol", "fin", "fui", "dar",
        "lado", "deja", "mesa", "ve", "frío", "puso", "tuvo", "veo", "río", "luz", "ido", "bajo",
        "auto", "dejó", "cara", "dije", "mes", "pasa", "pelo", "alto", "eran", "pan", "vivo",
        "unas", "haya", "edad", "hice", "hija", "ropa", "vio", "caso", "pudo", "seis", "usar",
        "mar", "sola", "iba", "tuve", "esos", "mío", "plan", "vaya", "debo", "cree", "té", "allá",
        "tras", "esas", "mamá", "niña", "esté", "caja", "vale", "voz", "pie", "oído", "aire",
        "haga", "vos", "mira", "mala", "ven", "odio", "dan", "duro", "come", "rico", "paz", "par",
        "mil", "di", "tío", "pena", "tomó", "bebé", "cayó", "boca", "dado", "malo", "ello", "peor",
        "papá", "pude", "amo", "rey", "foto", "alta", "baño", "oír", "azul", "ves", "cena", "paso",
        "ocho", "hago", "luna", "rato", "toma", "modo", "rojo", "hubo", "sale", "haré", "seas",
        "loco", "pues", "dame", "sal", "cine", "ley", "jefe", "ama", "arte", "acá", "ante", "haz",
        "oro", "duda", "uso", "iré", "sala", "vaso", "mía", "tema", "caro", "alma", "taza", "piso",
        "sois", "digo", "peso", "pone", "cien", "obra", "dime", "hará", "pies", "lago", "toca",
        "irse", "miró", "isla", "daño", "hola", "sopa", "bebe", "éste", "ojo", "cual", "irme",
        "diga", "pase", "dile", "pedí", "taxi", "sacó", "real", "vais", "lee", "gana", "flor",
        "raro", "roja", "piel", "ten", "ganó", "tele", "dejé", "útil", "pasé", "oh", "ésta",
        "sepa", "tuyo", "ruso", "baja", "bus", "oí", "sean", "cabo", "tuya", "roto", "doce",
        "comí", "sur", "anda", "trae", "caer", "abre", "cola", "casó", "tía", "temo", "fría",
        "leí", "cita", "rosa", "veía", "odia", "vete", "rica", "rara", "doy", "tomé", "mapa",
        "mató", "nací", "cae", "das", "nota", "dedo", "boda", "club", "sofá", "pez", "tomo",
        "puse", "olor", "dura", "zona", "sed", "dale", "deje", "robó", "negó", "irá", "reír",
        "arma", "miel", "beso", "eras", "dé", "echó", "poca", "gas", "golf", "suyo", "moda",
        "viva", "lobo", "leo", "pon", "bar", "oye", "aves", "león", "diré", "dudo", "suya", "paró",
        "oso", "fe", "paga", "oyó", "amar", "sonó", "dama", "daré", "daba", "vine", "irte", "usan",
        "sigo", "leyó", "seré", "bebo", "área", "hoja", "bajó", "coma", "jugo", "once", "vaca",
        "moto", "risa", "muro", "besó", "base", "pido", "zumo", "tiró", "uñas", "salí", "aun",
        "dejo", "mayo", "tocó", "coge", "feo", "cuyo", "humo", "duró", "vano", "echo", "cero",
        "meta", "sano", "veré", "oigo", "bici", "pide", "eh", "alas", "copa", "ése", "fila", "ah",
        "fama", "supo", "míos", "loca", "gris", "teme", "vía", "irán", "huir", "juez", "dará",
        "pura", "lava", "des", "cabe", "mono", "vea", "mata", "vela", "aman", "sexo", "crea",
        "uvas", "don", "guía", "gira", "saca", "amas", "creí", "ajo", "echa", "bote", "acto",
        "pesa", "cura", "masa", "pegó", "seco", "pagó", "cima", "deme", "ay", "caza", "rusa",
        "papa", "supe", "robo", "osos", "red", "creó", "iban", "iría", "nube", "debí", "pago",
        "puro", "suma", "tono", "seca", "tome", "bebí", "pozo", "gota", "ira", "huyó", "fuma",
        "fea", "ave", "vago", "leña", "abra", "siga", "lata", "menú", "ésa", "mide", "culo",
        "pata", "tela", "lea", "sana", "asco", "cuya", "sube", "ríe", "rayo", "cubo", "puta",
        "pica", "abrí", "rana", "caen", "ibas", "miré", "date", "palo", "zoo", "seda", "roca",
        "veas", "pese", "juro", "hilo", "olla", "gane", "jazz", "bola", "toro", "paro", "mas",
        "irás", "soñé", "tos", "ríos", "pico", "rota", "rama", "kilo", "maíz", "nave", "nido",
        "piña", "pila", "arco", "usas", "saco", "jugó", "váis", "olas", "toco", "nace", "tiro",
        "fiel", "gay", "aula", "tira", "pavo", "luce", "gol", "azar", "leía", "lujo", "dirá",
        "caí", "lavó", "cogí", "nado", "mire", "raza", "cuán", "gata", "oyes", "cría", "pega",
        "usó", "goma", "cruz", "tasa", "lana", "voló", "tapa", "pera", "mate", "mías", "mudó",
        "leas", "rio", "ovni", "miro", "den", "buey", "capa", "lees", "dejá", "ruta", "viví",
        "gano", "bala", "fumo", "mete", "fina", "rol", "loro", "secó", "misa", "tíos", "pida",
        "lavo", "eché", "rata", "raíz", "leve", "paja", "peón", "fuga", "ola", "oía", "mirá",
        "coro", "onda", "gané", "fiar", "pato", "cole", "nevó", "giró", "as", "leen", "caos",
        "ando", "pedo", "codo", "use", "casé", "mina", "picó", "lío", "voto", "alzó", "atún",
        "mona", "notó", "reto", "andá", "veis", "maté", "basa", "gala", "raya", "vean", "ateo",
        "fino", "pare", "pipa", "cojo", "dilo", "rió", "uses", "pisó", "subo", "ex", "besé",
        "coco", "ida", "metí", "eco", "búho", "jefa", "bajé", "tiza", "arca", "mola", "cuna",
        "vías", "hoyo", "pela", "guau", "ríen", "iris", "subí", "tubo", "oler", "vení", "puño",
        "boli", "beba", "usé", "guay", "sumo", "imán", "late", "rogó", "unió", "nudo", "fijo",
        "roba", "noté", "rabo", "suba", "verá", "visa", "fase", "soñó", "fume", "mago", "oiga",
        "crió", "mudo", "puré", "mero", "lema", "caca", "grúa", "ego", "oyen", "mazo", "case",
        "une", "caña", "huye", "ala", "faro", "lomo", "acné", "vaga", "abro", "cenó", "lavé",
        "pene", "pino", "topé", "paré", "uva", "dí", "robé", "alza", "juró", "asno", "dañó",
        "votó", "moño", "yate", "olía", "reza", "deba", "caía", "sede", "usos", "besa", "coja",
        "posó", "hacé", "nuez", "baje", "pomo", "gire", "ésos", "nata", "giro", "mojó", "fija",
        "mito", "maní", "amó", "uy", "mato", "nene", "topo", "eje", "curó", "maja", "baúl", "yoga",
        "uña", "ceno", "clic", "dada", "lodo", "reí", "ríes", "filo", "ramo", "dure", "mera",
        "pala", "vil", "euro", "cepo", "fijó", "mozo", "lean", "ató", "caes", "asma", "oral",
        "coño", "mama", "ja", "oís", "ora", "ví", "alá", "uní",
    ],
    scale_symbols: &[
        ("k", ["", ""]),
        ("K", ["", ""]),
        ("M", ["millón", "millones"]),
    ],
    mixed_fractions: [
        "medio",
        "un tercio",
        "dos tercios",
        "un cuarto",
        "tres cuartos",
    ],
    expressions: &[
        ("24/7", "veinticuatro siete"),
        ("50/50", "cincuenta-cincuenta"),
    ],
    times: "por",
    times_after: ["vez", "veces"],
    comparisons: [
        "menor que",
        "mayor que",
        "menor o igual que",
        "mayor o igual que",
        "distinto de",
    ],
    plus_minus: "más menos",
    score_words: &[
        "ganó",
        "gana",
        "ganan",
        "ganaron",
        "perdió",
        "pierde",
        "pierden",
        "perdieron",
        "venció",
        "vence",
        "victoria",
        "derrota",
        "empate",
        "empató",
        "marcador",
        "resultado",
        "goleó",
    ],
    score_verbs: &["ganó", "gana"],
    score_to: "a",
    ratio_words: &[
        "fertilizante",
        "npk",
        "proporción",
        "relación",
        "formato",
        "escala",
        "ratio",
    ],
    ratio_to: "a",
    of: "de",
    quarters: &["T"],
    quarter: ["trimestre", "de"],
    duration_words: &[
        "en", "tras", "durante", "duró", "dura", "tiempo", "récord", "corrió", "marca",
    ],
    durations_after: &["récord"],
    indefinite_articles: &["un", "una", "uno"],
    postcodes: &["#####"],
    postcode_words: &["código postal", "cp", "c.p"],
    id_words: &[
        "referencia",
        "ref",
        "id",
        "isbn",
        "expediente",
        "Pedido",
        "Cuenta",
        "Factura",
    ],
    number_words: &["n", "núm", "número"],
    code_words: &[
        "vuelo",
        "sala",
        "puerta",
        "asiento",
        "andén",
        "vía",
        "habitación",
        "terminal",
    ],
    list_words: &["o"],
    phone_words: &["tel", "teléfono", "tlf", "telf", "móvil", "fax", "llame"],
    link_words: ["arroba", "punto", "barra", "guion bajo", "guion"],
    hashtag: "hashtag",
    version: ["versión", "punto"],
    streets_before: &[
        ("C/", "calle"),
        ("c/", "calle"),
        ("Pza.", "plaza"),
        ("Ctra.", "carretera"),
    ],
    street_links: &["de", "del", "la", "las", "los"],
    ..BASIC
};

const FEMININE: [(&str, &str); 1] = [("gender", "feminine")];

/// Common feminine nouns, singular and plural: "una casa", "veintiuna personas".
const FEMININE_NOUNS: &[&str] = &[
    "casa",
    "casas",
    "persona",
    "personas",
    "vez",
    "veces",
    "hora",
    "horas",
    "semana",
    "semanas",
    "página",
    "páginas",
    "mujer",
    "mujeres",
    "niña",
    "niñas",
    "cosa",
    "cosas",
    "vida",
    "vidas",
    "forma",
    "formas",
    "parte",
    "partes",
    "palabra",
    "palabras",
    "noche",
    "noches",
    "ciudad",
    "ciudades",
    "calle",
    "calles",
    "pregunta",
    "preguntas",
    "respuesta",
    "respuestas",
    "razón",
    "razones",
    "línea",
    "líneas",
    "empresa",
    "empresas",
    "familia",
    "familias",
    "carta",
    "cartas",
    "botella",
    "botellas",
    "cuenta",
    "cuentas",
    "plaza",
    "plazas",
    "habitación",
    "habitaciones",
    "tonelada",
    "toneladas",
    "milla",
    "millas",
    "unidad",
    "unidades",
    "edición",
    "ediciones",
    "victoria",
    "victorias",
    "estrella",
    "estrellas",
    "letra",
    "letras",
    "canción",
    "canciones",
    "película",
    "películas",
    "hija",
    "hijas",
    "madre",
    "madres",
    "escuela",
    "escuelas",
    "clase",
    "clases",
    "especie",
    "especies",
    "opción",
    "opciones",
    "taza",
    "tazas",
    "cucharada",
    "cucharadas",
    "cucharadita",
    "cucharaditas",
    "libra",
    "libras",
    "onza",
    "onzas",
    "pulgada",
    "pulgadas",
    "yarda",
    "yardas",
];

/// Common masculine nouns: "un libro", "veintiún años".
const MASCULINE_NOUNS: &[&str] = &[
    "año",
    "años",
    "día",
    "días",
    "libro",
    "libros",
    "hombre",
    "hombres",
    "niño",
    "niños",
    "mes",
    "meses",
    "minuto",
    "minutos",
    "segundo",
    "segundos",
    "punto",
    "puntos",
    "voto",
    "votos",
    "hijo",
    "hijos",
    "kilo",
    "kilos",
    "siglo",
    "siglos",
    "paso",
    "pasos",
    "caso",
    "casos",
    "país",
    "países",
    "habitante",
    "habitantes",
    "muerto",
    "muertos",
    "herido",
    "heridos",
    "gol",
    "goles",
    "partido",
    "partidos",
    "equipo",
    "equipos",
    "coche",
    "coches",
    "peso",
    "pesos",
    "padre",
    "padres",
    "millón",
    "millones",
    "billón",
    "billones",
];

/// "uno" before a masculine noun: "un", "veintiún", "treinta y un".
fn apocope(number: &str) -> String {
    let n = replace_last_word(number, "uno", "un");
    match n.strip_suffix("veintiuno") {
        Some(head) => format!("{head}veintiún"),
        None => n,
    }
}

/// Kings, queens and popes whose single-letter numeral is read too ("Carlos V", "Alfonso X").
const REGNAL_NAMES: &[&str] = &[
    "Alfonso",
    "Carlos",
    "Felipe",
    "Fernando",
    "Enrique",
    "Juan",
    "Pedro",
    "Jaime",
    "Sancho",
    "Ramiro",
    "Luis",
    "Jorge",
    "Eduardo",
    "Guillermo",
    "Federico",
    "Ricardo",
    "Napoleón",
    "Pío",
    "León",
    "Gregorio",
    "Benedicto",
    "Clemente",
    "Urbano",
    "Pablo",
    "Inocencio",
    "Bonifacio",
    "Isabel",
    "Juana",
    "María",
    "Leonor",
    "Catalina",
    "Urraca",
    "Berenguela",
];

/// Queens: "Isabel segunda".
const FEMININE_NAMES: &[&str] = &[
    "Isabel",
    "Juana",
    "María",
    "Leonor",
    "Catalina",
    "Urraca",
    "Berenguela",
    "Cristina",
    "Victoria",
    "Ana",
];

/// A Roman numeral after a name: two letters or more, or one after a ruler's name; 39 at most.
/// `Some(feminine)` when it is regnal.
pub(crate) fn regnal_gender(
    value: u64,
    previous: &str,
    letters: usize,
    names: &[&str],
    feminine: &[&str],
) -> Option<bool> {
    let is_name = previous.chars().next().is_some_and(char::is_uppercase);
    let known = names.contains(&previous) || feminine.contains(&previous);
    if !is_name || value > 39 || (letters < 2 && !known) {
        return None;
    }
    Some(feminine.contains(&previous))
}

/// Whether `word`, in any case, is one of the names of rulers or queens.
pub(crate) fn is_regnal_name(word: &str, names: &[&str], feminine: &[&str]) -> bool {
    let word = word.to_lowercase();
    names
        .iter()
        .chain(feminine)
        .any(|name| name.to_lowercase() == word)
}

/// An amount with "0,50 €" read as cents alone and the minor unit named after the cents.
pub(crate) fn amount(
    lang: &(impl Language + ?Sized),
    currency: Currency,
    int: &str,
    cents: Option<&str>,
) -> Option<String> {
    let [one, many, minor_one, minor_many] = lang.data().currency(currency);
    if one.is_empty() {
        return None;
    }
    if let Some(fraction) = cents.filter(|c| c.len() != 2) {
        return Some(lang.amount_main(&lang.decimal(int, fraction)?, many));
    }
    let cents = cents.filter(|c| strip_zeros(c) != "0");
    let minor = |cents: &str| {
        if strip_zeros(cents) == "1" {
            minor_one
        } else {
            minor_many
        }
    };
    if let Some(cents) = cents
        && strip_zeros(int) == "0"
        && !minor_one.is_empty()
    {
        let number = lang.cardinal_before_noun(cents, false)?;
        return Some(format!("{number} {}", minor(cents)));
    }
    let unit = if strip_zeros(int) == "1" { one } else { many };
    let number = lang.cardinal_before_noun(int, lang.feminine_currency(currency))?;
    let main = lang.amount_main(&number, unit);
    let Some(cents) = cents else {
        return Some(main);
    };
    let spoken = lang.cardinal_before_noun(cents, false)?;
    Some(lang.amount_cents(&main, &spoken, minor(cents)))
}

impl Language for Spanish {
    fn data(&self) -> &'static Data {
        &DATA
    }

    /// "dos y medio", and before a feminine noun "dos y media tazas", "una y media horas".
    fn mixed_number(
        &self,
        whole: &str,
        index: usize,
        noun: Option<&str>,
        next: &str,
    ) -> Option<String> {
        if noun.is_some() {
            return None;
        }
        let feminine = FEMININE_NOUNS.contains(&next.to_lowercase().as_str());
        let (number, fraction) = match DATA.mixed_fractions[index] {
            "medio" if feminine => (self.cardinal_feminine(whole)?, "media"),
            fraction if feminine => (self.cardinal_feminine(whole)?, fraction),
            fraction => (self.cardinal(whole)?, fraction),
        };
        Some(format!("{number} y {fraction}"))
    }

    /// "primera de Juan", "segunda de Corintios", and "primero de Samuel", "segundo de Reyes".
    fn numbered_book(&self, number: u64, book: &str) -> Option<String> {
        let feminine = !starts_name(book, &["Samuel", "Reyes", "Crónicas"]);
        Some(format!(
            "{} de {book}",
            self.ordinal(&number.to_string(), feminine)?
        ))
    }

    fn is_regnal_name(&self, word: &str) -> bool {
        is_regnal_name(word, REGNAL_NAMES, FEMININE_NAMES)
    }

    fn cardinal_feminine(&self, digits: &str) -> Option<String> {
        n2words("es", FormKind::Cardinal, digits, &FEMININE)
    }

    /// "un euro", "veintiún dólares".
    fn cardinal_before_noun(&self, digits: &str, feminine: bool) -> Option<String> {
        if feminine {
            return self.cardinal_feminine(digits);
        }
        Some(apocope(&self.cardinal(digits)?))
    }

    fn ordinal(&self, digits: &str, feminine: bool) -> Option<String> {
        if strip_zeros(digits) == "0" {
            return None;
        }
        let options: &[(&str, &str)] = if feminine { &FEMININE } else { &[] };
        n2words("es", FormKind::Ordinal, digits, options)
    }

    fn ordinal_with_suffix(&self, digits: &str, suffix: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        match suffix {
            "er" if n == 1 => Some("primer".into()),
            "er" if n == 3 => Some("tercer".into()),
            "º" | ".º" => self.ordinal(digits, false),
            "ª" | ".ª" => self.ordinal(digits, true),
            ".er" if n == 1 => Some("primer".into()),
            ".er" if n == 3 => Some("tercer".into()),
            "°" if n == 1 => Some("primero".into()),
            _ => None,
        }
    }

    fn feminine_currency(&self, currency: Currency) -> bool {
        currency == Currency::Pound
    }

    /// "un millón de euros", "veintiún millones de dólares".
    fn amount_main(&self, number: &str, unit: &str) -> String {
        let large = ["millón", "millones", "billón", "billones"]
            .iter()
            .any(|w| number.ends_with(w));
        if large {
            let number = match number.rsplit_once(' ') {
                Some((head, scale)) if !head.contains(" coma ") => {
                    format!("{} {scale}", apocope(head))
                }
                _ => number.to_string(),
            };
            format!("{number} de {unit}")
        } else {
            format!("{number} {unit}")
        }
    }

    fn amount_cents(&self, main: &str, cents: &str, minor: &str) -> String {
        format!("{main} con {cents} {minor}").trim_end().to_string()
    }

    fn amount(&self, currency: Currency, int: &str, cents: Option<&str>) -> Option<String> {
        amount(self, currency, int, cents)
    }

    /// "un grado", "veintiún grados", but "dos coma uno grados".
    fn degrees(&self, spoken: &str, one: bool, unit: Option<&str>) -> Option<String> {
        let word = DATA.degrees[usize::from(!one)];
        let spoken = if spoken.contains(" coma ") {
            spoken.to_string()
        } else {
            apocope(spoken)
        };
        let unit = match unit {
            Some("C") => " Celsius",
            Some("F") => " Fahrenheit",
            _ => "",
        };
        Some(format!("{spoken} {word}{unit}"))
    }

    /// "doce y treinta", and "doce horas y treinta" for "12h30".
    fn time(&self, hours: u64, minutes: u64, hours_word: bool) -> Option<String> {
        let hour = self.cardinal_feminine(&hours.to_string())?;
        let hour = match (hours_word, hours >= 2 || hours == 0) {
            (true, true) => format!("{hour} horas"),
            (true, false) => format!("{hour} hora"),
            (false, _) => hour,
        };
        Some(match minutes {
            0 => hour,
            m => format!("{hour} y {}", self.cardinal(&m.to_string())?),
        })
    }

    fn date(&self, day: u64, month: u64, year: &str, _: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = self.cardinal(&day.to_string())?;
        Some(format!("{day} de {name} de {}", self.year(year)?))
    }

    fn month_year(&self, month: u64, year: &str) -> Option<String> {
        Some(format!(
            "{} de {}",
            self.month_name(month)?,
            self.year(year)?
        ))
    }

    /// "primer trimestre", "tercer trimestre".
    fn ordinal_before_noun(&self, digits: &str, _: &str, _: &str) -> Option<String> {
        let ordinal = self.ordinal(digits, false)?;
        let ordinal = replace_last_word(&ordinal, "primero", "primer");
        Some(replace_last_word(&ordinal, "tercero", "tercer"))
    }

    fn integer_before_word(&self, digits: &str, next: &str, _: &str) -> Option<String> {
        let next = next.to_lowercase();
        if digits.len() > 1 && digits.starts_with('0') {
            return None;
        }
        if FEMININE_NOUNS.contains(&next.as_str()) {
            return self.cardinal_feminine(digits);
        }
        if MASCULINE_NOUNS.contains(&next.as_str()) {
            return self.cardinal_before_noun(digits, false);
        }
        None
    }

    /// "Felipe segundo", "Isabel segunda", "Alfonso trece": ordinals up to ten.
    fn roman(&self, value: u64, previous: &str, letters: usize) -> Option<String> {
        if DATA
            .counting_nouns
            .contains(&previous.to_lowercase().as_str())
        {
            return self.cardinal(&value.to_string());
        }
        let feminine = regnal_gender(value, previous, letters, REGNAL_NAMES, FEMININE_NAMES)?;
        if value > 10 {
            self.cardinal(&value.to_string())
        } else {
            self.ordinal(&value.to_string(), feminine)
        }
    }
}
