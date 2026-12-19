//! Dutch.

use crate::language::{
    BASIC, Currency, Data, Language, abbreviations, capitalize, n2words, strip_zeros,
};
use n2words::FormKind;

pub(crate) struct Dutch;

/// The books of the Bible, for "Johannes 3:16".
const BIBLE_BOOKS: &[&str] = &[
    "Genesis",
    "Exodus",
    "Leviticus",
    "Numeri",
    "Deuteronomium",
    "Jozua",
    "Richteren",
    "Rechters",
    "Ruth",
    "Samuël",
    "Samuel",
    "Koningen",
    "Kronieken",
    "Ezra",
    "Nehemia",
    "Ester",
    "Esther",
    "Job",
    "Psalm",
    "Psalmen",
    "Spreuken",
    "Prediker",
    "Hooglied",
    "Jesaja",
    "Jeremia",
    "Klaagliederen",
    "Ezechiël",
    "Ezechiel",
    "Daniël",
    "Daniel",
    "Hosea",
    "Joël",
    "Amos",
    "Obadja",
    "Jona",
    "Micha",
    "Nahum",
    "Habakuk",
    "Sefanja",
    "Zefanja",
    "Haggai",
    "Zacharia",
    "Maleachi",
    "Matteüs",
    "Mattheüs",
    "Markus",
    "Lucas",
    "Lukas",
    "Johannes",
    "Handelingen",
    "Romeinen",
    "Korintiërs",
    "Korinthiërs",
    "Galaten",
    "Efeziërs",
    "Filippenzen",
    "Kolossenzen",
    "Tessalonicenzen",
    "Thessalonicenzen",
    "Timoteüs",
    "Timotheüs",
    "Titus",
    "Filemon",
    "Hebreeën",
    "Jakobus",
    "Petrus",
    "Judas",
    "Openbaring",
];

/// Their usual abbreviations and the names read for them, for "Joh 3:16".
const BOOK_ABBREVIATIONS: &[(&str, &str)] = &[
    ("Gen", "Genesis"),
    ("Ex", "Exodus"),
    ("Lev", "Leviticus"),
    ("Num", "Numeri"),
    ("Deut", "Deuteronomium"),
    ("Joz", "Jozua"),
    ("Richt", "Richteren"),
    ("Sam", "Samuel"),
    ("Kon", "Koningen"),
    ("Kron", "Kronieken"),
    ("Neh", "Nehemia"),
    ("Est", "Ester"),
    ("Ps", "Psalm"),
    ("Spr", "Spreuken"),
    ("Pred", "Prediker"),
    ("Hoogl", "Hooglied"),
    ("Jes", "Jesaja"),
    ("Jer", "Jeremia"),
    ("Klaagl", "Klaagliederen"),
    ("Ez", "Ezechiël"),
    ("Dan", "Daniël"),
    ("Hos", "Hosea"),
    ("Ob", "Obadja"),
    ("Jon", "Jona"),
    ("Nah", "Nahum"),
    ("Hab", "Habakuk"),
    ("Sef", "Sefanja"),
    ("Hag", "Haggai"),
    ("Zach", "Zacharia"),
    ("Mal", "Maleachi"),
    ("Mat", "Matteüs"),
    ("Matt", "Matteüs"),
    ("Mt", "Matteüs"),
    ("Mc", "Markus"),
    ("Mk", "Markus"),
    ("Luc", "Lucas"),
    ("Lc", "Lucas"),
    ("Lk", "Lucas"),
    ("Joh", "Johannes"),
    ("Hand", "Handelingen"),
    ("Rom", "Romeinen"),
    ("Kor", "Korintiërs"),
    ("Gal", "Galaten"),
    ("Ef", "Efeziërs"),
    ("Fil", "Filippenzen"),
    ("Kol", "Kolossenzen"),
    ("Tess", "Tessalonicenzen"),
    ("Thess", "Tessalonicenzen"),
    ("Tim", "Timoteüs"),
    ("Tit", "Titus"),
    ("Filem", "Filemon"),
    ("Hebr", "Hebreeën"),
    ("Heb", "Hebreeën"),
    ("Jak", "Jakobus"),
    ("Petr", "Petrus"),
    ("Pet", "Petrus"),
    ("Jud", "Judas"),
    ("Openb", "Openbaring"),
];

static DATA: Data = Data {
    n2words: "nl",
    basic: false,
    decimal: ',',
    groups: &['.', ' ', '\u{a0}', '\u{202f}'],
    point: "komma",
    fraction_by_digit: false,
    minus: "min",
    to: "tot",
    percent: "procent",
    months: [
        "januari",
        "februari",
        "maart",
        "april",
        "mei",
        "juni",
        "juli",
        "augustus",
        "september",
        "oktober",
        "november",
        "december",
    ],
    short_months: &[
        ("jan", "januari"),
        ("feb", "februari"),
        ("mrt", "maart"),
        ("apr", "april"),
        ("jun", "juni"),
        ("jul", "juli"),
        ("aug", "augustus"),
        ("sept", "september"),
        ("sep", "september"),
        ("okt", "oktober"),
        ("nov", "november"),
        ("dec", "december"),
    ],
    short_weekdays: &[
        ("ma", "maandag"),
        ("di", "dinsdag"),
        ("wo", "woensdag"),
        ("do", "donderdag"),
        ("vr", "vrijdag"),
        ("za", "zaterdag"),
        ("zo", "zondag"),
    ],
    time_words: &[
        "om",
        "tot",
        "vanaf",
        "van",
        "rond",
        "en",
        "of",
        "tussen",
        "maandag",
        "dinsdag",
        "woensdag",
        "donderdag",
        "vrijdag",
        "zaterdag",
        "zondag",
    ],
    hour_word_after: "uur",
    ordinal_suffixes: &["ste", "de", "e"],
    roman_suffixes: &["ste", "de", "e"],
    counting_nouns: &[
        "hoofdstuk",
        "deel",
        "boek",
        "akte",
        "artikel",
        "psalm",
        "bijlage",
        "band",
        "fase",
        "klasse",
        "type",
        "sectie",
        "niveau",
        "seizoen",
        "aflevering",
        "jaargang",
        "titel",
        "groep",
    ],
    century: "eeuw",
    abbreviations: abbreviations![
        "Tel." => "Telefoon" Phrase, "tel." => "telefoon" Phrase,
        "dhr." => "de heer" Phrase, "Dhr." => "De heer" Phrase, "mevr." => "mevrouw" Phrase,
        "Mevr." => "Mevrouw" Phrase, "dr." => "doctor" Phrase, "Dr." => "doctor" Title,
        "drs." => "doctorandus" Phrase, "ir." => "ingenieur" Phrase,
        "prof." => "professor" Phrase, "Prof." => "professor" Title, "mr." => "meester" Title,
        "St." => "Sint" Title, "nr." => "nummer" Number, "Nr." => "nummer" Number,
        "blz." => "bladzijde" Number, "art." => "artikel" Number, "Art." => "artikel" Number,
        "bijv." => "bijvoorbeeld" Phrase, "Bijv." => "Bijvoorbeeld" Phrase,
        "d.w.z." => "dat wil zeggen" Phrase, "D.w.z." => "Dat wil zeggen" Phrase,
        "o.a." => "onder andere" Phrase, "m.a.w." => "met andere woorden" Phrase,
        "i.p.v." => "in plaats van" Phrase, "m.b.t." => "met betrekking tot" Phrase,
        "t.a.v." => "ten aanzien van" Phrase, "t.o.v." => "ten opzichte van" Phrase,
        "t/m" => "tot en met" Phrase, "ca." => "circa" Phrase, "Ca." => "Circa" Phrase,
        "evt." => "eventueel" Phrase, "incl." => "inclusief" Phrase,
        "excl." => "exclusief" Phrase, "resp." => "respectievelijk" Phrase,
        "vgl." => "vergelijk" Phrase, "a.s." => "aanstaande" PhraseEnd,
        "mln." => "miljoen" PhraseEnd, "mld." => "miljard" PhraseEnd,
        "v. Chr." => "voor Christus" PhraseEnd, "v.Chr." => "voor Christus" PhraseEnd,
        "n. Chr." => "na Christus" PhraseEnd, "n.Chr." => "na Christus" PhraseEnd,
        "e.d." => "en dergelijke" PhraseEnd, "enz." => "enzovoort" PhraseEnd,
        "etc." => "et cetera" PhraseEnd,
    ],
    currencies: [
        ["euro", "euro", "cent", "cent"],
        ["dollar", "dollar", "cent", "cent"],
        ["pond", "pond", "penny", "pence"],
        ["CFA-frank", "CFA-frank", "", ""],
    ],
    degrees: ["graad", "graden"],
    bare_degrees: true,
    units: &[
        ("km/h", ["kilometer per uur", "kilometer per uur"]),
        ("m/s", ["meter per seconde", "meter per seconde"]),
        ("km²", ["vierkante kilometer", "vierkante kilometer"]),
        ("m²", ["vierkante meter", "vierkante meter"]),
        ("km", ["kilometer", "kilometer"]),
        ("cm", ["centimeter", "centimeter"]),
        ("mm", ["millimeter", "millimeter"]),
        ("mg", ["milligram", "milligram"]),
        ("ml", ["milliliter", "milliliter"]),
        ("kg", ["kilogram", "kilogram"]),
        ("m", ["meter", "meter"]),
        ("g", ["gram", "gram"]),
        ("l", ["liter", "liter"]),
        ("cl", ["centiliter", "centiliter"]),
        ("dl", ["deciliter", "deciliter"]),
        ("h", ["uur", "uur"]),
        ("min", ["minuut", "minuten"]),
        ("s", ["seconde", "seconden"]),
        ("sec", ["seconde", "seconden"]),
        ("ms", ["milliseconde", "milliseconden"]),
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
        "een half",
        "een derde",
        "twee derde",
        "een kwart",
        "drie kwart",
    ],
    and: "en",
    plus: "plus",
    equals: "is gelijk aan",
    number_word: "nummer",
    about: "ongeveer",
    section: ["paragraaf", "paragrafen"],
    books: BIBLE_BOOKS,
    book_abbreviations: BOOK_ABBREVIATIONS,
    book_first_names: &["Luc", "Sam", "Tim"],
    one_chapter_books: &["Johannes"],
    numbered_books: &[
        ("Samuël", 2),
        ("Samuel", 2),
        ("Koningen", 2),
        ("Kronieken", 2),
        ("Korintiërs", 2),
        ("Korinthiërs", 2),
        ("Tessalonicenzen", 2),
        ("Thessalonicenzen", 2),
        ("Timoteüs", 2),
        ("Timotheüs", 2),
        ("Petrus", 2),
        ("Johannes", 3),
    ],
    time_markers: &["uur"],
    short_words: &[
        "ik", "de", "het", "is", "een", "je", "niet", "dat", "van", "in", "zijn", "hij", "te",
        "ze", "heb", "op", "mijn", "we", "en", "was", "wat", "er", "met", "voor", "om", "aan",
        "ben", "me", "naar", "kan", "dit", "geen", "als", "haar", "die", "wil", "maar", "uit",
        "deze", "hem", "zal", "nog", "zou", "doen", "moet", "weet", "zo", "mij", "veel", "dan",
        "hoe", "had", "waar", "hier", "gaan", "over", "meer", "goed", "zij", "al", "ons", "bent",
        "bij", "wie", "of", "ga", "nu", "zich", "jij", "hebt", "laat", "gaat", "door", "iets",
        "erg", "uw", "denk", "tijd", "huis", "ook", "werd", "heel", "zei", "jaar", "zien", "daar",
        "hou", "eten", "twee", "echt", "geld", "auto", "dag", "tot", "wel", "wij", "ging", "eens",
        "boek", "drie", "komt", "onze", "hun", "af", "weg", "toen", "werk", "kon", "man", "uur",
        "kom", "jouw", "kunt", "jou", "ge", "doe", "wist", "doet", "mag", "kwam", "leuk", "weer",
        "zit", "hond", "men", "alle", "geef", "vind", "mee", "keer", "snel", "land", "hele",
        "deed", "na", "ooit", "toch", "zegt", "zin", "elke", "ziet", "zag", "taal", "vaak", "lang",
        "net", "eet", "toe", "wilt", "één", "bang", "gaf", "stad", "hen", "oud", "naam", "week",
        "kun", "dood", "zeg", "plan", "hoop", "neem", "even", "ken", "deur", "ligt", "maak", "kat",
        "mooi", "ogen", "open", "kijk", "paar", "kind", "vond", "oude", "per", "zeer", "hulp",
        "wou", "foto", "tien", "zie", "bed", "idee", "blij", "vijf", "moe", "wees", "heet", "zoon",
        "zat", "zelf", "bus", "pijn", "ja", "kent", "ziek", "woon", "druk", "hand", "haat", "nee",
        "zus", "vrij", "heen", "fout", "film", "hard", "koud", "voel", "gek", "God", "dus", "vol",
        "mens", "zult", "melk", "nam", "wijn", "vier", "viel", "vast", "boos", "liet", "tuin",
        "rijk", "best", "keek", "thee", "soms", "zoek", "stop", "bel", "rood", "jong", "zon",
        "zes", "leer", "reis", "kans", "baan", "deel", "boom", "kost", "rond", "hart", "houd",
        "pas", "vis", "raam", "park", "nou", "mis", "ver", "word", "niks", "bier", "duur", "liep",
        "rode", "zet", "half", "welk", "ter", "leek", "elk", "hoor", "want", "zee", "mond", "lees",
        "bank", "arm", "stil", "les", "at", "acht", "wit", "dank", "hoed", "jurk", "glas", "erop",
        "warm", "gij", "baby", "ten", "sta", "baas", "oom", "koop", "ijs", "plek", "kant", "spel",
        "zaak", "klas", "vele", "valt", "dom", "doos", "maan", "help", "stel", "stuk", "leeg",
        "raad", "lag", "hoog", "wind", "kort", "stem", "pak", "kerk", "muur", "jas", "doel", "mes",
        "zijt", "voet", "dorp", "bril", "berg", "bos", "noch", "haal", "dik", "tas", "rust",
        "fles", "bad", "taxi", "zout", "goud", "wet", "punt", "vuur", "team", "loop", "neus",
        "kop", "oog", "hè", "zorg", "zak", "neer", "rug", "erin", "pen", "reed", "brug", "geel",
        "leg", "las", "soep", "kaas", "arts", "oké", "oren", "hoge", "wens", "diep", "stap",
        "klok", "los", "volk", "oma", "trok", "hoef", "slim", "let", "ding", "adem", "bal", "last",
        "slot", "mist", "trap", "brak", "rij", "orde", "lied", "rook", "gras", "vlag", "mail",
        "trek", "saai", "papa", "euro", "hout", "gele", "vlug", "muis", "yen", "lief", "grap",
        "raar", "been", "moed", "ene", "past", "dier", "mama", "dak", "fijn", "opa", "dol", "bord",
        "hé", "sla", "knap", "kast", "stak", "rest", "dief", "snap", "taak", "beer", "volg", "lid",
        "kip", "gat", "heer", "stof", "vorm", "oh", "lach", "arme", "raak", "lift", "leef", "koe",
        "zoet", "tong", "zul", "vies", "olie", "kies", "eind", "enig", "wijs", "voeg", "telt",
        "val", "lamp", "unie", "nat", "ziel", "zong", "blik", "gooi", "vlak", "hoek", "rol",
        "kalm", "lot", "ring", "loog", "neef", "feit", "won", "ei", "zuid", "gang", "war", "lui",
        "kus", "lukt", "elf", "trui", "band", "via", "hemd", "neen", "cake", "roze", "vork",
        "riep", "ster", "rare", "golf", "stom", "ware", "vals", "aten", "kust", "wint", "kilo",
        "boer", "huid", "huur", "zand", "geur", "cent", "kou", "boot", "gay", "nul", "dame",
        "vent", "eeuw", "keel", "pop", "maag", "rok", "juni", "pad", "slag", "zing", "knop",
        "lust", "toon", "doof", "belt", "bron", "uren", "gauw", "des", "roep", "kaal", "roos",
        "hel", "post", "wolf", "zwak", "vaas", "oor", "cool", "maat", "hing", "wast", "ving",
        "top", "sap", "spin", "ie", "durf", "der", "homo", "huil", "vos", "luid", "hoi", "kook",
        "rent", "gast", "laag", "eer", "noem", "held", "vers", "koos", "kok", "lijn", "keus",
        "hete", "aap", "knie", "seks", "eng", "mei", "stal", "tel", "touw", "test", "rijd", "vul",
        "zeep", "rot", "juli", "lege", "pot", "lijk", "vuil", "Fins", "wang", "club", "ruim",
        "buik", "lieg", "hek", "ren", "verf", "mode", "plus", "café", "tand", "bijt", "maal",
        "type", "nek", "beet", "graf", "gas", "grot", "la", "as", "nood", "put", "dure", "das",
        "bom", "dode", "dun", "ah", "zuur", "pond", "moge", "mijl", "zwem", "nest", "veld", "ex",
        "plat", "klik", "glad", "helm", "job", "bood", "oost", "ezel", "vóór", "nut", "paus",
        "vak", "zwom", "mand", "peer", "wond", "pech", "blut", "ach", "den", "boog", "hang",
        "rand", "apen", "lig", "vat", "uien", "teen", "leve", "oven", "rijp", "beu", "munt",
        "ruik", "lijf", "voer", "sofa", "Iers", "bot", "ober", "leed", "klap", "buur", "wijk",
        "flat", "lol", "menu", "min", "dans", "inkt", "tak", "tolk", "aard", "uwe", "erom", "chef",
        "egel", "jazz", "zulk", "qua", "merk", "pan", "snij", "meid", "vel", "meen", "west", "som",
        "mug", "weeg", "lef", "lage", "ramp", "rat", "klom", "hol", "link", "zaal", "fris", "nauw",
        "bouw", "puur", "fier", "bak", "blad", "heks", "klus", "mam", "dook", "nep", "bek", "vet",
        "sok", "gids", "ski", "koel", "lint", "bui", "fooi", "imam", "gul", "spek", "kool", "vlam",
        "haas", "wier", "wed", "saus", "kam", "bakt", "leen", "rots", "Gods", "haan", "wolk",
        "leid", "bid", "daad", "geit", "rede", "site", "boze", "rauw", "luie", "klop", "duif",
        "zoo", "trof", "pet", "bied", "vaat", "ham", "giet", "boel", "loon", "eend", "zake",
        "gaaf", "legt", "spot", "smal", "lost", "wijd", "win", "cola", "grof", "wauw", "wei",
        "oei", "mop", "room", "uil", "stok", "pure", "wol", "snor", "hadt", "term", "pols", "kist",
        "zalm", "zonk", "slok", "dek", "anti", "kwal", "lood", "wild", "meel", "bond", "baat",
        "paal", "pers", "pijl", "bol", "fan", "roem", "riem", "pakt", "mok", "zoen", "cel", "heus",
        "doek", "vaag", "kalf", "eraf", "ooms", "mild", "wee", "sluw", "deeg", "duim", "doms",
        "rem", "bidt", "pijp", "jaag", "puin", "bar", "walg", "vang", "vlek", "waag", "ruit",
        "veeg", "mouw", "wiel", "poot", "lek", "code", "lijd", "koek", "meng", "zone", "eis",
        "knul", "mate", "haai", "kern", "mat", "laad", "gif", "tape", "jood", "lekt", "muts",
        "rock", "zure", "rap", "pap", "rit", "stam", "spul", "vlot", "koor", "ruw", "rund", "tram",
        "accu", "klim", "beek", "hare", "vee", "bijl", "pa", "knip", "aait", "duw", "én", "hap",
        "da", "doei", "vult", "kers", "gaar", "pil", "meet", "hak", "plak", "jeuk", "bult", "harp",
        "vest", "hooi", "wekt", "fel", "maïs", "fase", "dijk", "hof", "hik", "blog", "hut", "moer",
        "daag", "smid", "tent", "luik", "gok", "kont", "kaak", "lade", "nier", "trut", "roer",
        "gaap", "jam", "tikt", "klif", "piep", "hal", "zó", "krap", "hee", "gave", "bont", "eist",
        "pool", "data", "ui", "ho", "ha", "buis", "hm", "erf", "gram", "tast", "kier", "joeg",
        "bah", "ere", "teef", "kale", "gans", "tin", "poes", "ton", "goot", "noot", "luxe", "trad",
        "kamp", "tja", "amen", "kurk", "boft", "fans", "reet", "pion", "rups", "taai", "wiet",
        "tank", "kano", "lama", "darm", "lip", "honk", "kin", "tilt", "lijm", "pand", "kuil",
        "dien", "neuk", "fee", "klei", "ween", "kooi", "mos", "map", "ma", "hert", "hees", "trip",
        "wieg", "zaag", "zond", "mier", "baai", "kas", "ouwe", "dekt", "woud", "oeps", "ras",
        "oke", "coma", "Turk", "pest", "reuk", "pony", "mest", "eik", "beha", "likt", "molk",
        "plas", "bind", "etui", "dam", "hmm", "raaf", "zakt", "truc", "laan", "Rus", "visa", "lof",
        "halt", "zend", "pink", "tal", "drop", "pint", "ergs", "wis", "zot", "rouw", "bes", "bon",
        "runt", "nare", "rib", "zere", "tok", "tip", "óf", "goor", "pret", "erft", "judo", "gist",
        "nies", "mum", "kot", "mol", "pik", "hoer", "heil", "lam", "reus", "ego", "eh", "au",
        "aas", "ers",
    ],
    acronyms: &[],
    scale_symbols: &[
        ("k", ["", ""]),
        ("K", ["", ""]),
        ("mln", ["miljoen", "miljoen"]),
        ("M", ["miljoen", "miljoen"]),
        ("mld", ["miljard", "miljard"]),
    ],
    mixed_fractions: ["half", "een derde", "twee derde", "een kwart", "drie kwart"],
    expressions: &[("24/7", "vierentwintig zeven"), ("50/50", "fifty-fifty")],
    times: "keer",
    times_after: ["keer", "keer"],
    by: "bij",
    comparisons: [
        "kleiner dan",
        "groter dan",
        "kleiner dan of gelijk aan",
        "groter dan of gelijk aan",
        "ongelijk aan",
    ],
    plus_minus: "plus of min",
    score_words: &[
        "won",
        "wint",
        "winnen",
        "gewonnen",
        "verloor",
        "verliest",
        "verliezen",
        "verloren",
        "versloeg",
        "verslaat",
        "zege",
        "overwinning",
        "nederlaag",
        "gelijkspel",
        "stand",
        "eindstand",
        "uitslag",
    ],
    score_verbs: &["won", "wonnen", "wint"],
    score_to: "tegen",
    ratio_words: &[
        "kunstmest",
        "npk",
        "verhouding",
        "beeldverhouding",
        "formaat",
        "schaal",
        "ratio",
    ],
    ratio_to: "op",
    of: "van",
    quarters: &["Q"],
    quarter: ["kwartaal", "van"],
    duration_words: &[
        "in", "na", "duur", "duurde", "duurt", "tijd", "liep", "record",
    ],
    durations_after: &["record"],
    indefinite_articles: &["een"],
    postcodes: &["#### AA", "####AA"],
    postcode_words: &["postcode"],
    id_words: &[
        "id",
        "bestelling",
        "bestelnummer",
        "rekening",
        "rekeningnummer",
        "factuur",
        "factuurnummer",
        "referentie",
        "ref",
        "kenmerk",
        "klantnummer",
        "ordernummer",
        "isbn",
    ],
    number_words: &["nr", "nummer"],
    code_words: &[
        "vlucht", "zaal", "lokaal", "gate", "stoel", "spoor", "perron", "kamer", "terminal",
    ],
    list_words: &["of"],
    phone_words: &["tel", "telefoon", "mobiel", "fax", "bel"],
    link_words: [
        "apenstaartje",
        "punt",
        "schuine streep",
        "underscore",
        "streepje",
    ],
    hashtag: "hashtag",
    version: ["versie", "punt"],
    street_suffixes: &[("str", "straat")],
    ..BASIC
};

/// "honderdvierendertig" and "honderdeerste" as one word, where `n2words` puts a space after
/// "honderd" ("twaalfhonderd vierendertig"); "honderd miljoen" keeps it.
fn join_hundreds(words: &str) -> String {
    let mut out = String::with_capacity(words.len());
    let mut rest = words;
    while let Some(at) = rest.find("honderd ") {
        let (head, tail) = rest.split_at(at + "honderd".len());
        out.push_str(head);
        let next = &tail[1..];
        let scale = ["duizend", "miljoen", "miljard"]
            .iter()
            .any(|s| next.starts_with(s));
        if scale {
            out.push(' ');
        }
        rest = next;
    }
    out.push_str(rest);
    out
}

impl Language for Dutch {
    fn data(&self) -> &'static Data {
        &DATA
    }

    /// "IJssel", "IJsland": the digraph "ij" is one letter.
    fn capitalize(&self, word: &str) -> String {
        match word.strip_prefix("ij") {
            Some(rest) => format!("IJ{rest}"),
            None => capitalize(word),
        }
    }

    /// "duizend tweehonderdvierendertig", "honderdeerste", "miljoenste". Only years say
    /// "twaalfhonderd".
    fn spell(&self, kind: FormKind, digits: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        if n > DATA.max {
            return None;
        }
        if matches!(kind, FormKind::Cardinal) && (1100..=1999).contains(&n) {
            return Some(format!(
                "duizend {}",
                self.spell(kind, &(n - 1000).to_string())?
            ));
        }
        let words = join_hundreds(&n2words(DATA.n2words, kind, digits, &[])?);
        Some(match kind {
            FormKind::Ordinal => words.strip_prefix("een ").unwrap_or(&words).into(),
            _ => words,
        })
    }

    /// "1e", "2de", "8ste", "20ste", "102de".
    fn ordinal_with_suffix(&self, digits: &str, suffix: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        let last = n % 100;
        let ste = matches!(last, 0 | 1 | 8) || last >= 20;
        match suffix {
            "e" => self.ordinal(digits, false),
            "ste" if ste => self.ordinal(digits, false),
            "de" if !ste => self.ordinal(digits, false),
            _ => None,
        }
    }

    /// "negenennegentig cent" for less than a euro.
    fn amount(&self, currency: Currency, int: &str, cents: Option<&str>) -> Option<String> {
        let [one, many, minor_one, minor_many] = DATA.currency(currency);
        if one.is_empty() {
            return None;
        }
        match cents {
            Some(c) if c.len() == 2 && strip_zeros(int) == "0" && strip_zeros(c) != "0" => {
                let minor = if strip_zeros(c) == "1" {
                    minor_one
                } else {
                    minor_many
                };
                Some(format!("{} {minor}", self.cardinal(c)?))
            }
            Some(fraction) if fraction.len() != 2 => {
                Some(format!("{} {many}", self.decimal(int, fraction)?))
            }
            _ => {
                let unit = if strip_zeros(int) == "1" { one } else { many };
                let main = format!("{} {unit}", self.cardinal(int)?);
                match cents.filter(|c| strip_zeros(c) != "0") {
                    Some(c) => Some(format!("{main} {}", self.cardinal(c)?)),
                    None => Some(main),
                }
            }
        }
    }

    /// "anderhalf", "tweeënhalf", "vierenhalf", and "drie en een kwart".
    fn mixed_number(
        &self,
        whole: &str,
        index: usize,
        noun: Option<&str>,
        _: &str,
    ) -> Option<String> {
        if noun.is_some() {
            return None;
        }
        let number = self.cardinal(whole)?;
        Some(match index {
            0 if strip_zeros(whole) == "1" => "anderhalf".into(),
            0 if number.ends_with('e') => format!("{number}ënhalf"),
            0 => format!("{number}enhalf"),
            _ => format!("{number} en {}", DATA.mixed_fractions[index]),
        })
    }

    /// "negentienvijfenzestig", "negentienhonderdvijf", "tweeduizend vierentwintig".
    fn year(&self, digits: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        if !(1100..=1999).contains(&n) {
            return self.cardinal(digits);
        }
        let high = self.cardinal(&(n / 100).to_string())?;
        Some(match n % 100 {
            0 => format!("{high}honderd"),
            low @ 1..=9 => format!("{high}honderd{}", self.cardinal(&low.to_string())?),
            low => format!("{high}{}", self.cardinal(&low.to_string())?),
        })
    }

    fn reads_as_year(&self, digits: &str) -> bool {
        digits.len() == 4
            && digits
                .parse()
                .is_ok_and(|n: u64| (1100..=1999).contains(&n))
    }

    fn time(&self, hours: u64, minutes: u64, _: bool) -> Option<String> {
        let hour = self.cardinal(&hours.to_string())?;
        Some(match minutes {
            0 => format!("{hour} uur"),
            m => format!("{hour} uur {}", self.cardinal(&m.to_string())?),
        })
    }

    fn date(&self, day: u64, month: u64, year: &str, _: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = self.cardinal(&day.to_string())?;
        Some(format!("{day} {name} {}", self.year(year)?))
    }

    /// "Willem de Derde".
    fn regnal(&self, value: u64) -> Option<String> {
        let ordinal = self.ordinal(&value.to_string(), false)?;
        let mut chars = ordinal.chars();
        let first = chars.next()?.to_uppercase();
        Some(format!("de {first}{}", chars.as_str()))
    }
}
