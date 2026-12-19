//! Italian.

use crate::lang::es::{amount, is_regnal_name, regnal_gender};
use crate::language::{
    BASIC, Currency, Data, Language, abbreviations, replace_last_word, starts_name, strip_zeros,
};

pub(crate) struct Italian;

/// The books of the Bible, for "Giovanni 3:16".
const BIBLE_BOOKS: &[&str] = &[
    "Genesi",
    "Esodo",
    "Levitico",
    "Numeri",
    "Deuteronomio",
    "Giosuè",
    "Giudici",
    "Rut",
    "Samuele",
    "Re",
    "Cronache",
    "Esdra",
    "Neemia",
    "Ester",
    "Giobbe",
    "Salmo",
    "Salmi",
    "Proverbi",
    "Ecclesiaste",
    "Qoèlet",
    "Cantico",
    "Isaia",
    "Geremia",
    "Lamentazioni",
    "Ezechiele",
    "Daniele",
    "Osea",
    "Gioele",
    "Amos",
    "Abdia",
    "Giona",
    "Michea",
    "Naum",
    "Abacuc",
    "Sofonia",
    "Aggeo",
    "Zaccaria",
    "Malachia",
    "Matteo",
    "Marco",
    "Luca",
    "Giovanni",
    "Atti",
    "Romani",
    "Corinzi",
    "Galati",
    "Efesini",
    "Filippesi",
    "Colossesi",
    "Tessalonicesi",
    "Timoteo",
    "Tito",
    "Filemone",
    "Ebrei",
    "Giacomo",
    "Pietro",
    "Giuda",
    "Apocalisse",
];

/// Their usual abbreviations and the names read for them, for "Gv 3:16".
const BOOK_ABBREVIATIONS: &[(&str, &str)] = &[
    ("Gn", "Genesi"),
    ("Es", "Esodo"),
    ("Lv", "Levitico"),
    ("Nm", "Numeri"),
    ("Dt", "Deuteronomio"),
    ("Gs", "Giosuè"),
    ("Gdc", "Giudici"),
    ("Rt", "Rut"),
    ("Sam", "Samuele"),
    ("Cr", "Cronache"),
    ("Esd", "Esdra"),
    ("Ne", "Neemia"),
    ("Est", "Ester"),
    ("Gb", "Giobbe"),
    ("Sal", "Salmo"),
    ("Pr", "Proverbi"),
    ("Qo", "Qoèlet"),
    ("Ct", "Cantico"),
    ("Is", "Isaia"),
    ("Ger", "Geremia"),
    ("Lam", "Lamentazioni"),
    ("Ez", "Ezechiele"),
    ("Dn", "Daniele"),
    ("Os", "Osea"),
    ("Gl", "Gioele"),
    ("Am", "Amos"),
    ("Abd", "Abdia"),
    ("Na", "Naum"),
    ("Ab", "Abacuc"),
    ("Sof", "Sofonia"),
    ("Ag", "Aggeo"),
    ("Zc", "Zaccaria"),
    ("Ml", "Malachia"),
    ("Mt", "Matteo"),
    ("Mc", "Marco"),
    ("Lc", "Luca"),
    ("Gv", "Giovanni"),
    ("At", "Atti"),
    ("Rm", "Romani"),
    ("Cor", "Corinzi"),
    ("Gal", "Galati"),
    ("Ef", "Efesini"),
    ("Fil", "Filippesi"),
    ("Col", "Colossesi"),
    ("Ts", "Tessalonicesi"),
    ("Tm", "Timoteo"),
    ("Tt", "Tito"),
    ("Fm", "Filemone"),
    ("Eb", "Ebrei"),
    ("Gc", "Giacomo"),
    ("Pt", "Pietro"),
    ("Gd", "Giuda"),
    ("Ap", "Apocalisse"),
];

static DATA: Data = Data {
    n2words: "it",
    basic: false,
    decimal: ',',
    groups: &['.', ' ', '\u{a0}', '\u{202f}'],
    point: "virgola",
    fraction_by_digit: false,
    minus: "meno",
    to: "a",
    percent: "per cento",
    months: [
        "gennaio",
        "febbraio",
        "marzo",
        "aprile",
        "maggio",
        "giugno",
        "luglio",
        "agosto",
        "settembre",
        "ottobre",
        "novembre",
        "dicembre",
    ],
    short_months: &[
        ("gen", "gennaio"),
        ("feb", "febbraio"),
        ("mar", "marzo"),
        ("apr", "aprile"),
        ("mag", "maggio"),
        ("giu", "giugno"),
        ("lug", "luglio"),
        ("ago", "agosto"),
        ("set", "settembre"),
        ("ott", "ottobre"),
        ("nov", "novembre"),
        ("dic", "dicembre"),
    ],
    short_weekdays: &[
        ("lun", "lunedì"),
        ("mar", "martedì"),
        ("mer", "mercoledì"),
        ("gio", "giovedì"),
        ("ven", "venerdì"),
        ("sab", "sabato"),
        ("dom", "domenica"),
    ],
    short_month_words: &["set", "mar"],
    first_of_month: "primo",
    time_words: &[
        "alle",
        "all",
        "le",
        "dalle",
        "verso",
        "fino",
        "entro",
        "l",
        "e",
        "o",
        "tra",
        "fra",
        "ore",
        "lunedì",
        "martedì",
        "mercoledì",
        "giovedì",
        "venerdì",
        "sabato",
        "domenica",
    ],
    ordinal_suffixes: &["º", "ª", "°"],
    counting_nouns: &[
        "capitolo", "tomo", "parte", "libro", "atto", "volume", "titolo", "articolo", "salmo",
        "canto", "fase", "tipo", "gruppo", "classe", "livello", "allegato", "sezione", "stagione",
        "episodio", "lezione", "vol",
    ],
    century: "secolo",
    abbreviations: abbreviations![
        "Tel." => "Telefono" Phrase, "tel." => "telefono" Phrase,
        "Sig.ra" => "signora" Title, "Sig.na" => "signorina" Title, "Sig.ri" => "signori" Title,
        "Sig." => "signor" Title, "Dott.ssa" => "dottoressa" Title, "Dott." => "dottor" Title,
        "Dr." => "dottor" Title, "Prof.ssa" => "professoressa" Title,
        "Prof." => "professor" Title, "Ing." => "ingegner" Title, "Avv." => "avvocato" Title,
        "Arch." => "architetto" Title, "Egr." => "egregio" Title, "S." => "San" Title,
        "n." => "numero" Number, "nr." => "numero" Number, "pagg." => "pagine" Number,
        "pag." => "pagina" Number, "art." => "articolo" Number, "cap." => "capitolo" Number,
        "vol." => "volume" Number, "p. es." => "per esempio" Phrase, "e/o" => "e o" Phrase,
        "a.C." => "avanti Cristo" PhraseEnd, "d.C." => "dopo Cristo" PhraseEnd,
        "a. C." => "avanti Cristo" PhraseEnd, "d. C." => "dopo Cristo" PhraseEnd,
        "ecc." => "eccetera" PhraseEnd,
    ],
    currencies: [
        ["euro", "euro", "centesimo", "centesimi"],
        ["dollaro", "dollari", "centesimo", "centesimi"],
        ["sterlina", "sterline", "penny", "pence"],
        ["franco CFA", "franchi CFA", "", ""],
    ],
    scales: &["mila", "milione", "milioni", "miliardo", "miliardi"],
    degrees: ["grado", "gradi"],
    units: &[
        ("km/h", ["chilometro all'ora", "chilometri all'ora"]),
        ("m/s", ["metro al secondo", "metri al secondo"]),
        ("km²", ["chilometro quadrato", "chilometri quadrati"]),
        ("m²", ["metro quadrato", "metri quadrati"]),
        ("km", ["chilometro", "chilometri"]),
        ("cm", ["centimetro", "centimetri"]),
        ("mm", ["millimetro", "millimetri"]),
        ("mg", ["milligrammo", "milligrammi"]),
        ("ml", ["millilitro", "millilitri"]),
        ("kg", ["chilogrammo", "chilogrammi"]),
        ("m", ["metro", "metri"]),
        ("g", ["grammo", "grammi"]),
        ("l", ["litro", "litri"]),
        ("cl", ["centilitro", "centilitri"]),
        ("dl", ["decilitro", "decilitri"]),
        ("h", ["ora", "ore"]),
        ("min", ["minuto", "minuti"]),
        ("s", ["secondo", "secondi"]),
        ("sec", ["secondo", "secondi"]),
        ("ms", ["millisecondo", "millisecondi"]),
        ("KB", ["kilobyte", "kilobyte"]),
        ("kB", ["kilobyte", "kilobyte"]),
        ("MB", ["megabyte", "megabyte"]),
        ("GB", ["gigabyte", "gigabyte"]),
        ("TB", ["terabyte", "terabyte"]),
        ("MHz", ["megahertz", "megahertz"]),
        ("GHz", ["gigahertz", "gigahertz"]),
    ],
    abbreviated_units: &["min", "sec"],
    fractions: [
        "un mezzo",
        "un terzo",
        "due terzi",
        "un quarto",
        "tre quarti",
    ],
    duration_and: true,
    and: "e",
    plus: "più",
    equals: "uguale a",
    number_word: "numero",
    about: "circa",
    section: ["paragrafo", "paragrafi"],
    books: BIBLE_BOOKS,
    book_abbreviations: BOOK_ABBREVIATIONS,
    book_first_names: &["Sal", "Sam"],
    one_chapter_books: &["Giovanni"],
    numbered_books: &[
        ("Samuele", 2),
        ("Re", 2),
        ("Cronache", 2),
        ("Corinzi", 2),
        ("Tessalonicesi", 2),
        ("Timoteo", 2),
        ("Pietro", 2),
        ("Giovanni", 3),
    ],
    time_markers: &[
        "ore",
        "ora",
        "di mattina",
        "del mattino",
        "del pomeriggio",
        "di sera",
        "di notte",
    ],
    roman_words: &["vi"],
    elisions: &[
        "l", "d", "c", "m", "t", "s", "v", "n", "un", "dell", "dall", "nell", "sull", "all",
        "coll", "quell", "quest", "bell", "sant",
    ],
    short_words: &[
        "non", "di", "che", "in", "la", "il", "un", "ha", "per", "sono", "le", "una", "io", "mi",
        "ho", "con", "si", "lei", "da", "lo", "lui", "era", "del", "più", "loro", "fare", "ci",
        "suo", "cosa", "come", "mio", "al", "hai", "sua", "gli", "vero", "ti", "mai", "mia", "me",
        "sei", "sta", "dove", "va", "noi", "voi", "se", "casa", "tu", "vai", "vado", "alla",
        "così", "dei", "qui", "nel", "ma", "ora", "chi", "sia", "vi", "solo", "può", "ne", "ad",
        "oggi", "bene", "te", "fa", "sto", "po", "suoi", "so", "tuo", "due", "tua", "ogni", "già",
        "su", "uno", "li", "sa", "ero", "vita", "deve", "quel", "devo", "dice", "anni", "sue",
        "sul", "sarà", "ieri", "tre", "dal", "dire", "alle", "cose", "vuoi", "qua", "cane", "cui",
        "miei", "lì", "ciò", "dopo", "male", "uomo", "stai", "puoi", "dato", "anno", "tuoi", "tra",
        "ai", "qual", "amo", "devi", "modo", "cibo", "sola", "tue", "nome", "sai", "auto", "no",
        "sera", "odio", "vino", "fu", "idea", "però", "film", "mie", "aver", "fino", "via", "cani",
        "buon", "case", "fine", "nei", "fece", "pane", "meno", "mano", "dai", "cena", "tè", "ecco",
        "sarò", "vive", "foto", "ama", "dica", "fai", "basi", "bere", "fra", "mese", "poi", "vedo",
        "sole", "tipo", "farà", "nord", "là", "ce", "mani", "dare", "poco", "caso", "andò", "sì",
        "ore", "fame", "eri", "allo", "Dio", "farò", "ed", "alto", "fate", "vada", "stia", "vivo",
        "riso", "mare", "uova", "dia", "età", "dite", "voce", "mele", "vede", "agli", "mela",
        "giro", "zio", "zoo", "luce", "arte", "alta", "odia", "bel", "sé", "vera", "zii", "zie",
        "aria", "soli", "beve", "pure", "neve", "capo", "cura", "col", "blu", "né", "nero", "mesi",
        "quei", "sui", "golf", "bici", "far", "vidi", "dirò", "pace", "avrà", "gran", "dico",
        "sale", "peso", "dà", "lago", "mise", "ben", "idee", "dici", "papà", "vide", "taxi", "giù",
        "ve", "luna", "morì", "biro", "roba", "naso", "tale", "paio", "vale", "nave", "guai",
        "metà", "re", "uso", "mal", "sito", "vedi", "darò", "oro", "ami", "otto", "feci", "pena",
        "bevo", "zia", "dura", "oh", "son", "temo", "rosa", "duro", "beh", "data", "uovo", "muro",
        "pare", "avrò", "date", "dirà", "buio", "sete", "base", "nata", "volo", "aprì", "dati",
        "bar", "sii", "zona", "nove", "vuol", "reso", "vivi", "olio", "fede", "ehi", "paga", "do",
        "ebbe", "nomi", "ex", "sala", "voti", "odi", "ciao", "fila", "moda", "dito", "bevi",
        "dita", "tipi", "fumo", "viso", "finì", "viva", "orso", "nera", "erba", "voto", "rubò",
        "armi", "pepe", "nota", "yen", "eroe", "caro", "fida", "bebè", "egli", "luci", "lupo",
        "modi", "aula", "fin", "euro", "imam", "topo", "uscì", "bei", "mica", "alzò", "apra",
        "apre", "gola", "alti", "rose", "vaso", "lato", "esce", "apri", "lava", "coda", "jazz",
        "sud", "usi", "fui", "Papa", "darà", "alza", "atto", "club", "gas", "sano", "vari", "fido",
        "ah", "moto", "voci", "cima", "gara", "blog", "culo", "alba", "tirò", "cara", "lavo",
        "sodo", "tema", "Gesù", "vite", "noto", "arma", "esci", "nudo", "area", "rana", "pesa",
        "esso", "seri", "neri", "rese", "coi", "yoga", "agio", "casi", "esco", "poca", "zero",
        "essa", "ride", "rock", "essi", "cade", "vent", "crea", "gira", "veri", "pony", "vere",
        "ali", "negò", "coma", "fidi", "pelo", "chef", "pur", "rete", "veda", "buco", "fuma", "eh",
        "ebbi", "uva", "pura", "gay", "topi", "pagò", "resa", "tesi", "menù", "alzi", "filo",
        "orsi", "lavò", "pera", "nuda", "beva", "tira", "lavi", "alte", "tiro", "nati", "lupi",
        "pro", "atti", "usò", "pari", "vola", "dono", "alzo", "fase", "tali", "onde", "salì",
        "buca", "beni", "aree", "rise", "raro", "gita", "riva", "sana", "tono", "teme", "lana",
        "esse", "pago", "creò", "han", "purè", "giri", "navi", "puro", "spia", "mira", "judo",
        "ape", "baci", "cari", "cure", "noci", "semi", "noce", "nere", "nega", "rami", "cibi",
        "ramo", "vota", "reti", "dava", "sede", "nudi", "pulì", "seta", "esca", "seno", "nido",
        "pere", "capì", "sci", "fax", "zone", "orlo", "abbi", "coro", "arco", "fuga", "notò",
        "siti", "eroi", "ceco", "dama", "vini", "ossa", "durò", "note", "onda", "diga", "misi",
        "noia", "mito", "mago", "duri", "muri", "fumi", "caos", "urlò", "teso", "amor", "urla",
        "pesi", "rara", "ferì", "mali", "gufo", "kiwi", "voli", "oboe", "cavo", "vela", "dir",
        "mari", "ruba", "taci", "osso", "nude", "equo", "tofu", "temi", "apro", "vizi", "tram",
        "figo", "peli", "snob", "tubo", "rane", "dure", "bus", "anti", "sugo", "arti", "tour",
        "soia", "geni", "pene", "paia", "vago", "tela", "asma", "buia", "gol", "capi", "fini",
        "noti", "oca", "girò", "toro", "resi", "tiri", "cioè", "lati", "fama", "inno", "sali",
        "molo", "sani", "ceno", "asso", "nate", "dar", "riga", "dona", "tifo", "cavi", "urlo",
        "jet", "pipì", "mura", "meme", "osi", "unì", "meta", "vene", "ridi", "osa", "tesa", "rap",
        "ira", "fico", "sin", "vie", "basa", "anzi", "pile", "rum", "pala", "tal", "rari", "ateo",
        "pone", "orto", "pipa", "muta", "vaga", "rido", "elfi", "muto", "ago", "oso", "mulo",
        "rado", "leva", "ozio", "sere", "calo", "arie", "orzo", "fuso", "eco", "dì", "alt", "dò",
        "ala", "be", "c'è", "dov'è", "cos'è", "c'era", "com'è", "n'è",
    ],
    acronyms: &["ai", "ce"],
    scale_symbols: &[
        ("k", ["", ""]),
        ("K", ["", ""]),
        ("M", ["milione", "milioni"]),
        ("mln", ["milione", "milioni"]),
        ("Mln", ["milione", "milioni"]),
        ("mld", ["miliardo", "miliardi"]),
        ("Mld", ["miliardo", "miliardi"]),
    ],
    mixed_fractions: ["mezzo", "un terzo", "due terzi", "un quarto", "tre quarti"],
    expressions: &[
        ("24/7", "ventiquattro su sette"),
        ("50/50", "cinquanta e cinquanta"),
    ],
    times: "per",
    times_after: ["volta", "volte"],
    comparisons: [
        "minore di",
        "maggiore di",
        "minore o uguale a",
        "maggiore o uguale a",
        "diverso da",
    ],
    plus_minus: "più o meno",
    score_words: &[
        "vinto",
        "vince",
        "vincono",
        "vinse",
        "perso",
        "perde",
        "perdono",
        "perse",
        "battuto",
        "batte",
        "vittoria",
        "sconfitta",
        "pareggio",
        "risultato",
        "punteggio",
    ],
    score_verbs: &["vinto", "vince"],
    score_to: "a",
    ratio_words: &[
        "concime",
        "npk",
        "rapporto",
        "proporzione",
        "formato",
        "scala",
    ],
    ratio_to: "a",
    of: "di",
    quarters: &["T", "Q"],
    quarter: ["trimestre", ""],
    duration_words: &[
        "in", "dopo", "durata", "tempo", "durò", "dura", "record", "corso",
    ],
    durations_after: &["record"],
    indefinite_articles: &["un", "uno", "una"],
    postcodes: &["#####"],
    postcode_words: &["cap"],
    id_words: &[
        "ordine",
        "riferimento",
        "rif",
        "id",
        "isbn",
        "Conto",
        "Fattura",
        "Pratica",
    ],
    number_words: &["n", "nr", "numero"],
    code_words: &[
        "volo", "sala", "aula", "gate", "posto", "binario", "camera", "terminal",
    ],
    list_words: &["o", "oppure"],
    phone_words: &["tel", "telefono", "cellulare", "cell", "fax", "chiamate"],
    link_words: ["chiocciola", "punto", "barra", "trattino basso", "trattino"],
    hashtag: "hashtag",
    version: ["versione", "punto"],
    streets_before: &[
        ("V.le", "viale"),
        ("P.zza", "piazza"),
        ("P.za", "piazza"),
        ("P.le", "piazzale"),
        ("C.so", "corso"),
    ],
    street_links: &[
        "di", "del", "della", "dello", "dei", "degli", "delle", "dell", "san", "santa",
    ],
    ..BASIC
};

/// "primo" → "prima", "ventunesimo" → "ventunesima".
pub(crate) fn feminine_ordinal(masculine: &str) -> String {
    masculine
        .split(' ')
        .map(|w| match w.strip_suffix('o') {
            Some(stem) => format!("{stem}a"),
            None => w.to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Kings, queens and popes whose single-letter numeral is read too ("Carlo V", "Leone X").
const REGNAL_NAMES: &[&str] = &[
    "Luigi",
    "Carlo",
    "Enrico",
    "Federico",
    "Filippo",
    "Vittorio",
    "Emanuele",
    "Umberto",
    "Pio",
    "Leone",
    "Gregorio",
    "Benedetto",
    "Clemente",
    "Giovanni",
    "Paolo",
    "Innocenzo",
    "Bonifacio",
    "Urbano",
    "Alessandro",
    "Sisto",
    "Giulio",
    "Pietro",
    "Ferdinando",
    "Francesco",
    "Giorgio",
    "Edoardo",
    "Guglielmo",
    "Napoleone",
    "Riccardo",
    "Ottone",
    "Berengario",
];

/// Queens: "Elisabetta seconda".
const FEMININE_NAMES: &[&str] = &[
    "Elisabetta",
    "Maria",
    "Caterina",
    "Giovanna",
    "Vittoria",
    "Anna",
    "Isabella",
    "Margherita",
    "Cristina",
];

/// Common feminine nouns, singular and plural: "una casa".
const FEMININE_NOUNS: &[&str] = &[
    "casa",
    "case",
    "persona",
    "persone",
    "volta",
    "volte",
    "ora",
    "ore",
    "settimana",
    "settimane",
    "pagina",
    "pagine",
    "donna",
    "donne",
    "cosa",
    "cose",
    "vita",
    "vite",
    "parte",
    "parti",
    "parola",
    "parole",
    "notte",
    "notti",
    "città",
    "strada",
    "strade",
    "domanda",
    "domande",
    "risposta",
    "risposte",
    "ragione",
    "ragioni",
    "linea",
    "linee",
    "azienda",
    "aziende",
    "famiglia",
    "famiglie",
    "lettera",
    "lettere",
    "bottiglia",
    "bottiglie",
    "tonnellata",
    "tonnellate",
    "unità",
    "edizione",
    "edizioni",
    "vittoria",
    "vittorie",
    "stella",
    "stelle",
    "canzone",
    "canzoni",
    "classe",
    "classi",
    "scuola",
    "scuole",
    "madre",
    "madri",
    "figlia",
    "figlie",
    "ragazza",
    "ragazze",
    "giornata",
    "giornate",
    "camera",
    "camere",
];

/// Common masculine nouns that take "un": "un anno", "un libro".
const MASCULINE_NOUNS: &[&str] = &[
    "anno", "giorno", "libro", "uomo", "minuto", "secondo", "punto", "voto", "figlio", "mese",
    "secolo", "passo", "caso", "paese", "abitante", "morto", "ferito", "gol", "posto", "bambino",
    "ragazzo", "chilo", "padre", "fratello", "amico", "milione", "miliardo",
];

/// Words after which a range needs no "da": "dal 10-20".
const RANGE_STARTS: &[&str] = &["da", "dal", "dallo", "dalla", "dai", "dagli", "dalle"];

impl Language for Italian {
    fn data(&self) -> &'static Data {
        &DATA
    }

    /// "prima Giovanni", "seconda Corinzi", and "primo Samuele", "secondo Re".
    fn numbered_book(&self, number: u64, book: &str) -> Option<String> {
        let feminine = !(book == "Re" || starts_name(book, &["Samuele", "Cronache"]));
        Some(format!(
            "{} {book}",
            self.ordinal(&number.to_string(), feminine)?
        ))
    }

    fn is_regnal_name(&self, word: &str) -> bool {
        is_regnal_name(word, REGNAL_NAMES, FEMININE_NAMES)
    }

    /// "ventunmila", "trentunmila": "uno" loses its vowel before "mila".
    fn cardinal(&self, digits: &str) -> Option<String> {
        let spelled = self.spell(n2words::FormKind::Cardinal, digits)?;
        Some(spelled.replace("unomila", "unmila"))
    }

    fn cardinal_feminine(&self, digits: &str) -> Option<String> {
        Some(replace_last_word(&self.cardinal(digits)?, "uno", "una"))
    }

    fn cardinal_before_noun(&self, digits: &str, feminine: bool) -> Option<String> {
        match (strip_zeros(digits), feminine) {
            (_, true) => self.cardinal_feminine(digits),
            ("1", false) => Some("un".into()),
            _ => self.cardinal(digits),
        }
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
            "º" => self.ordinal(digits, false),
            "ª" => self.ordinal(digits, true),
            "°" if strip_zeros(digits) == "1" => Some("primo".into()),
            _ => None,
        }
    }

    fn feminine_currency(&self, currency: Currency) -> bool {
        currency == Currency::Pound
    }

    /// "un milione di euro".
    fn amount_main(&self, number: &str, unit: &str) -> String {
        let large = ["milione", "milioni", "miliardo", "miliardi"]
            .iter()
            .any(|w| number.ends_with(w));
        if large {
            let number = match number.rsplit_once(' ') {
                Some(("uno", scale)) => format!("un {scale}"),
                _ => number.to_string(),
            };
            format!("{number} di {unit}")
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

    /// "un grado", "ventun gradi".
    fn degrees(&self, spoken: &str, one: bool, unit: Option<&str>) -> Option<String> {
        let word = DATA.degrees[usize::from(!one)];
        let spoken = if spoken.contains(" virgola ") {
            spoken.to_string()
        } else {
            replace_last_word(spoken, "uno", "un")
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
            m => format!("{hour} e {}", self.cardinal(&m.to_string())?),
        })
    }

    fn date(&self, day: u64, month: u64, year: &str, _: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = if day == 1 {
            "primo".into()
        } else {
            self.cardinal(&day.to_string())?
        };
        Some(format!("{day} {name} {}", self.year(year)?))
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

    /// "da uno a venti", "dal dieci a venti", "tra uno e venti".
    fn range_words(&self, start: &str, end: &str, previous: &str) -> String {
        let previous = previous.to_lowercase();
        if previous == "tra" || previous == "fra" {
            format!("{start} e {end}")
        } else if RANGE_STARTS.contains(&previous.as_str()) {
            format!("{start} a {end}")
        } else {
            format!("da {start} a {end}")
        }
    }

    /// "Pio dodicesimo", "Elisabetta seconda", and "secolo diciannovesimo".
    fn roman(&self, value: u64, previous: &str, letters: usize) -> Option<String> {
        let lower = previous.to_lowercase();
        if lower == DATA.century {
            return self.ordinal(&value.to_string(), false);
        }
        if DATA.counting_nouns.contains(&lower.as_str()) {
            return self.cardinal(&value.to_string());
        }
        let feminine = regnal_gender(value, previous, letters, REGNAL_NAMES, FEMININE_NAMES)?;
        self.ordinal(&value.to_string(), feminine)
    }
}
