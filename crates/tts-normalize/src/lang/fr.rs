//! French.

use crate::language::{
    BASIC, Currency, Data, Language, abbreviations, replace_last_word, strip_zeros,
};

pub(crate) struct French;

static DATA: Data = Data {
    n2words: "fr",
    basic: false,
    decimal: ',',
    groups: &[' ', '\u{a0}', '\u{202f}', '.'],
    point: "virgule",
    fraction_by_digit: false,
    minus: "moins",
    to: "à",
    percent: "pour cent",
    months: [
        "janvier",
        "février",
        "mars",
        "avril",
        "mai",
        "juin",
        "juillet",
        "août",
        "septembre",
        "octobre",
        "novembre",
        "décembre",
    ],
    first_of_month: "premier",
    time_words: &[
        "à", "a", "vers", "dès", "de", "jusqu", "avant", "après", "entre", "et", "ou", "depuis",
        "pour", "sur", "lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche",
    ],
    hours_word: true,
    ordinal_suffixes: &[
        "èmes", "emes", "ères", "ndes", "ᵉʳˢ", "ʳᵉˢ", "ème", "eme", "ère", "ers", "res", "nde",
        "nds", "ᵉʳ", "ʳᵉ", "ᵉˢ", "es", "er", "re", "nd", "de", "ᵉ", "e", "d",
    ],
    roman_suffixes: &["ᵉʳ", "ème", "ère", "er", "re", "ᵉ", "e"],
    counting_nouns: &[
        "chapitre",
        "tome",
        "acte",
        "livre",
        "partie",
        "volume",
        "titre",
        "article",
        "scène",
        "chant",
        "psaume",
        "section",
        "vol",
        "chap",
        "art",
        "an",
        "classe",
        "niveau",
        "épisode",
        "saison",
        "phase",
        "type",
        "fascicule",
        "leçon",
        "annexe",
    ],
    century: "siècle",
    abbreviations: abbreviations![
        "Mmes" => "Mesdames" Title, "Mme." => "Madame" Title, "Mme" => "Madame" Title,
        "Mlles" => "Mesdemoiselles" Title, "Mlle" => "Mademoiselle" Title,
        "MM." => "Messieurs" Title, "M. et Mme" => "Monsieur et Madame" Title,
        "M." => "Monsieur" Title, "Mgr" => "Monseigneur" Title,
        "Me" => "Maître" Title, "Dr." => "Docteur" Title, "Dr" => "Docteur" Title,
        "Pr." => "Professeur" Title, "Pr" => "Professeur" Title, "Ste." => "Sainte" Title,
        "Ste" => "Sainte" Title, "St." => "Saint" Title, "St" => "Saint" Title,
        "n°" => "numéro" Number, "N°" => "numéro" Number, "nº" => "numéro" Number,
        "Nº" => "numéro" Number, "pp." => "pages" Number, "p. ex." => "par exemple" Phrase,
        "p." => "page" Number, "t." => "tome" Number, "vol." => "volume" Number,
        "Vol." => "volume" Number, "chap." => "chapitre" Number, "Chap." => "chapitre" Number,
        "art." => "article" Number, "Art." => "article" Number, "fig." => "figure" Number,
        "Fig." => "figure" Number, "c.-à-d." => "c'est-à-dire" Phrase, "cf." => "confer" Phrase,
        "Cf." => "confer" Phrase, "N.B." => "nota bene" Phrase, "env." => "environ" Phrase,
        "Cie" => "Compagnie" Phrase, "av. J.-C." => "avant Jésus-Christ" PhraseEnd,
        "apr. J.-C." => "après Jésus-Christ" PhraseEnd,
        "ap. J.-C." => "après Jésus-Christ" PhraseEnd, "J.-C." => "Jésus-Christ" PhraseEnd,
        "etc." => "et cetera" PhraseEnd, "ibid." => "ibidem" PhraseEnd,
        "s.v.p." => "s'il vous plaît" PhraseEnd,
    ],
    currencies: [
        ["euro", "euros", "centime", "centimes"],
        ["dollar", "dollars", "cent", "cents"],
        ["livre", "livres", "penny", "pence"],
        ["franc CFA", "francs CFA", "", ""],
    ],
    degrees: ["degré", "degrés"],
    bare_degrees: true,
    units: [
        ["kilomètre par heure", "kilomètres par heure"],
        ["mètre par seconde", "mètres par seconde"],
        ["kilomètre carré", "kilomètres carrés"],
        ["mètre carré", "mètres carrés"],
        ["kilomètre", "kilomètres"],
        ["centimètre", "centimètres"],
        ["millimètre", "millimètres"],
        ["milligramme", "milligrammes"],
        ["millilitre", "millilitres"],
        ["kilogramme", "kilogrammes"],
        ["mètre", "mètres"],
        ["gramme", "grammes"],
        ["litre", "litres"],
    ],
    fractions: [
        "un demi",
        "un tiers",
        "deux tiers",
        "un quart",
        "trois quarts",
    ],
    and: "et",
    plus: "plus",
    equals: "égale",
    number_word: "numéro",
    about: "environ",
    section: ["paragraphe", "paragraphes"],
    phone_pairs: true,
    books: BIBLE_BOOKS,
    roman_words: &["vie", "vire"],
    elisions: &[
        "l", "d", "j", "m", "n", "s", "t", "c", "qu", "jusqu", "lorsqu", "puisqu", "quoiqu",
        "presqu",
    ],
    short_words: &[
        "de", "est", "je", "la", "le", "il", "ne", "un", "tu", "ce", "en", "une", "ai", "et", "qu",
        "du", "me", "ils", "se", "au", "on", "ça", "ont", "as", "si", "te", "sa", "ma", "été",
        "es", "où", "ici", "là", "va", "aux", "ou", "ta", "vu", "eu", "eau", "air", "ans", "eux",
        "ami", "dû", "ait", "pu", "ni", "ci", "oui", "âge", "lu", "œil", "bu", "né", "an", "art",
        "or", "âme", "oh", "ah", "aie", "eh", "su", "eut", "île", "ira", "uns", "âne", "œuf",
        "âgé", "nu", "hé", "arc", "agi", "élu", "ose", "ail", "eût", "eus", "ex", "mi", "ère",
        "osé", "uni", "ému", "ôté", "ouïe", "ha", "eue", "ôte", "aïe", "oie", "ève", "euh", "çà",
        "ouf", "usé", "ego", "mû",
    ],
    ..BASIC
};

/// Capitalized words that start a sentence rather than name someone: "Le XX" is not a king.
const NOT_NAMES: &[&str] = &[
    "le", "la", "les", "l", "un", "une", "des", "du", "de", "d", "au", "aux", "en", "et", "ou",
    "à", "dans", "par", "pour", "sur", "sous", "avec", "sans", "ce", "cet", "cette", "ces", "mon",
    "ma", "mes", "ton", "ta", "tes", "son", "sa", "ses", "notre", "nos", "votre", "vos", "leur",
    "leurs", "il", "elle", "on", "nous", "vous", "ils", "elles", "je", "tu", "qui", "que", "mais",
    "donc", "car", "ni", "si", "taille", "page", "pages", "voir",
];

/// Names after which a one-letter numeral is a regnal number: "Charles V", "Pie X".
const ONE_LETTER_REGNAL: &[&str] = &[
    "Alexandre",
    "Alphonse",
    "Benoît",
    "Boniface",
    "Charles",
    "Christian",
    "Clément",
    "Édouard",
    "Étienne",
    "Ferdinand",
    "Frédéric",
    "Grégoire",
    "Guillaume",
    "Gustave",
    "Henri",
    "Innocent",
    "Jean",
    "Léon",
    "Louis",
    "Paul",
    "Philippe",
    "Pie",
    "Sixte",
    "Urbain",
];

/// Feminine nouns often counted: "vingt et une personnes". Lowercase, singular and plural.
const FEMININE_NOUNS: &[&str] = &[
    "fois",
    "heure",
    "heures",
    "minute",
    "minutes",
    "seconde",
    "secondes",
    "semaine",
    "semaines",
    "année",
    "années",
    "journée",
    "journées",
    "nuit",
    "nuits",
    "soirée",
    "soirées",
    "personne",
    "personnes",
    "femme",
    "femmes",
    "fille",
    "filles",
    "sœur",
    "sœurs",
    "mère",
    "mères",
    "dame",
    "dames",
    "âme",
    "âmes",
    "vie",
    "vies",
    "page",
    "pages",
    "ligne",
    "lignes",
    "lettre",
    "lettres",
    "chose",
    "choses",
    "question",
    "questions",
    "réponse",
    "réponses",
    "raison",
    "raisons",
    "partie",
    "parties",
    "étape",
    "étapes",
    "place",
    "places",
    "voiture",
    "voitures",
    "maison",
    "maisons",
    "ville",
    "villes",
    "région",
    "régions",
    "nation",
    "nations",
    "tribu",
    "tribus",
    "église",
    "églises",
    "assemblée",
    "assemblées",
    "langue",
    "langues",
    "voix",
    "image",
    "images",
    "photo",
    "photos",
    "vidéo",
    "vidéos",
    "classe",
    "classes",
    "pièce",
    "pièces",
    "chambre",
    "chambres",
    "table",
    "tables",
    "tonne",
    "tonnes",
    "victime",
    "victimes",
    "espèce",
    "espèces",
    "étoile",
    "étoiles",
    "génération",
    "générations",
    "édition",
    "éditions",
    "unité",
    "unités",
    "vierge",
    "vierges",
    "coupe",
    "coupes",
    "trompette",
    "trompettes",
    "lampe",
    "lampes",
    "corne",
    "cornes",
    "brebis",
    "parabole",
    "paraboles",
    "chapelle",
    "chapelles",
    "prédication",
    "prédications",
    "bouteille",
    "bouteilles",
    "tasse",
    "tasses",
    "centaine",
    "centaines",
    "dizaine",
    "dizaines",
    "fleur",
    "fleurs",
    "épée",
    "épées",
    "porte",
    "portes",
    "colonne",
    "colonnes",
    "marche",
    "marches",
    "branche",
    "branches",
];

/// French names of the books of the Bible and their usual abbreviations, before "3.16".
const BIBLE_BOOKS: &[&str] = &[
    "Genèse",
    "Exode",
    "Lévitique",
    "Nombres",
    "Deutéronome",
    "Josué",
    "Juges",
    "Ruth",
    "Samuel",
    "Rois",
    "Chroniques",
    "Esdras",
    "Néhémie",
    "Esther",
    "Job",
    "Psaume",
    "Psaumes",
    "Proverbes",
    "Ecclésiaste",
    "Cantique",
    "Cantiques",
    "Ésaïe",
    "Esaïe",
    "Isaïe",
    "Jérémie",
    "Lamentations",
    "Ézéchiel",
    "Ezéchiel",
    "Daniel",
    "Osée",
    "Joël",
    "Amos",
    "Abdias",
    "Jonas",
    "Michée",
    "Nahum",
    "Habacuc",
    "Sophonie",
    "Aggée",
    "Zacharie",
    "Malachie",
    "Matthieu",
    "Marc",
    "Luc",
    "Jean",
    "Actes",
    "Romains",
    "Corinthiens",
    "Galates",
    "Éphésiens",
    "Ephésiens",
    "Philippiens",
    "Colossiens",
    "Thessaloniciens",
    "Timothée",
    "Tite",
    "Philémon",
    "Hébreux",
    "Jacques",
    "Pierre",
    "Jude",
    "Apocalypse",
    "Gn",
    "Ex",
    "Lv",
    "Nb",
    "Dt",
    "Jos",
    "Jg",
    "Rt",
    "Sm",
    "Rs",
    "Ch",
    "Esd",
    "Né",
    "Est",
    "Jb",
    "Ps",
    "Pr",
    "Ec",
    "Ct",
    "Es",
    "Is",
    "Jr",
    "Lm",
    "Ez",
    "Dn",
    "Os",
    "Jl",
    "Am",
    "Ab",
    "Jon",
    "Mi",
    "Na",
    "Ha",
    "So",
    "Ag",
    "Za",
    "Ml",
    "Mt",
    "Mc",
    "Lc",
    "Jn",
    "Ac",
    "Rm",
    "Co",
    "Ga",
    "Ep",
    "Ph",
    "Col",
    "Th",
    "Tm",
    "Tt",
    "Phm",
    "Hé",
    "He",
    "Jc",
    "Pi",
    "Jd",
    "Ap",
];

/// Whether `word` is a feminine noun that a number before it agrees with.
fn feminine_noun(word: &str) -> bool {
    FEMININE_NOUNS.contains(&word.to_lowercase().as_str())
}

/// Whether a spoken number is below two, after which French nouns stay singular ("1,5 mètre").
fn below_two(spoken: &str) -> bool {
    ["zéro", "un"]
        .iter()
        .any(|n| spoken == *n || spoken.starts_with(&format!("{n} virgule ")))
}

impl Language for French {
    fn data(&self) -> &'static Data {
        &DATA
    }

    /// An integer read before the word `next`: "vingt et une personnes", "une heure".
    fn integer_before_word(&self, digits: &str, next: &str, _: &str) -> Option<String> {
        if feminine_noun(next) && !(digits.len() > 1 && digits.starts_with('0')) {
            return self.cardinal_feminine(digits);
        }
        None
    }

    fn cardinal_feminine(&self, digits: &str) -> Option<String> {
        Some(replace_last_word(&self.cardinal(digits)?, "un", "une"))
    }

    fn ordinal(&self, digits: &str, feminine: bool) -> Option<String> {
        if feminine && strip_zeros(digits) == "1" {
            return Some("première".into());
        }
        if strip_zeros(digits) == "0" {
            return None;
        }
        self.spell(n2words::FormKind::Ordinal, digits)
    }

    /// "1er", "1re", "2nd", "2de", "3e", and their plurals "1ers", "2es".
    fn ordinal_with_suffix(&self, digits: &str, suffix: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        let (suffix, plural) = match suffix.strip_suffix(['s', 'ˢ']) {
            Some(single) => (single, "s"),
            None => (suffix, ""),
        };
        let word = match suffix {
            "er" | "ᵉʳ" if n == 1 => "premier".into(),
            "re" | "ère" | "ʳᵉ" if n == 1 => "première".into(),
            "nd" | "d" if n == 2 => "second".into(),
            "nde" | "de" if n == 2 => "seconde".into(),
            "e" | "ᵉ" | "ème" | "eme" if n > 1 => self.ordinal(digits, false)?,
            _ => return None,
        };
        Some(format!("{word}{plural}"))
    }

    fn feminine_currency(&self, currency: Currency) -> bool {
        currency == Currency::Pound
    }

    /// "un million d'euros", "deux milliards de dollars", "zéro euro".
    fn amount_main(&self, number: &str, unit: &str) -> String {
        let large = ["million", "millions", "milliard", "milliards"]
            .iter()
            .any(|w| number.ends_with(w));
        let unit = if number == "zéro" {
            DATA.currencies
                .iter()
                .find(|c| c[1] == unit)
                .map_or(unit, |c| c[0])
        } else {
            unit
        };
        match large {
            true if unit.starts_with(['a', 'e', 'i', 'o', 'u', 'é']) => {
                format!("{number} d'{unit}")
            }
            true => format!("{number} de {unit}"),
            false => format!("{number} {unit}"),
        }
    }

    /// "quarante-cinq euros cinquante", and "cinquante centimes" without euros.
    fn amount_cents(&self, main: &str, cents: &str, minor: &str) -> String {
        if main.starts_with("zéro ") && !minor.is_empty() {
            return format!("{cents} {minor}");
        }
        format!("{main} {cents}")
    }

    /// "un virgule cinq kilomètre", "deux kilomètres", "un million de mètres".
    fn unit(&self, unit: usize, int: &str, fraction: Option<&str>) -> Option<String> {
        let [one, many] = DATA.units[unit];
        let number = match fraction {
            Some(fraction) => self.decimal(int, fraction)?,
            None => self.cardinal(int)?,
        };
        let word = if below_two(&number) { one } else { many };
        Some(self.amount_main(&number, word))
    }

    /// "zéro degré", "un virgule cinq degré", "vingt degrés Celsius".
    fn degrees(&self, spoken: &str, _: bool, unit: Option<&str>) -> Option<String> {
        let word = DATA.degrees[usize::from(!below_two(spoken))];
        let unit = match unit {
            Some("C") => " Celsius",
            Some("F") => " Fahrenheit",
            _ => "",
        };
        Some(format!("{spoken} {word}{unit}"))
    }

    /// "douze heures trente", "une heure une", "vingt et une heures vingt et une".
    fn time(&self, hours: u64, minutes: u64, _: bool) -> Option<String> {
        let word = if hours >= 2 { "heures" } else { "heure" };
        let hour = self.cardinal_feminine(&hours.to_string())?;
        Some(match minutes {
            0 => format!("{hour} {word}"),
            m => format!("{hour} {word} {}", self.cardinal_feminine(&m.to_string())?),
        })
    }

    fn date(&self, day: u64, month: u64, year: &str, _: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = if day == 1 {
            "premier".into()
        } else {
            self.cardinal(&day.to_string())?
        };
        Some(format!("{day} {name} {}", self.year(year)?))
    }

    /// "chapitre trois", "Louis quatorze", "Charles cinq"; not "Le XX" or "Malcolm X".
    fn roman(&self, value: u64, previous: &str, letters: usize) -> Option<String> {
        let lower = previous.to_lowercase();
        if DATA.counting_nouns.contains(&lower.as_str()) {
            return self.cardinal(&value.to_string());
        }
        let is_name = previous.chars().next().is_some_and(char::is_uppercase)
            && !NOT_NAMES.contains(&lower.as_str());
        let one_letter = letters == 1 && matches!(value, 5 | 10);
        if !is_name
            || value > 39
            || (letters < 2 && !(one_letter && ONE_LETTER_REGNAL.contains(&previous)))
        {
            return None;
        }
        self.regnal(value)
    }

    /// "Louis quatorze", "François premier".
    fn regnal(&self, value: u64) -> Option<String> {
        if value == 1 {
            return Some("premier".into());
        }
        self.cardinal(&value.to_string())
    }
}
