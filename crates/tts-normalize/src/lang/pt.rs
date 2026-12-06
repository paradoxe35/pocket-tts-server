//! Portuguese, spelled the Brazilian way (`dezesseis`, `dezenove`).

use crate::lang::es::{amount, is_regnal_name, regnal_gender};
use crate::lang::it::feminine_ordinal;
use crate::language::{BASIC, Currency, Data, Language, abbreviations, strip_zeros};

pub(crate) struct Portuguese;

/// The books of the Bible, for "João 3:16".
const BIBLE_BOOKS: &[&str] = &[
    "Gênesis",
    "Génesis",
    "Êxodo",
    "Levítico",
    "Números",
    "Deuteronômio",
    "Deuteronómio",
    "Josué",
    "Juízes",
    "Rute",
    "Samuel",
    "Reis",
    "Crônicas",
    "Crónicas",
    "Esdras",
    "Neemias",
    "Ester",
    "Jó",
    "Salmo",
    "Salmos",
    "Provérbios",
    "Eclesiastes",
    "Cânticos",
    "Cantares",
    "Isaías",
    "Jeremias",
    "Lamentações",
    "Ezequiel",
    "Daniel",
    "Oseias",
    "Oséias",
    "Joel",
    "Amós",
    "Obadias",
    "Jonas",
    "Miqueias",
    "Miquéias",
    "Naum",
    "Habacuque",
    "Sofonias",
    "Ageu",
    "Zacarias",
    "Malaquias",
    "Mateus",
    "Marcos",
    "Lucas",
    "João",
    "Atos",
    "Actos",
    "Romanos",
    "Coríntios",
    "Gálatas",
    "Efésios",
    "Filipenses",
    "Colossenses",
    "Tessalonicenses",
    "Timóteo",
    "Tito",
    "Filemom",
    "Filémon",
    "Hebreus",
    "Tiago",
    "Pedro",
    "Judas",
    "Apocalipse",
];

static DATA: Data = Data {
    n2words: "pt-BR",
    basic: false,
    decimal: ',',
    groups: &['.', ' ', '\u{a0}', '\u{202f}'],
    point: "vírgula",
    fraction_by_digit: false,
    minus: "menos",
    to: "a",
    percent: "por cento",
    months: [
        "janeiro",
        "fevereiro",
        "março",
        "abril",
        "maio",
        "junho",
        "julho",
        "agosto",
        "setembro",
        "outubro",
        "novembro",
        "dezembro",
    ],
    first_of_month: "primeiro",
    time_words: &[
        "às", "as", "a", "das", "até", "desde", "pelas", "e", "ou", "entre", "segunda", "terça",
        "quarta", "quinta", "sexta", "sábado", "domingo",
    ],
    hours_word: true,
    ordinal_suffixes: &[".º", ".ª", "º", "ª", "°"],
    counting_nouns: &[
        "capítulo",
        "tomo",
        "parte",
        "livro",
        "ato",
        "volume",
        "título",
        "artigo",
        "salmo",
        "século",
        "fase",
        "tipo",
        "grupo",
        "classe",
        "nível",
        "anexo",
        "apêndice",
        "seção",
        "temporada",
        "episódio",
        "lição",
        "vol",
    ],
    abbreviations: abbreviations![
        "Srta." => "senhorita" Title, "Sra." => "senhora" Title, "Sr." => "senhor" Title,
        "Dra." => "doutora" Title, "Dr." => "doutor" Title, "Profa." => "professora" Title,
        "Prof." => "professor" Title, "Sta." => "santa" Title, "Sto." => "santo" Title,
        "Av." => "avenida" Phrase, "n.º" => "número" Number, "nº" => "número" Number,
        "Nº" => "número" Number, "N.º" => "número" Number, "págs." => "páginas" Number,
        "pág." => "página" Number, "art." => "artigo" Number, "cap." => "capítulo" Number,
        "vol." => "volume" Number, "p. ex." => "por exemplo" Phrase, "e/ou" => "e ou" Phrase,
        "a.C." => "antes de Cristo" PhraseEnd, "d.C." => "depois de Cristo" PhraseEnd,
        "a. C." => "antes de Cristo" PhraseEnd, "d. C." => "depois de Cristo" PhraseEnd,
        "etc." => "etcétera" PhraseEnd,
    ],
    currencies: [
        ["euro", "euros", "centavo", "centavos"],
        ["dólar", "dólares", "centavo", "centavos"],
        ["libra", "libras", "pêni", "pence"],
        ["franco CFA", "francos CFA", "", ""],
    ],
    scales: &[
        "mil",
        "milhão",
        "milhões",
        "bilhão",
        "bilhões",
        "trilhão",
        "trilhões",
    ],
    real: ["real", "reais", "centavo", "centavos"],
    degrees: ["grau", "graus"],
    units: [
        ["quilômetro por hora", "quilômetros por hora"],
        ["metro por segundo", "metros por segundo"],
        ["quilômetro quadrado", "quilômetros quadrados"],
        ["metro quadrado", "metros quadrados"],
        ["quilômetro", "quilômetros"],
        ["centímetro", "centímetros"],
        ["milímetro", "milímetros"],
        ["miligrama", "miligramas"],
        ["mililitro", "mililitros"],
        ["quilograma", "quilogramas"],
        ["metro", "metros"],
        ["grama", "gramas"],
        ["litro", "litros"],
    ],
    fractions: [
        "um meio",
        "um terço",
        "dois terços",
        "um quarto",
        "três quartos",
    ],
    and: "e",
    plus: "mais",
    equals: "igual a",
    number_word: "número",
    about: "cerca de",
    section: ["parágrafo", "parágrafos"],
    books: BIBLE_BOOKS,
    roman_words: &["vi"],
    short_words: &[
        "de", "eu", "um", "se", "uma", "em", "ele", "do", "os", "me", "da", "no", "ela", "as",
        "na", "ao", "te", "já", "há", "era", "ou", "ir", "só", "até", "lo", "lá", "às", "tu",
        "aos", "ano", "la", "vi", "dá", "vê", "vá", "si", "ali", "amo", "és", "aí", "dê", "pé",
        "ama", "ti", "ar", "ia", "irá", "uns", "avô", "uso", "li", "avó", "lê", "eis", "ei", "ido",
        "má", "cá", "ovo", "oh", "olá", "ah", "né", "ex", "ora", "oi", "use", "fé", "ave", "pó",
        "ato", "tá", "sê", "aço", "iam", "nu", "ame", "ai", "fã", "ira", "lã", "ida", "alô", "pá",
        "dó", "ás", "tô", "uva", "asa", "aja", "ego", "ide", "uau", "elo", "nó", "eco", "ala",
        "ias", "mi", "eh", "vó",
    ],
    ..BASIC
};

/// Kings, queens and popes whose single-letter numeral is read too ("Pedro I", "Carlos V").
const REGNAL_NAMES: &[&str] = &[
    "Pedro",
    "João",
    "Afonso",
    "Manuel",
    "Sebastião",
    "Dinis",
    "Fernando",
    "Duarte",
    "José",
    "Luís",
    "Carlos",
    "Filipe",
    "Henrique",
    "Jorge",
    "Eduardo",
    "Guilherme",
    "Frederico",
    "Ricardo",
    "Napoleão",
    "Pio",
    "Leão",
    "Gregório",
    "Bento",
    "Clemente",
    "Urbano",
    "Paulo",
    "Inocêncio",
];

/// Queens: "Maria primeira", "Elizabeth segunda".
const FEMININE_NAMES: &[&str] = &[
    "Maria",
    "Isabel",
    "Elizabeth",
    "Leonor",
    "Beatriz",
    "Teresa",
    "Vitória",
    "Catarina",
    "Joana",
];

/// Common feminine nouns, singular and plural: "uma casa", "duzentas pessoas".
const FEMININE_NOUNS: &[&str] = &[
    "casa",
    "casas",
    "pessoa",
    "pessoas",
    "vez",
    "vezes",
    "hora",
    "horas",
    "semana",
    "semanas",
    "página",
    "páginas",
    "mulher",
    "mulheres",
    "coisa",
    "coisas",
    "vida",
    "vidas",
    "forma",
    "formas",
    "parte",
    "partes",
    "palavra",
    "palavras",
    "noite",
    "noites",
    "cidade",
    "cidades",
    "rua",
    "ruas",
    "questão",
    "questões",
    "pergunta",
    "perguntas",
    "resposta",
    "respostas",
    "razão",
    "razões",
    "linha",
    "linhas",
    "empresa",
    "empresas",
    "família",
    "famílias",
    "carta",
    "cartas",
    "garrafa",
    "garrafas",
    "conta",
    "contas",
    "criança",
    "crianças",
    "menina",
    "meninas",
    "milha",
    "milhas",
    "tonelada",
    "toneladas",
    "unidade",
    "unidades",
    "edição",
    "edições",
    "vitória",
    "vitórias",
    "estrela",
    "estrelas",
    "letra",
    "letras",
    "canção",
    "canções",
    "aula",
    "aulas",
    "escola",
    "escolas",
    "mãe",
    "mães",
    "filha",
    "filhas",
    "opção",
    "opções",
    "vaga",
    "vagas",
    "semana",
    "semanas",
];

impl Language for Portuguese {
    fn data(&self) -> &'static Data {
        &DATA
    }

    fn is_regnal_name(&self, word: &str) -> bool {
        is_regnal_name(word, REGNAL_NAMES, FEMININE_NAMES)
    }

    /// "uma", "duas", "duzentas", "vinte e uma mil", but "um milhão".
    fn cardinal_feminine(&self, digits: &str) -> Option<String> {
        let masculine = self.cardinal(digits)?;
        let mut feminine = true;
        let mut words: Vec<String> = Vec::new();
        for word in masculine.split(' ').rev() {
            if word.starts_with("milh") || word.starts_with("bilh") || word.starts_with("trilh") {
                feminine = false;
            }
            words.push(match word {
                "um" if feminine => "uma".into(),
                "dois" if feminine => "duas".into(),
                w if feminine && w.ends_with("entos") => format!("{}as", &w[..w.len() - 2]),
                w => w.into(),
            });
        }
        words.reverse();
        Some(words.join(" "))
    }

    fn ordinal(&self, digits: &str, feminine: bool) -> Option<String> {
        if strip_zeros(digits) == "0" {
            return None;
        }
        let masculine = self.spell(n2words::FormKind::Ordinal, digits)?;
        Some(if feminine {
            feminine_ordinal(&masculine)
        } else {
            masculine
        })
    }

    fn ordinal_with_suffix(&self, digits: &str, suffix: &str) -> Option<String> {
        match suffix {
            "º" | ".º" => self.ordinal(digits, false),
            "ª" | ".ª" => self.ordinal(digits, true),
            "°" if strip_zeros(digits) == "1" => Some("primeiro".into()),
            _ => None,
        }
    }

    fn feminine_currency(&self, currency: Currency) -> bool {
        currency == Currency::Pound
    }

    /// "um milhão de reais".
    fn amount_main(&self, number: &str, unit: &str) -> String {
        let large = [
            "milhão",
            "milhões",
            "bilhão",
            "bilhões",
            "trilhão",
            "trilhões",
        ]
        .iter()
        .any(|w| number.ends_with(w));
        if large {
            format!("{number} de {unit}")
        } else {
            format!("{number} {unit}")
        }
    }

    fn amount_cents(&self, main: &str, cents: &str, minor: &str) -> String {
        format!("{main} e {cents} {minor}").trim_end().to_string()
    }

    fn amount(&self, currency: Currency, int: &str, cents: Option<&str>) -> Option<String> {
        amount(self, currency, int, cents)
    }

    /// "doze e trinta", "doze horas e trinta" for "12h30", and "zero hora" at midnight.
    fn time(&self, hours: u64, minutes: u64, hours_word: bool) -> Option<String> {
        let hour = self.cardinal_feminine(&hours.to_string())?;
        let hour = match (hours_word || hours == 0, hours >= 2) {
            (true, true) => format!("{hour} horas"),
            (true, false) => format!("{hour} hora"),
            (false, _) => hour,
        };
        Some(match minutes {
            0 => hour,
            m => format!("{hour} e {}", self.cardinal(&m.to_string())?),
        })
    }

    fn date(&self, day: u64, month: u64, year: &str, _: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = if day == 1 {
            "primeiro".into()
        } else {
            self.cardinal(&day.to_string())?
        };
        Some(format!("{day} de {name} de {}", self.year(year)?))
    }

    /// "uma casa", "duas pessoas", and "primeiro de janeiro" in Brazil.
    fn integer_before_word(&self, digits: &str, next: &str, after: &str) -> Option<String> {
        if digits == "1" && next == "de" && self.month(after).is_some() {
            return Some("primeiro".into());
        }
        if digits.len() > 1 && digits.starts_with('0') {
            return None;
        }
        if FEMININE_NOUNS.contains(&next.to_lowercase().as_str()) {
            return self.cardinal_feminine(digits);
        }
        None
    }

    /// "Dom Pedro segundo", "Maria primeira", "Luís quatorze": ordinals up to ten.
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
