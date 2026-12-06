//! Spanish.

use crate::language::{
    BASIC, Currency, Data, Language, abbreviations, n2words, replace_last_word, strip_zeros,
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
        "Srta." => "señorita" Title, "Sra." => "señora" Title, "Sr." => "señor" Title,
        "Dra." => "doctora" Title, "Dr." => "doctor" Title, "Dña." => "doña" Title,
        "Dª" => "doña" Title, "Sta." => "santa" Title,
        "Sto." => "santo" Title, "Uds." => "ustedes" Phrase, "Ud." => "usted" Phrase,
        "Avda." => "avenida" Phrase, "núm." => "número" Number, "n.º" => "número" Number,
        "nº" => "número" Number, "págs." => "páginas" Number, "pág." => "página" Number,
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
    units: [
        ["kilómetro por hora", "kilómetros por hora"],
        ["metro por segundo", "metros por segundo"],
        ["kilómetro cuadrado", "kilómetros cuadrados"],
        ["metro cuadrado", "metros cuadrados"],
        ["kilómetro", "kilómetros"],
        ["centímetro", "centímetros"],
        ["milímetro", "milímetros"],
        ["miligramo", "miligramos"],
        ["mililitro", "mililitros"],
        ["kilogramo", "kilogramos"],
        ["metro", "metros"],
        ["gramo", "gramos"],
        ["litro", "litros"],
    ],
    fractions: [
        "un medio",
        "un tercio",
        "dos tercios",
        "un cuarto",
        "tres cuartos",
    ],
    and: "y",
    plus: "más",
    equals: "igual a",
    number_word: "número",
    about: "aproximadamente",
    section: ["párrafo", "párrafos"],
    books: BIBLE_BOOKS,
    roman_words: &["vi"],
    short_words: &[
        "de", "la", "el", "no", "en", "es", "un", "se", "me", "una", "lo", "su", "mi", "él", "te",
        "al", "le", "si", "yo", "tu", "ha", "eso", "ya", "era", "he", "ese", "ir", "sé", "va",
        "esa", "tú", "así", "ni", "mí", "uno", "sí", "ti", "año", "os", "aún", "ahí", "da", "vi",
        "ve", "ido", "iba", "té", "di", "amo", "oír", "ama", "acá", "oro", "uso", "iré", "ojo",
        "oh", "oí", "irá", "dé", "oye", "oso", "fe", "oyó", "aun", "eh", "ése", "ah", "ajo", "ay",
        "ira", "ave", "ésa", "usó", "ola", "oía", "ex", "ida", "eco", "usé", "ego", "une", "ala",
        "uva", "dí", "amó", "uy", "eje", "uña", "ató", "ja", "oís", "ora", "ví", "alá", "uní",
    ],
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

    fn time(&self, hours: u64, minutes: u64, _: bool) -> Option<String> {
        let hour = self.cardinal_feminine(&hours.to_string())?;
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
