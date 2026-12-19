//! French.

use crate::language::{
    BASIC, Currency, Data, Language, abbreviations, replace_last_word, starts_name, strip_zeros,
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
    short_months: &[
        ("janv", "janvier"),
        ("févr", "février"),
        ("fév", "février"),
        ("avr", "avril"),
        ("juil", "juillet"),
        ("sept", "septembre"),
        ("oct", "octobre"),
        ("nov", "novembre"),
        ("déc", "décembre"),
    ],
    short_weekdays: &[
        ("lun", "lundi"),
        ("mar", "mardi"),
        ("mer", "mercredi"),
        ("jeu", "jeudi"),
        ("ven", "vendredi"),
        ("sam", "samedi"),
        ("dim", "dimanche"),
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
        "Tél." => "Téléphone" Phrase, "tél." => "téléphone" Phrase,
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
    units: &[
        ("km/h", ["kilomètre par heure", "kilomètres par heure"]),
        ("m/s", ["mètre par seconde", "mètres par seconde"]),
        ("km²", ["kilomètre carré", "kilomètres carrés"]),
        ("m²", ["mètre carré", "mètres carrés"]),
        ("km", ["kilomètre", "kilomètres"]),
        ("cm", ["centimètre", "centimètres"]),
        ("mm", ["millimètre", "millimètres"]),
        ("mg", ["milligramme", "milligrammes"]),
        ("ml", ["millilitre", "millilitres"]),
        ("kg", ["kilogramme", "kilogrammes"]),
        ("m", ["mètre", "mètres"]),
        ("g", ["gramme", "grammes"]),
        ("l", ["litre", "litres"]),
        ("cl", ["centilitre", "centilitres"]),
        ("dl", ["décilitre", "décilitres"]),
        ("h", ["heure", "heures"]),
        ("min", ["minute", "minutes"]),
        ("s", ["seconde", "secondes"]),
        ("ms", ["milliseconde", "millisecondes"]),
        ("Ko", ["kilooctet", "kilooctets"]),
        ("Mo", ["mégaoctet", "mégaoctets"]),
        ("Go", ["gigaoctet", "gigaoctets"]),
        ("To", ["téraoctet", "téraoctets"]),
        ("KB", ["kilooctet", "kilooctets"]),
        ("kB", ["kilooctet", "kilooctets"]),
        ("MB", ["mégaoctet", "mégaoctets"]),
        ("GB", ["gigaoctet", "gigaoctets"]),
        ("TB", ["téraoctet", "téraoctets"]),
        ("MHz", ["mégahertz", "mégahertz"]),
        ("GHz", ["gigahertz", "gigahertz"]),
    ],
    abbreviated_units: &["min"],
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
    book_abbreviations: BOOK_ABBREVIATIONS,
    book_first_names: &[
        "Jon", "Jos", "Dan", "Isa", "Mat", "Mathieu", "Romain", "Matthew", "Mark", "Luke", "John",
        "Peter",
    ],
    first_names_before_times: true,
    citing_words: &["cf", "saint", "st"],
    articles: &["le", "la", "les", "l", "un", "une", "du", "des"],
    one_chapter_books: &["Jean"],
    numbered_books: &[
        ("Samuel", 2),
        ("Rois", 2),
        ("Chroniques", 2),
        ("Corinthiens", 2),
        ("Thessaloniciens", 2),
        ("Timothée", 2),
        ("Pierre", 2),
        ("Jean", 3),
    ],
    numbered_book_abbreviations: &[
        ("Sam", "Samuel"),
        ("Roi", "Rois"),
        ("Chron", "Chroniques"),
        ("Thess", "Thessaloniciens"),
        ("Thes", "Thessaloniciens"),
        ("Thés", "Thessaloniciens"),
        ("Tess", "Thessaloniciens"),
        ("Tim", "Timothée"),
        ("Thim", "Timothée"),
        ("Pier", "Pierre"),
    ],
    time_markers: &[
        "heures",
        "heure",
        "h",
        "du matin",
        "de l'après-midi",
        "de l’après-midi",
        "du soir",
    ],
    roman_words: &["vie", "vire"],
    elisions: &[
        "l", "d", "j", "m", "n", "s", "t", "c", "qu", "jusqu", "lorsqu", "puisqu", "quoiqu",
        "presqu",
    ],
    short_words: &[
        "de", "est", "je", "la", "le", "il", "pas", "que", "ne", "vous", "les", "un", "tu", "ce",
        "en", "une", "nous", "elle", "ai", "des", "et", "pour", "qu", "dans", "du", "qui", "me",
        "ils", "plus", "se", "suis", "au", "sont", "avec", "on", "tout", "ça", "son", "sur",
        "fait", "ont", "mon", "moi", "lui", "as", "si", "te", "être", "par", "sa", "ma", "avez",
        "bien", "très", "été", "dit", "veux", "mais", "es", "où", "ses", "êtes", "toi", "peut",
        "peux", "cela", "tous", "ici", "rien", "ton", "aime", "là", "même", "va", "deux", "leur",
        "sais", "mes", "dire", "peu", "sans", "aux", "vie", "ou", "faut", "trop", "ces", "ta",
        "voir", "vais", "fois", "bon", "déjà", "vu", "quoi", "père", "dois", "jour", "quel",
        "fais", "chez", "mère", "gens", "veut", "tes", "non", "mal", "cet", "soit", "vers", "eu",
        "pris", "hier", "pays", "eau", "vos", "air", "ans", "seul", "nuit", "doit", "nos", "sait",
        "peur", "soir", "mort", "sous", "dis", "amis", "fut", "puis", "aide", "eux", "ami", "sera",
        "sens", "nom", "ceci", "yeux", "part", "tête", "dû", "vas", "fils", "cœur", "ait", "idée",
        "Dieu", "bas", "pu", "main", "tôt", "mis", "dont", "café", "beau", "lire", "mot", "allé",
        "chat", "tard", "vite", "donc", "sûr", "dix", "sois", "vrai", "lit", "sœur", "ni", "vont",
        "ci", "mots", "ceux", "coup", "mois", "fort", "fête", "Noël", "vue", "venu", "vois", "oui",
        "côté", "fin", "tant", "font", "car", "cinq", "loin", "près", "âge", "film", "bois", "feu",
        "pain", "lu", "bus", "prix", "vit", "lieu", "fini", "midi", "vaut", "vin", "joue", "ciel",
        "prie", "rue", "mer", "gros", "amie", "faim", "tour", "vélo", "lait", "jeu", "long",
        "pied", "voix", "avis", "état", "cas", "rire", "prêt", "reçu", "thé", "unis", "œil",
        "aimé", "dès", "noir", "bras", "dur", "gare", "paix", "cent", "vent", "six", "plan",
        "rêve", "sac", "mets", "face", "bu", "aura", "fit", "mari", "agit", "vis", "haut", "robe",
        "cher", "roi", "rend", "sang", "bébé", "fou", "voit", "clé", "né", "dos", "parc", "fera",
        "huit", "mur", "soin", "tort", "an", "nez", "loi", "bout", "sept", "bons", "art", "bord",
        "but", "tel", "neuf", "volé", "or", "lune", "lis", "tué", "type", "lors", "vide", "fier",
        "sol", "goût", "sûre", "nord", "chef", "aidé", "fond", "œufs", "soi", "vécu", "pire",
        "tuer", "hors", "coin", "payé", "afin", "bain", "âme", "oh", "sort", "lac", "demi", "clés",
        "joie", "télé", "boit", "sent", "voie", "lève", "sert", "joué", "rose", "mit", "ayez",
        "met", "ah", "mise", "aie", "papa", "posé", "sud", "cru", "vol", "sauf", "faux", "prit",
        "dort", "lave", "irai", "eh", "su", "bleu", "peau", "soif", "site", "taxi", "nul", "pont",
        "plu", "sale", "eut", "île", "ira", "dure", "jeux", "riz", "tiré", "sors", "levé", "arme",
        "pose", "rôle", "date", "vert", "aies", "base", "fil", "pars", "cour", "aise", "page",
        "dame", "hâte", "fous", "agir", "plat", "fer", "truc", "mode", "raté", "toit", "née",
        "cul", "mien", "sel", "sage", "ours", "jeté", "doux", "jus", "tire", "bête", "vus", "club",
        "vend", "rues", "foi", "uns", "dors", "miel", "gars", "lavé", "tenu", "turc", "note",
        "fus", "loup", "âne", "noms", "œuf", "dise", "trou", "fume", "cou", "nage", "âgé", "lois",
        "mec", "web", "mène", "déçu", "vive", "perd", "tue", "ment", "tels", "suit", "juge",
        "côte", "gaz", "lion", "paie", "pot", "murs", "blé", "joli", "camp", "vint", "vole", "zoo",
        "con", "ravi", "sein", "dent", "vain", "don", "fuir", "créé", "doué", "nu", "rare", "alla",
        "noix", "bar", "port", "grec", "jure", "vase", "ri", "ivre", "rit", "bel", "vues", "rêvé",
        "test", "mine", "pâle", "bat", "acte", "foot", "put", "four", "zone", "prof", "bœuf",
        "mont", "abri", "hé", "lien", "onze", "tas", "arc", "maux", "aube", "hein", "épée", "banc",
        "ange", "réel", "gris", "file", "taux", "yens", "delà", "sexe", "tien", "sacs", "bol",
        "gère", "golf", "crie", "sec", "égal", "âgée", "lits", "sûrs", "agi", "subi", "vies",
        "code", "porc", "auto", "élu", "ose", "mai", "feux", "pèse", "jupe", "leva", "puni",
        "zéro", "ben", "crée", "boue", "ail", "viré", "mail", "aîné", "crié", "juin", "nés",
        "mens", "pull", "iras", "cri", "nus", "mecs", "pâte", "poli", "moto", "coq", "lent",
        "loué", "ski", "eût", "posa", "choc", "ras", "clef", "voté", "semé", "sain", "orge",
        "dira", "pure", "tués", "kilo", "défi", "nid", "eus", "jeta", "sers", "tape", "menu",
        "rage", "vote", "duré", "pur", "tais", "cuit", "roue", "saut", "ex", "fût", "pois", "luxe",
        "cité", "fumé", "eaux", "gay", "maïs", "mâle", "rang", "ris", "gré", "cuir", "rat", "cave",
        "fui", "cage", "coût", "sien", "gras", "fins", "mi", "pile", "rond", "liés", "pneu",
        "juif", "poil", "nié", "race", "amer", "hais", "cool", "seau", "paye", "nue", "cris",
        "irez", "août", "ère", "unes", "juré", "agis", "bal", "mêle", "rats", "kiwi", "pape",
        "jazz", "noyé", "garé", "cerf", "doté", "mers", "vœux", "rois", "fixe", "soie", "dîné",
        "laid", "mené", "pété", "vif", "visa", "quai", "gêne", "pue", "nagé", "mord", "naïf",
        "toux", "oses", "pic", "tapé", "sou", "crue", "osé", "âmes", "bite", "pipe", "brun",
        "airs", "îles", "chic", "cria", "prié", "cons", "onde", "bec", "fuit", "cédé", "rock",
        "gêné", "vise", "chou", "tuée", "foie", "clou", "fis", "nie", "foin", "secs", "noté",
        "aisé", "tira", "dut", "durs", "ver", "nier", "vice", "fine", "uni", "arts", "lié", "clin",
        "gelé", "cède", "lus", "vomi", "naît", "armé", "pus", "béni", "case", "pipi", "fout",
        "bref", "fric", "pion", "fixé", "rase", "filé", "pré", "vins", "ôter", "rasé", "bouc",
        "buts", "hall", "bac", "scie", "flux", "nues", "fan", "fie", "aida", "vidé", "fées", "pis",
        "bâti", "nana", "rusé", "cap", "âgés", "loue", "aire", "têtu", "muet", "revu", "ému",
        "pare", "veau", "sons", "coco", "sot", "pop", "bats", "nœud", "jury", "nées", "aile",
        "yoga", "tua", "sème", "tuez", "fac", "crus", "ôté", "bio", "fée", "pute", "rués", "dus",
        "vols", "rude", "lie", "yen", "coca", "pote", "ouïe", "dura", "rôti", "euro", "las",
        "star", "gâté", "loge", "cure", "exil", "plié", "cran", "rué", "gèle", "ânes", "gel",
        "stop", "écho", "abus", "dite", "via", "tint", "blog", "dons", "flic", "caca", "job",
        "net", "fuis", "roux", "rive", "mou", "hait", "col", "lut", "pôle", "abat", "pari", "tube",
        "ha", "liée", "tir", "eue", "salé", "sexy", "ôte", "vêtu", "clos", "coma", "aïe", "judo",
        "plie", "lacs", "lise", "crut", "rayé", "rate", "bloc", "ouï", "unir", "viol", "bée",
        "riez", "taxe", "tend", "bail", "lot", "lame", "dés", "jugé", "ruse", "omis", "oie", "mûr",
        "haïr", "dose", "paru", "sied", "élan", "loto", "sure", "fixa", "obéi", "pria", "mule",
        "pots", "char", "chié", "cire", "vœu", "relu", "oser", "sols", "pigé", "sali", "poux",
        "dupé", "fans", "rez", "joua", "suce", "haie", "oral", "mûre", "mare", "créa", "sut",
        "âges", "fiez", "lue", "bond", "gain", "mat", "ogre", "fur", "vola", "jet", "gai", "dîne",
        "nia", "bars", "mêlé", "pète", "coté", "gym", "pesé", "aigu", "tait", "nuls", "issu",
        "flot", "ôtez", "pair", "péri", "basé", "soûl", "soja", "erre", "rame", "Ève", "cube",
        "hôte", "pub", "fax", "osez", "apte", "nids", "grue", "gant", "euh", "çà", "ouf", "usé",
        "ego", "mû",
    ],
    acronyms: &["sa", "ce"],
    scale_symbols: &[
        ("k", ["", ""]),
        ("K", ["", ""]),
        ("M", ["million", "millions"]),
        ("Md", ["milliard", "milliards"]),
        ("Mds", ["milliard", "milliards"]),
        ("Mrd", ["milliard", "milliards"]),
        ("Mrds", ["milliard", "milliards"]),
    ],
    mixed_fractions: ["demi", "un tiers", "deux tiers", "un quart", "trois quarts"],
    expressions: &[
        ("24/7", "vingt-quatre sur sept"),
        ("50/50", "cinquante-cinquante"),
    ],
    times: "fois",
    times_after: ["fois", "fois"],
    by: "sur",
    comparisons: [
        "inférieur à",
        "supérieur à",
        "inférieur ou égal à",
        "supérieur ou égal à",
        "différent de",
    ],
    plus_minus: "plus ou moins",
    score_words: &[
        "gagné", "gagne", "gagnent", "perdu", "perd", "perdent", "victoire", "défaite", "battu",
        "battue", "battus", "bat", "battent", "score", "mené", "mène", "mènent", "menait",
        "impose", "imposé", "imposés", "emporte", "emporté", "nul",
    ],
    score_verbs: &["gagné", "gagne"],
    score_to: "à",
    ratio_words: &[
        "engrais",
        "npk",
        "ratio",
        "rapport",
        "proportion",
        "format",
        "échelle",
    ],
    ratio_to: "sur",
    of: "de",
    time_names: &["midi", "minuit"],
    quarters: &["T"],
    quarter: ["trimestre", ""],
    duration_words: &[
        "en", "durée", "dans", "pendant", "après", "temps", "chrono", "record", "couru", "duré",
    ],
    durations_after: &["record", "chrono"],
    indefinite_articles: &["un", "une"],
    postcodes: &["#####"],
    postcode_words: &["code postal", "cp"],
    id_words: &[
        "réf",
        "référence",
        "facture",
        "isbn",
        "dossier",
        "id",
        "identifiant",
        "contrat",
        "Compte",
        "Commande",
        "Client",
    ],
    number_words: &["n", "numéro"],
    code_words: &[
        "vol", "salle", "porte", "siège", "quai", "voie", "terminal", "chambre",
    ],
    list_words: &["ou"],
    phone_words: &["tél", "téléphone", "portable", "mobile", "fax", "appelez"],
    link_words: ["arobase", "point", "barre oblique", "tiret bas", "tiret"],
    hashtag: "hashtag",
    version: ["version", "point"],
    streets_before: &[
        ("av.", "avenue"),
        ("Av.", "avenue"),
        ("bd.", "boulevard"),
        ("Bd.", "boulevard"),
        ("bd", "boulevard"),
        ("Bd", "boulevard"),
        ("boul.", "boulevard"),
        ("Boul.", "boulevard"),
    ],
    street_links: &["de", "des", "du", "d", "la", "le", "les"],
    street_stops: &["J", "Jésus", "Pâques", "Noël"],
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
    "milliseconde",
    "millisecondes",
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

/// French names of the books of the Bible, before "3.16".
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
];

/// Their usual abbreviations and the names read for them, for "Jn 3.16".
const BOOK_ABBREVIATIONS: &[(&str, &str)] = &[
    ("Gn", "Genèse"),
    ("Gen", "Genèse"),
    ("Gén", "Genèse"),
    ("Ex", "Exode"),
    ("Exo", "Exode"),
    ("Exod", "Exode"),
    ("Lv", "Lévitique"),
    ("Lev", "Lévitique"),
    ("Lév", "Lévitique"),
    ("Nb", "Nombres"),
    ("Dt", "Deutéronome"),
    ("Deut", "Deutéronome"),
    ("Jos", "Josué"),
    ("Jg", "Juges"),
    ("Rt", "Ruth"),
    ("Sm", "Samuel"),
    ("Rs", "Rois"),
    ("Ch", "Chroniques"),
    ("Esd", "Esdras"),
    ("Né", "Néhémie"),
    ("Est", "Esther"),
    ("Jb", "Job"),
    ("Ps", "Psaume"),
    ("Pr", "Proverbes"),
    ("Prov", "Proverbes"),
    ("Ec", "Ecclésiaste"),
    ("Eccl", "Ecclésiaste"),
    ("Ct", "Cantique"),
    ("Es", "Ésaïe"),
    ("Esa", "Ésaïe"),
    ("Esaie", "Ésaïe"),
    ("Isa", "Ésaïe"),
    ("És", "Ésaïe"),
    ("Is", "Isaïe"),
    ("Jr", "Jérémie"),
    ("Jér", "Jérémie"),
    ("Jer", "Jérémie"),
    ("Lm", "Lamentations"),
    ("Ez", "Ézéchiel"),
    ("Eze", "Ézéchiel"),
    ("Ezé", "Ézéchiel"),
    ("Dn", "Daniel"),
    ("Dan", "Daniel"),
    ("Os", "Osée"),
    ("Jl", "Joël"),
    ("Am", "Amos"),
    ("Ab", "Abdias"),
    ("Jon", "Jonas"),
    ("Mi", "Michée"),
    ("Na", "Nahum"),
    ("Ha", "Habacuc"),
    ("So", "Sophonie"),
    ("Ag", "Aggée"),
    ("Za", "Zacharie"),
    ("Zach", "Zacharie"),
    ("Ml", "Malachie"),
    ("Mal", "Malachie"),
    ("Mt", "Matthieu"),
    ("Matt", "Matthieu"),
    ("Matth", "Matthieu"),
    ("Mat", "Matthieu"),
    ("Mathieu", "Matthieu"),
    ("Mc", "Marc"),
    ("Lc", "Luc"),
    ("Jn", "Jean"),
    ("Ac", "Actes"),
    ("Act", "Actes"),
    ("Rm", "Romains"),
    ("Rom", "Romains"),
    ("Romain", "Romains"),
    ("Ro.", "Romains"),
    ("Co", "Corinthiens"),
    ("Cor", "Corinthiens"),
    ("Ga", "Galates"),
    ("Gal", "Galates"),
    ("Ep", "Éphésiens"),
    ("Eph", "Éphésiens"),
    ("Éph", "Éphésiens"),
    ("Ph", "Philippiens"),
    ("Phil", "Philippiens"),
    ("Col", "Colossiens"),
    ("Th", "Thessaloniciens"),
    ("Tm", "Timothée"),
    ("Tt", "Tite"),
    ("Phm", "Philémon"),
    ("Hé", "Hébreux"),
    ("He", "Hébreux"),
    ("Hb", "Hébreux"),
    ("Héb", "Hébreux"),
    ("Heb", "Hébreux"),
    ("Hébr", "Hébreux"),
    ("Jc", "Jacques"),
    ("Pi", "Pierre"),
    ("Jd", "Jude"),
    ("Ap", "Apocalypse"),
    ("Apo", "Apocalypse"),
    ("Apoc", "Apocalypse"),
    // English names in French texts.
    ("Genesis", "Genèse"),
    ("Exodus", "Exode"),
    ("Matthew", "Matthieu"),
    ("Mark", "Marc"),
    ("Luke", "Luc"),
    ("John", "Jean"),
    ("Acts", "Actes"),
    ("Romans", "Romains"),
    ("Corinthians", "Corinthiens"),
    ("Galatians", "Galates"),
    ("Ephesians", "Éphésiens"),
    ("Philippians", "Philippiens"),
    ("Colossians", "Colossiens"),
    ("Thessalonians", "Thessaloniciens"),
    ("Hebrews", "Hébreux"),
    ("Peter", "Pierre"),
    ("Revelation", "Apocalypse"),
];

/// Whether `word` is a feminine noun that a number before it agrees with.
fn feminine_noun(word: &str) -> bool {
    FEMININE_NOUNS.contains(&word.to_lowercase().as_str())
}

/// Whether a spoken number is below two, after which French nouns stay singular ("1,5 mètre").
fn below_two(spoken: &str) -> bool {
    ["zéro", "un", "une"]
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

    /// The number of the département, then the other digits one by one: "soixante-quinze zéro zéro
    /// un", "zéro un zéro zéro zéro".
    fn postcode(&self, code: &str) -> Option<String> {
        let (department, rest) = code.split_at_checked(2)?;
        let department = if department.starts_with('0') {
            self.digits(department)?
        } else {
            self.cardinal(department)?
        };
        Some(format!("{department} {}", self.digits(rest)?))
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

    /// "première Jean", "deuxième Corinthiens": the epistles; and "premier Samuel", "deuxième
    /// Rois".
    fn numbered_book(&self, number: u64, book: &str) -> Option<String> {
        let feminine = !starts_name(book, &["Samuel", "Rois", "Chroniques", "Sm", "Rs", "Ch"]);
        Some(format!(
            "{} {book}",
            self.ordinal(&number.to_string(), feminine)?
        ))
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

    /// "un virgule cinq kilomètre", "deux kilomètres", "une heure", "un million de mètres": a
    /// number below two takes the singular, a decimal too (Académie française, OQLF).
    fn unit(&self, words: [&'static str; 2], int: &str, fraction: Option<&str>) -> Option<String> {
        let [one, many] = words;
        let number = match fraction {
            Some(fraction) => self.decimal(int, fraction)?,
            None => self.integer_before_unit(int, one)?,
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

    /// "deux et demi", and with a noun between "trois ans et demi", "deux heures et demie"; not
    /// with a word that is no noun ("3 et 1/2").
    fn mixed_number(
        &self,
        whole: &str,
        index: usize,
        noun: Option<&str>,
        _: &str,
    ) -> Option<String> {
        let fraction = DATA.mixed_fractions[index];
        let Some(noun) = noun else {
            return Some(format!("{} et {fraction}", self.cardinal(whole)?));
        };
        if NOT_NAMES.contains(&noun) {
            return None;
        }
        let fraction = if index == 0 && feminine_noun(noun) {
            "demie"
        } else {
            fraction
        };
        let number = match self.integer_before_word(whole, noun, "") {
            Some(number) => number,
            None => self.cardinal(whole)?,
        };
        Some(format!("{number} {noun} et {fraction}"))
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
