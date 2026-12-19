//! German.

use crate::language::{
    BASIC, Currency, Data, Language, abbreviations, n2words, starts_name, strip_zeros,
};
use n2words::FormKind;

pub(crate) struct German;

/// The books of the Bible, for "Johannes 3:16".
const BIBLE_BOOKS: &[&str] = &[
    "Mose",
    "Genesis",
    "Exodus",
    "Levitikus",
    "Numeri",
    "Deuteronomium",
    "Josua",
    "Richter",
    "Rut",
    "Ruth",
    "Samuel",
    "Könige",
    "Chronik",
    "Esra",
    "Nehemia",
    "Ester",
    "Esther",
    "Hiob",
    "Ijob",
    "Psalm",
    "Psalmen",
    "Sprüche",
    "Prediger",
    "Kohelet",
    "Hoheslied",
    "Jesaja",
    "Jeremia",
    "Klagelieder",
    "Hesekiel",
    "Ezechiel",
    "Daniel",
    "Hosea",
    "Joel",
    "Amos",
    "Obadja",
    "Jona",
    "Micha",
    "Nahum",
    "Habakuk",
    "Zefanja",
    "Zephanja",
    "Haggai",
    "Sacharja",
    "Maleachi",
    "Matthäus",
    "Markus",
    "Lukas",
    "Johannes",
    "Apostelgeschichte",
    "Römer",
    "Korinther",
    "Galater",
    "Epheser",
    "Philipper",
    "Kolosser",
    "Thessalonicher",
    "Timotheus",
    "Titus",
    "Philemon",
    "Hebräer",
    "Jakobus",
    "Petrus",
    "Judas",
    "Offenbarung",
];

/// Their usual abbreviations and the names read for them, for "Joh 3,16".
const BOOK_ABBREVIATIONS: &[(&str, &str)] = &[
    ("Dan", "Daniel"),
    ("Gen", "Genesis"),
    ("Ex", "Exodus"),
    ("Lev", "Levitikus"),
    ("Num", "Numeri"),
    ("Dtn", "Deuteronomium"),
    ("Mos", "Mose"),
    ("Jos", "Josua"),
    ("Ri", "Richter"),
    ("Sam", "Samuel"),
    ("Kön", "Könige"),
    ("Chr", "Chronik"),
    ("Esr", "Esra"),
    ("Neh", "Nehemia"),
    ("Est", "Ester"),
    ("Hi", "Hiob"),
    ("Ps", "Psalm"),
    ("Spr", "Sprüche"),
    ("Pred", "Prediger"),
    ("Koh", "Kohelet"),
    ("Hld", "Hoheslied"),
    ("Jes", "Jesaja"),
    ("Jer", "Jeremia"),
    ("Klgl", "Klagelieder"),
    ("Hes", "Hesekiel"),
    ("Ez", "Ezechiel"),
    ("Hos", "Hosea"),
    ("Obd", "Obadja"),
    ("Nah", "Nahum"),
    ("Hab", "Habakuk"),
    ("Zef", "Zefanja"),
    ("Hag", "Haggai"),
    ("Sach", "Sacharja"),
    ("Mt", "Matthäus"),
    ("Mk", "Markus"),
    ("Lk", "Lukas"),
    ("Joh", "Johannes"),
    ("Apg", "Apostelgeschichte"),
    ("Röm", "Römer"),
    ("Kor", "Korinther"),
    ("Gal", "Galater"),
    ("Eph", "Epheser"),
    ("Phil", "Philipper"),
    ("Kol", "Kolosser"),
    ("Thess", "Thessalonicher"),
    ("Tim", "Timotheus"),
    ("Tit", "Titus"),
    ("Phlm", "Philemon"),
    ("Hebr", "Hebräer"),
    ("Jak", "Jakobus"),
    ("Petr", "Petrus"),
    ("Jud", "Judas"),
    ("Offb", "Offenbarung"),
];

static DATA: Data = Data {
    n2words: "de",
    basic: false,
    decimal: ',',
    groups: &['.', ' ', '\u{a0}', '\u{202f}'],
    point: "Komma",
    fraction_by_digit: true,
    minus: "minus",
    to: "bis",
    percent: "Prozent",
    months: [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ],
    months_case_sensitive: true,
    short_months: &[
        ("Jan", "Januar"),
        ("Feb", "Februar"),
        ("Febr", "Februar"),
        ("Mär", "März"),
        ("Apr", "April"),
        ("Jun", "Juni"),
        ("Jul", "Juli"),
        ("Aug", "August"),
        ("Sept", "September"),
        ("Sep", "September"),
        ("Okt", "Oktober"),
        ("Nov", "November"),
        ("Dez", "Dezember"),
    ],
    short_weekdays: &[
        ("Mo", "Montag"),
        ("Di", "Dienstag"),
        ("Mi", "Mittwoch"),
        ("Do", "Donnerstag"),
        ("Fr", "Freitag"),
        ("Sa", "Samstag"),
        ("So", "Sonntag"),
    ],
    time_words: &[
        "um",
        "ab",
        "bis",
        "gegen",
        "von",
        "seit",
        "nach",
        "vor",
        "und",
        "oder",
        "zwischen",
        "montag",
        "dienstag",
        "mittwoch",
        "donnerstag",
        "freitag",
        "samstag",
        "sonntag",
    ],
    hour_word_after: "Uhr",
    ordinal_period_nouns: &[
        "Quartal",
        "Quartals",
        "Jahrhundert",
        "Jahrhunderts",
        "Jahrtausend",
        "Jahrtausends",
        "Jh",
        "Jhd",
        "Mal",
        "Platz",
        "Rang",
        "Stelle",
        "Tag",
        "Tages",
        "Woche",
        "Monat",
        "Jahr",
        "Jahres",
        "Geburtstag",
        "Jahrestag",
        "Todestag",
        "Hochzeitstag",
        "Jubiläum",
        "Weltkrieg",
        "Weltkriegs",
        "Klasse",
        "Liga",
        "Runde",
        "Spieltag",
        "Etappe",
        "Stock",
        "Stockwerk",
        "Etage",
        "Auflage",
        "Ausgabe",
        "Kapitel",
        "Akt",
        "Satz",
        "Strophe",
        "Vers",
        "Sinfonie",
        "Symphonie",
        "Advent",
        "Sonntag",
        "Mose",
        "Buch",
        "Brief",
        "Korinther",
        "Petrus",
        "Johannes",
        "Könige",
        "Chronik",
        "Samuel",
        "Thessalonicher",
        "Timotheus",
    ],
    counting_nouns: &[
        "kapitel",
        "kap",
        "teil",
        "band",
        "bd",
        "akt",
        "szene",
        "buch",
        "artikel",
        "art",
        "abschnitt",
        "absatz",
        "abs",
        "anlage",
        "anhang",
        "psalm",
        "klasse",
        "stufe",
        "phase",
        "typ",
        "staffel",
        "folge",
        "ebene",
        "liga",
        "gruppe",
    ],
    abbreviations: abbreviations![
        "Tel." => "Telefon" Phrase,
        "Nr." => "Nummer" Number, "S." => "Seite" Number, "Abs." => "Absatz" Number,
        "Bd." => "Band" Number, "Kap." => "Kapitel" Number, "Art." => "Artikel" Number,
        "z. B." => "zum Beispiel" Phrase, "z.B." => "zum Beispiel" Phrase,
        "Z. B." => "Zum Beispiel" Phrase, "Z.B." => "Zum Beispiel" Phrase,
        "d. h." => "das heißt" Phrase, "d.h." => "das heißt" Phrase,
        "D. h." => "Das heißt" Phrase, "D.h." => "Das heißt" Phrase,
        "z. T." => "zum Teil" Phrase, "z.T." => "zum Teil" Phrase,
        "u. a." => "unter anderem" Phrase, "u.a." => "unter anderem" Phrase,
        "v. a." => "vor allem" Phrase, "v.a." => "vor allem" Phrase,
        "i. d. R." => "in der Regel" Phrase, "i.d.R." => "in der Regel" Phrase,
        "bzw." => "beziehungsweise" Phrase, "ca." => "circa" Phrase, "Ca." => "Circa" Phrase,
        "evtl." => "eventuell" Phrase, "ggf." => "gegebenenfalls" Phrase,
        "inkl." => "inklusive" Phrase, "zzgl." => "zuzüglich" Phrase,
        "vgl." => "vergleiche" Phrase, "Vgl." => "Vergleiche" Phrase,
        "bspw." => "beispielsweise" Phrase, "Mio. €" => "Millionen Euro" Phrase,
        "Mio. Euro" => "Millionen Euro" Phrase, "Mio. $" => "Millionen Dollar" Phrase,
        "Mio. Dollar" => "Millionen Dollar" Phrase, "Mrd. €" => "Milliarden Euro" Phrase,
        "Mrd. Euro" => "Milliarden Euro" Phrase, "Mrd. $" => "Milliarden Dollar" Phrase,
        "Mrd. Dollar" => "Milliarden Dollar" Phrase, "Mio." => "Millionen" PhraseEnd,
        "Mrd." => "Milliarden" PhraseEnd, "Jhd." => "Jahrhundert" PhraseEnd,
        "Jh." => "Jahrhundert" PhraseEnd, "Dr." => "Doktor" Title,
        "Prof." => "Professor" Title, "Hrn." => "Herrn" Title, "Hr." => "Herr" Title,
        "Frl." => "Fräulein" Title, "Fr." => "Frau" Title, "St." => "Sankt" Title,
        "v. Chr." => "vor Christus" PhraseEnd, "v.Chr." => "vor Christus" PhraseEnd,
        "n. Chr." => "nach Christus" PhraseEnd, "n.Chr." => "nach Christus" PhraseEnd,
        "o. Ä." => "oder Ähnliches" PhraseEnd, "o.Ä." => "oder Ähnliches" PhraseEnd,
        "u. Ä." => "und Ähnliches" PhraseEnd, "u.Ä." => "und Ähnliches" PhraseEnd,
        "usw." => "und so weiter" PhraseEnd, "etc." => "et cetera" PhraseEnd,
    ],
    currencies: [
        ["Euro", "Euro", "Cent", "Cent"],
        ["Dollar", "Dollar", "Cent", "Cent"],
        ["Pfund", "Pfund", "Penny", "Pence"],
        ["CFA-Franc", "CFA-Franc", "", ""],
    ],
    degrees: ["Grad", "Grad"],
    bare_degrees: true,
    units: &[
        ("km/h", ["Kilometer pro Stunde", "Kilometer pro Stunde"]),
        ("m/s", ["Meter pro Sekunde", "Meter pro Sekunde"]),
        ("km²", ["Quadratkilometer", "Quadratkilometer"]),
        ("m²", ["Quadratmeter", "Quadratmeter"]),
        ("km", ["Kilometer", "Kilometer"]),
        ("cm", ["Zentimeter", "Zentimeter"]),
        ("mm", ["Millimeter", "Millimeter"]),
        ("mg", ["Milligramm", "Milligramm"]),
        ("ml", ["Milliliter", "Milliliter"]),
        ("kg", ["Kilogramm", "Kilogramm"]),
        ("m", ["Meter", "Meter"]),
        ("g", ["Gramm", "Gramm"]),
        ("l", ["Liter", "Liter"]),
        ("cl", ["Zentiliter", "Zentiliter"]),
        ("dl", ["Deziliter", "Deziliter"]),
        ("h", ["Stunde", "Stunden"]),
        ("Std", ["Stunde", "Stunden"]),
        ("min", ["Minute", "Minuten"]),
        ("Min", ["Minute", "Minuten"]),
        ("s", ["Sekunde", "Sekunden"]),
        ("Sek", ["Sekunde", "Sekunden"]),
        ("ms", ["Millisekunde", "Millisekunden"]),
        ("KB", ["Kilobyte", "Kilobyte"]),
        ("kB", ["Kilobyte", "Kilobyte"]),
        ("MB", ["Megabyte", "Megabyte"]),
        ("GB", ["Gigabyte", "Gigabyte"]),
        ("TB", ["Terabyte", "Terabyte"]),
        ("MHz", ["Megahertz", "Megahertz"]),
        ("GHz", ["Gigahertz", "Gigahertz"]),
    ],
    abbreviated_units: &["min", "Min", "Std", "Sek"],
    fractions: [
        "ein halb",
        "ein Drittel",
        "zwei Drittel",
        "ein Viertel",
        "drei Viertel",
    ],
    and: "und",
    plus: "plus",
    equals: "gleich",
    number_word: "Nummer",
    about: "etwa",
    section: ["Paragraf", "Paragrafen"],
    books: BIBLE_BOOKS,
    book_abbreviations: BOOK_ABBREVIATIONS,
    book_first_names: &["Dan", "Sam", "Phil", "Tim"],
    one_chapter_books: &["Johannes"],
    comma_verses: true,
    numbered_books: &[
        ("Mose", 5),
        ("Samuel", 2),
        ("Könige", 2),
        ("Chronik", 2),
        ("Korinther", 2),
        ("Thessalonicher", 2),
        ("Timotheus", 2),
        ("Petrus", 2),
        ("Johannes", 3),
    ],
    time_markers: &["uhr", "morgens", "nachmittags", "abends"],
    roman_period: true,
    short_words: &[
        "ich", "ist", "die", "sie", "das", "der", "du", "zu", "es", "er", "in", "und", "ein",
        "hat", "den", "wir", "sich", "dass", "eine", "mit", "auf", "was", "habe", "mir", "ihr",
        "wie", "sind", "von", "war", "mich", "an", "als", "dem", "so", "für", "kann", "im", "wenn",
        "man", "noch", "aus", "sein", "um", "wird", "bin", "hast", "nach", "dich", "dir", "uns",
        "sehr", "nur", "aber", "hier", "mehr", "des", "mein", "vor", "auch", "ihn", "am", "weiß",
        "bei", "zum", "will", "bist", "gut", "über", "viel", "ihm", "oder", "tun", "muss", "alle",
        "gibt", "da", "ihre", "euch", "wo", "daß", "Zeit", "wer", "nie", "mal", "kein", "doch",
        "Geld", "geht", "zur", "Tag", "habt", "ohne", "dann", "zwei", "drei", "bis", "Frau",
        "Haus", "sei", "wäre", "denn", "Mann", "dein", "Buch", "Welt", "soll", "mag", "ins", "ob",
        "ganz", "Auto", "ja", "oft", "Weg", "wann", "ab", "weil", "dort", "sagt", "Uhr", "kam",
        "ging", "seit", "vom", "Hund", "tut", "sah", "Jahr", "beim", "gar", "gute", "seid", "gab",
        "gern", "wohl", "fast", "Kind", "wahr", "paar", "lass", "neue", "alt", "Tür", "Land",
        "erst", "darf", "dies", "Wort", "je", "Ende", "bald", "dazu", "gehe", "nein", "lang",
        "spät", "Bett", "Zug", "Gott", "Hand", "Satz", "zehn", "groß", "sag", "Sohn", "kaum",
        "Tage", "fünf", "hin", "Kopf", "früh", "leid", "müde", "weit", "nun", "Bus", "mach",
        "Arzt", "lebt", "nahm", "eure", "sehe", "alte", "gib", "los", "tat", "also", "Film",
        "Herr", "isst", "Erde", "Tod", "vier", "Spaß", "Idee", "kalt", "jede", "Brot", "Herz",
        "her", "ließ", "Tee", "sage", "komm", "kurz", "Baum", "Art", "fand", "muß", "Bier", "Fall",
        "hält", "Lust", "wem", "egal", "hört", "jung", "Plan", "wert", "Teil", "Wein", "geh",
        "zwar", "etwa", "klar", "Fuß", "Bild", "bat", "fest", "Sinn", "frei", "hab", "Büro", "Arm",
        "Meer", "Name", "all", "hör", "hoch", "Lage", "fiel", "zog", "Rede", "esse", "Nähe",
        "nimm", "Luft", "tot", "saß", "eher", "Dank", "Park", "laut", "Wald", "Rat", "wen", "froh",
        "höre", "acht", "Ruhe", "Lied", "Ziel", "Mund", "Glas", "Wind", "trug", "heiß", "böse",
        "Ort", "voll", "Hut", "halb", "Chef", "Mama", "euer", "fing", "dumm", "gebe", "Dorf",
        "Raum", "fuhr", "eins", "ach", "nett", "Wahl", "Ehe", "weh", "rot", "Auge", "Eier", "Bank",
        "tue", "echt", "oben", "lebe", "neu", "bloß", "Haar", "Mühe", "See", "tust", "aufs",
        "Kino", "Nase", "na", "ans", "Eis", "Mond", "raus", "Mut", "rief", "Ruf", "lief", "Papa",
        "traf", "lag", "tu", "süß", "Foto", "tief", "gilt", "klug", "eben", "Dame", "warm", "Hemd",
        "Wand", "Lüge", "Baby", "Pass", "oh", "Form", "Euro", "las", "rein", "Berg", "hart",
        "Volk", "leer", "aß", "Blut", "fort", "sieh", "Tier", "warf", "Taxi", "fern", "Arme",
        "Job", "mußt", "wart", "Dach", "Zahl", "lese", "Ball", "Lärm", "wach", "halt", "blau",
        "dran", "müßt", "neun", "Witz", "nahe", "half", "dick", "rufe", "pro", "Käse", "Bein",
        "Reis", "Gold", "grün", "rote", "Sofa", "Text", "Holz", "frag", "Haut", "Füße", "Salz",
        "wozu", "Typ", "Loch", "Obst", "Ohr", "trat", "Tor", "möge", "Rest", "ums", "Male", "Maus",
        "Wolf", "per", "Yen", "Oma", "gäbe", "Grad", "gebt", "lieb", "jene", "ruft", "drin",
        "Ecke", "ewig", "Post", "blöd", "satt", "Wege", "lügt", "Bahn", "fürs", "übel", "iss",
        "Hose", "Gras", "Ei", "Boot", "Hals", "Sand", "wißt", "Bad", "legt", "faul", "seht",
        "toll", "zieh", "laß", "Not", "Dieb", "Tode", "üben", "Ding", "Sieg", "hohe", "Mail",
        "Zoo", "Bart", "Kerl", "Test", "täte", "hilf", "Ehre", "laßt", "Kuh", "Flug", "setz",
        "rund", "hob", "Rad", "Esel", "Opa", "zeig", "rate", "Kuss", "Band", "denk", "riet",
        "Kauf", "käme", "Müll", "gelb", "nass", "hieß", "Golf", "Netz", "Ofen", "wär", "Zeug",
        "Mai", "lies", "Team", "Grab", "Mode", "Werk", "Hof", "bar", "Wut", "flog", "Feld", "Kilo",
        "Ring", "hole", "leg", "Koch", "hell", "Zaun", "bot", "Türe", "Höhe", "Kurs", "Null",
        "elf", "Rock", "Knie", "Huhn", "lege", "Eile", "hol", "Hass", "Atem", "Juni", "Bord",
        "taub", "Öl", "Gast", "Café", "Sack", "mögt", "Juli", "Lauf", "Mist", "heim", "okay",
        "Kühe", "Bär", "Ufer", "Ski", "Maß", "rosa", "März", "Duft", "Ton", "sang", "Rose", "dar",
        "Bau", "irrt", "nah", "Stil", "Hahn", "Turm", "Gang", "Löwe", "dünn", "ne", "grau", "riss",
        "Zahn", "fett", "esst", "holt", "Last", "wirf", "Vase", "Narr", "naiv", "Mehl", "eng",
        "baut", "Seil", "Affe", "Sex", "Fass", "Zelt", "Korb", "Saft", "Held", "Diät", "Gift",
        "Pech", "Maße", "Gas", "Züge", "Güte", "irre", "Amt", "weht", "läßt", "tote", "treu",
        "Lohn", "guck", "ißt", "Hexe", "süße", "löst", "lud", "Mord", "Spur", "aßen", "Tal",
        "Neid", "Bach", "eh", "Ruhm", "ward", "plus", "Nest", "wies", "reif", "Orte", "Lob",
        "Tanz", "Zorn", "Hüte", "Ente", "cool", "Helm", "Fach", "fahr", "Tüte", "stur", "Ware",
        "ah", "Weib", "hey", "umso", "lest", "hing", "Maul", "kühl", "Topf", "Hase", "fang",
        "Flur", "such", "lieh", "Saal", "drum", "Rand", "Mark", "Keks", "wild", "steh", "übt",
        "enge", "Sitz", "Oper", "Burg", "log", "Leib", "Flut", "rum", "Kern", "goss", "Jagd",
        "Teig", "Klo", "Cola", "Uni", "Stau", "Fell", "fraß", "Dose", "Wale", "Verb", "vorn",
        "floh", "biss", "hau", "lade", "Dreh", "Gabe", "Pfad", "Ast", "regt", "wagt", "fair",
        "litt", "sähe", "hebt", "wärt", "doof", "Cent", "ruht", "Heu", "Fee", "sank", "roch",
        "Fluß", "inne", "quer", "Eule", "Tuch", "Laub", "fein", "Erbe", "malt", "galt", "Puls",
        "werd", "wage", "eßt", "Sees", "gen", "App", "Hirn", "sing", "Igel", "grüß", "hebe",
        "Pilz", "füge", "ran", "jagt", "Reue", "fit", "lobt", "Herd", "Fan", "Brei", "Tore",
        "Jazz", "Lamm", "Axt", "Wurm", "vorm", "sexy", "Club", "Wal", "Blei", "Sau", "Star", "Hai",
        "List", "Heft", "bete", "Gans", "Klub", "pack", "Senf", "Code", "Note", "wich", "Soße",
        "Wirt", "Pool", "Korn", "au", "Chor", "Dom", "Kohl", "Sarg", "Seen", "brav", "Fans",
        "nenn", "Ober", "heil", "Jude", "Kamm", "bunt", "samt", "haßt", "fehl", "atme", "Hang",
        "Song", "red", "buk", "Töne", "seh", "Reh", "lädt", "Haft", "rieb", "bade", "ha", "edle",
        "Rabe", "Qual", "baue", "Gier", "küss", "Äste", "Farm", "übe", "heut", "Nuss", "tja",
        "Putz", "mild", "hm", "Zoll", "wehe", "Geiz", "real", "Pub", "Ruh", "Rind", "räum", "Echo",
        "rät", "weck", "rohe", "Koma", "Link", "Show", "Akt", "töte", "grob", "Vieh", "Yoga",
        "roh", "leih", "ritt", "nö", "zart", "ehrt", "Rang", "Kram", "Tipp", "Rohr", "Fuße",
        "Zaum", "hege", "säen", "Akte", "Ära", "Feen", "aha", "eilt", "gehn", "Kinn", "Tank",
        "Bock", "Kalb", "Amen", "Date", "Gruß", "Deck", "Zeh", "bog", "Blog", "hätt", "Fels",
        "Wahn", "Ehen", "Krug", "fügt", "Ebbe", "arg", "Reiz", "Omas", "lach", "Jura", "Kuli",
        "Mahl", "nix", "Asyl", "Takt", "Sieb", "löse", "paßt", "ost", "eid", "oje", "äh", "hä",
        "ähm", "öde", "abt",
    ],
    acronyms: &["tu"],
    scale_symbols: &[
        ("k", ["", ""]),
        ("K", ["", ""]),
        ("Tsd", ["", ""]),
        ("Mio", ["Million", "Millionen"]),
        ("Mrd", ["Milliarde", "Milliarden"]),
    ],
    mixed_fractions: [
        "einhalb",
        "eindrittel",
        "zweidrittel",
        "einviertel",
        "dreiviertel",
    ],
    expressions: &[("24/7", "vierundzwanzig sieben"), ("50/50", "fifty-fifty")],
    times: "mal",
    times_after: ["mal", "mal"],
    comparisons: [
        "kleiner als",
        "größer als",
        "kleiner oder gleich",
        "größer oder gleich",
        "ungleich",
    ],
    plus_minus: "plus minus",
    score_words: &[
        "gewann",
        "gewinnt",
        "gewinnen",
        "gewonnen",
        "verlor",
        "verliert",
        "verlieren",
        "verloren",
        "schlug",
        "schlägt",
        "besiegte",
        "besiegt",
        "sieg",
        "niederlage",
        "unentschieden",
        "führt",
        "führte",
        "endstand",
        "ergebnis",
        "stand",
    ],
    score_verbs: &["gewann", "gewannen", "gewinnt"],
    score_to: "zu",
    ratio_words: &[
        "dünger",
        "npk",
        "verhältnis",
        "seitenverhältnis",
        "mischungsverhältnis",
        "format",
        "maßstab",
        "proportion",
        "quote",
    ],
    ratio_to: "zu",
    of: "von",
    quarters: &["Q"],
    quarter: ["Quartal", ""],
    decade_suffixes: &["ern", "er"],
    duration_words: &[
        "in", "nach", "dauer", "zeit", "lief", "dauerte", "dauert", "rekord", "für", "binnen",
    ],
    durations_after: &["rekord"],
    indefinite_articles: &["ein", "eine", "einen", "einem", "einer", "eines"],
    postcodes: &["#####"],
    postcode_words: &["plz", "postleitzahl"],
    id_words: &[
        "id",
        "konto",
        "kontonummer",
        "bestellung",
        "bestellnummer",
        "rechnung",
        "rechnungsnummer",
        "kundennummer",
        "aktenzeichen",
        "isbn",
        "ref",
    ],
    number_words: &["nr", "nummer"],
    code_words: &[
        "flug",
        "raum",
        "zimmer",
        "gate",
        "sitz",
        "sitzplatz",
        "gleis",
        "terminal",
    ],
    list_words: &["oder"],
    phone_words: &["tel", "telefon", "fax", "handy", "mobil"],
    link_words: ["at", "Punkt", "Schrägstrich", "Unterstrich", "Bindestrich"],
    hashtag: "Hashtag",
    version: ["Version", "Punkt"],
    streets_after: &[("Str", "Straße")],
    street_suffixes: &[("str", "straße")],
    ..BASIC
};

/// "ein" for a trailing "eins" in a cardinal that is not a decimal ("ein Grad", not "eins Komma
/// fünf Grad").
fn one_before_noun(spoken: &str) -> String {
    match spoken.strip_suffix("eins") {
        Some(head) if !spoken.contains(' ') => format!("{head}ein"),
        _ => spoken.into(),
    }
}

/// The ending of an ordinal before `noun` after `previous`: weak "-n" after a dative or
/// genitive article or contraction, none after "der", "die", "das", and the strong ending of the
/// noun's gender otherwise ("erster Platz", "fünfte Klasse", "drittes Mal").
fn ordinal_ending(previous: &str, noun: &str) -> &'static str {
    match previous.to_lowercase().as_str() {
        "am" | "im" | "vom" | "zum" | "zur" | "beim" | "dem" | "den" | "des" | "seit" | "bis"
        | "ab" | "diesem" | "diesen" | "dieses" | "einem" | "einen" | "eines" | "einer"
        | "jedem" | "jeden" | "seinem" | "seinen" | "seines" | "seiner" | "ihrem" | "ihren"
        | "ihres" | "ihrer" | "unserem" | "unseren" | "meinem" | "meinen" => "n",
        "der" | "die" | "das" | "diese" | "dieser" | "jede" | "jeder" | "jedes" | "eine"
        | "seine" | "ihre" | "meine" | "unsere" => "",
        _ => match gender(noun) {
            Gender::Masculine => "r",
            Gender::Feminine => "",
            Gender::Neuter => "s",
        },
    }
}

/// Feminine nouns that do not end in "-e", and nouns in "-e" that are not feminine.
const FEMININE_NOUNS: &[&str] = &[
    "Person",
    "Frau",
    "Tochter",
    "Mutter",
    "Schwester",
    "Stadt",
    "Nacht",
    "Hand",
    "Zahl",
    "Uhr",
    "Tür",
    "Welt",
    "Zeit",
    "Art",
    "Form",
    "Firma",
    "Kraft",
    "Wand",
    "Bank",
    "Milliarde",
    "Million",
    "Mark",
    "Kuh",
    "Maus",
    "Gans",
    "Wahl",
    "Tat",
    "Fahrt",
    "Arbeit",
    "Antwort",
    "Frage",
    "Liga",
    "Etage",
    "Sinfonie",
    "Symphonie",
    "Chronik",
];
const NOT_FEMININE_IN_E: &[&str] = &[
    "Kilobyte",
    "Megabyte",
    "Gigabyte",
    "Terabyte",
    "Junge",
    "Name",
    "Käse",
    "Kollege",
    "Kunde",
    "Löwe",
    "Affe",
    "Auge",
    "Ende",
    "Erbe",
    "Gebäude",
    "Interesse",
    "Gemüse",
    "Glaube",
    "Gedanke",
    "Friede",
    "Buchstabe",
    "Wille",
    "Same",
    "Zeuge",
    "Experte",
    "Franzose",
    "Hase",
    "Bote",
    "Neffe",
    "Riese",
    "Gebirge",
    "Mose",
];
/// Neuter nouns among those an ordinal is written before ("5. Mal").
const NEUTER_NOUNS: &[&str] = &[
    "Quartal",
    "Jahrhundert",
    "Jahrtausend",
    "Jh",
    "Jhd",
    "Mal",
    "Jahr",
    "Jubiläum",
    "Stockwerk",
    "Kapitel",
    "Buch",
    "Kind",
    "Haus",
    "Auto",
    "Mädchen",
    "Stück",
    "Land",
    "Wort",
    "Bild",
    "Spiel",
];

#[derive(PartialEq)]
enum Gender {
    Masculine,
    Feminine,
    Neuter,
}

/// The gender of a noun, from short lists and the "-e", "-ung", "-heit", "-keit", "-schaft",
/// "-ion" and "-tät" endings of feminine nouns; masculine otherwise.
fn gender(noun: &str) -> Gender {
    if NEUTER_NOUNS.contains(&noun) {
        return Gender::Neuter;
    }
    let feminine_ending = ["ung", "heit", "keit", "schaft", "ion", "tät", "ei"]
        .iter()
        .any(|e| noun.ends_with(e))
        || (noun.ends_with('e') && !NOT_FEMININE_IN_E.contains(&noun));
    if FEMININE_NOUNS.contains(&noun) || feminine_ending {
        Gender::Feminine
    } else {
        Gender::Masculine
    }
}

/// "einhundert" and "eintausend" at the start are said "hundert" and "tausend".
fn drop_leading_ein(words: String) -> String {
    match words.strip_prefix("ein") {
        Some(rest) if rest.starts_with("hundert") || rest.starts_with("tausend") => rest.into(),
        _ => words,
    }
}

impl Language for German {
    fn data(&self) -> &'static Data {
        &DATA
    }

    /// "erster Johannes", "zweiter Petrus", and "erste Mose", "erste Könige", "erste Chronik".
    fn numbered_book(&self, number: u64, book: &str) -> Option<String> {
        let ordinal = self.ordinal(&number.to_string(), false)?;
        let ending = if starts_name(book, &["Mose", "Könige", "Chronik"]) {
            ""
        } else {
            "r"
        };
        Some(format!("{ordinal}{ending} {book}"))
    }

    /// "hundert", "tausendzweihundert": as said, without a leading "ein".
    fn spell(&self, kind: FormKind, digits: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        if n > DATA.max {
            return None;
        }
        n2words(DATA.n2words, kind, digits, &[]).map(drop_leading_ein)
    }

    /// "ein Euro", "hundertein Euro": "eins" is "ein" before a noun.
    fn cardinal_before_noun(&self, digits: &str, _: bool) -> Option<String> {
        let words = self.cardinal(digits)?;
        Some(match words.strip_suffix("eins") {
            Some(head) => format!("{head}ein"),
            None => words,
        })
    }

    /// "am fünfzehnten März", "der fünfzehnte März", "fünfzehnter März", "fünfte Klasse".
    fn ordinal_before_noun(&self, digits: &str, previous: &str, noun: &str) -> Option<String> {
        let base = self.ordinal(digits, false)?;
        Some(format!("{base}{}", ordinal_ending(previous, noun)))
    }

    /// "eine Person", "ein Mann", "ein Kind": "1" before a noun. Larger numbers do not agree.
    fn integer_before_word(&self, digits: &str, next: &str, _: &str) -> Option<String> {
        if digits != "1" || !next.chars().next().is_some_and(char::is_uppercase) {
            return None;
        }
        Some(
            if gender(next) == Gender::Feminine {
                "eine"
            } else {
                "ein"
            }
            .into(),
        )
    }

    fn percent(&self, spoken: &str) -> Option<String> {
        Some(format!("{} Prozent", one_before_noun(spoken)))
    }

    fn degrees(&self, spoken: &str, _: bool, unit: Option<&str>) -> Option<String> {
        let unit = match unit {
            Some("C") => " Celsius",
            Some("F") => " Fahrenheit",
            _ => "",
        };
        Some(format!("{} Grad{unit}", one_before_noun(spoken)))
    }

    /// "neunundneunzig Cent" for less than a euro.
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
                Some(format!("{} {minor}", self.cardinal_before_noun(c, false)?))
            }
            Some(fraction) if fraction.len() != 2 => {
                Some(format!("{} {many}", self.decimal(int, fraction)?))
            }
            _ => {
                let unit = if strip_zeros(int) == "1" { one } else { many };
                let main = format!("{} {unit}", self.cardinal_before_noun(int, false)?);
                match cents.filter(|c| strip_zeros(c) != "0") {
                    Some(c) => Some(format!("{main} {}", self.cardinal(c)?)),
                    None => Some(main),
                }
            }
        }
    }

    /// "zweieinhalb", "eineinhalb", "dreieinviertel": one word.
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
        let fraction = DATA.mixed_fractions[index];
        Some(format!(
            "{}{fraction}",
            self.cardinal_before_noun(whole, false)?
        ))
    }

    /// "neunzehnhundertfünfundsechzig", "tausendsechsundsechzig".
    fn year(&self, digits: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        if !(1100..=1999).contains(&n) {
            return self.cardinal(digits);
        }
        let high = self.cardinal(&(n / 100).to_string())?;
        let low = match n % 100 {
            0 => String::new(),
            low => self.cardinal(&low.to_string())?,
        };
        Some(format!("{high}hundert{low}"))
    }

    fn reads_as_year(&self, digits: &str) -> bool {
        digits.len() == 4
            && digits
                .parse()
                .is_ok_and(|n: u64| (1000..=1999).contains(&n))
    }

    fn time(&self, hours: u64, minutes: u64, _: bool) -> Option<String> {
        let hour = self.cardinal_before_noun(&hours.to_string(), false)?;
        Some(match minutes {
            0 => format!("{hour} Uhr"),
            m => format!("{hour} Uhr {}", self.cardinal(&m.to_string())?),
        })
    }

    /// "sechziger" for "60er", "neunzehnhundertsechzigern" for "1960ern", "Fünfer" for "5er".
    fn decade(&self, digits: &str, suffix: &str, _: &str, _: bool) -> Option<String> {
        if digits.is_empty() || digits.len() > 4 || digits.starts_with('0') {
            return None;
        }
        let number = if digits.len() == 4 {
            self.year(digits)?
        } else {
            self.cardinal(digits)?
        };
        Some(format!("{number}{suffix}"))
    }

    fn date(&self, day: u64, month: u64, year: &str, previous: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = self.ordinal_before_noun(&day.to_string(), previous, name)?;
        Some(format!("{day} {name} {}", self.year(year)?))
    }

    /// "Ludwig der Vierzehnte".
    fn regnal(&self, value: u64) -> Option<String> {
        let ordinal = self.ordinal(&value.to_string(), false)?;
        let mut chars = ordinal.chars();
        let first = chars.next()?.to_uppercase();
        Some(format!("der {first}{}", chars.as_str()))
    }
}
