//! English: the reference language.

use crate::language::{BASIC, Data, Language, abbreviations, strip_zeros};

pub(crate) struct English;

/// The prepositions after which a quarter takes "the" ("in the third quarter").
const QUARTER_PREPOSITIONS: &[&str] = &[
    "in", "during", "for", "by", "since", "until", "from", "of", "over", "through", "before",
    "after",
];

/// The books of the Bible, for "John 3:16".
const BIBLE_BOOKS: &[&str] = &[
    "Genesis",
    "Exodus",
    "Leviticus",
    "Numbers",
    "Deuteronomy",
    "Joshua",
    "Judges",
    "Ruth",
    "Samuel",
    "Kings",
    "Chronicles",
    "Ezra",
    "Nehemiah",
    "Esther",
    "Job",
    "Psalm",
    "Psalms",
    "Proverbs",
    "Ecclesiastes",
    "Song",
    "Songs",
    "Solomon",
    "Isaiah",
    "Jeremiah",
    "Lamentations",
    "Ezekiel",
    "Daniel",
    "Hosea",
    "Joel",
    "Amos",
    "Obadiah",
    "Jonah",
    "Micah",
    "Nahum",
    "Habakkuk",
    "Zephaniah",
    "Haggai",
    "Zechariah",
    "Malachi",
    "Matthew",
    "Mark",
    "Luke",
    "John",
    "Acts",
    "Romans",
    "Corinthians",
    "Galatians",
    "Ephesians",
    "Philippians",
    "Colossians",
    "Thessalonians",
    "Timothy",
    "Titus",
    "Philemon",
    "Hebrews",
    "James",
    "Peter",
    "Jude",
    "Revelation",
    "Revelations",
];

/// Their usual abbreviations and the names read for them, for "Jn 3:16".
const BOOK_ABBREVIATIONS: &[(&str, &str)] = &[
    ("Dan", "Daniel"),
    ("Sam", "Samuel"),
    ("Phil", "Philippians"),
    ("Tim", "Timothy"),
    ("Gen", "Genesis"),
    ("Ex", "Exodus"),
    ("Exod", "Exodus"),
    ("Exo", "Exodus"),
    ("Lev", "Leviticus"),
    ("Num", "Numbers"),
    ("Deut", "Deuteronomy"),
    ("Deu", "Deuteronomy"),
    ("Josh", "Joshua"),
    ("Judg", "Judges"),
    ("Jdg", "Judges"),
    ("Kgs", "Kings"),
    ("Chr", "Chronicles"),
    ("Ezr", "Ezra"),
    ("Neh", "Nehemiah"),
    ("Esth", "Esther"),
    ("Ps", "Psalm"),
    ("Psa", "Psalm"),
    ("Prov", "Proverbs"),
    ("Eccl", "Ecclesiastes"),
    ("Ecc", "Ecclesiastes"),
    ("Isa", "Isaiah"),
    ("Jer", "Jeremiah"),
    ("Lam", "Lamentations"),
    ("Ezek", "Ezekiel"),
    ("Eze", "Ezekiel"),
    ("Hos", "Hosea"),
    ("Obad", "Obadiah"),
    ("Mic", "Micah"),
    ("Nah", "Nahum"),
    ("Hab", "Habakkuk"),
    ("Zeph", "Zephaniah"),
    ("Zep", "Zephaniah"),
    ("Hag", "Haggai"),
    ("Zech", "Zechariah"),
    ("Zec", "Zechariah"),
    ("Mal", "Malachi"),
    ("Matt", "Matthew"),
    ("Mat", "Matthew"),
    ("Mt", "Matthew"),
    ("Mk", "Mark"),
    ("Lk", "Luke"),
    ("Luk", "Luke"),
    ("Jn", "John"),
    ("Joh", "John"),
    ("Act", "Acts"),
    ("Rom", "Romans"),
    ("Cor", "Corinthians"),
    ("Gal", "Galatians"),
    ("Eph", "Ephesians"),
    ("Php", "Philippians"),
    ("Col", "Colossians"),
    ("Thess", "Thessalonians"),
    ("Phlm", "Philemon"),
    ("Heb", "Hebrews"),
    ("Jas", "James"),
    ("Pet", "Peter"),
    ("Rev", "Revelation"),
];

static DATA: Data = Data {
    n2words: "en",
    basic: false,
    decimal: '.',
    groups: &[','],
    point: "point",
    fraction_by_digit: true,
    minus: "minus",
    to: "to",
    percent: "percent",
    months: [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
    months_case_sensitive: true,
    short_months: &[
        ("Jan", "January"),
        ("Feb", "February"),
        ("Mar", "March"),
        ("Apr", "April"),
        ("Jun", "June"),
        ("Jul", "July"),
        ("Aug", "August"),
        ("Sept", "September"),
        ("Sep", "September"),
        ("Oct", "October"),
        ("Nov", "November"),
        ("Dec", "December"),
    ],
    short_weekdays: &[
        ("Mon", "Monday"),
        ("Tues", "Tuesday"),
        ("Tue", "Tuesday"),
        ("Wed", "Wednesday"),
        ("Thurs", "Thursday"),
        ("Thur", "Thursday"),
        ("Thu", "Thursday"),
        ("Fri", "Friday"),
        ("Sat", "Saturday"),
        ("Sun", "Sunday"),
    ],
    day_first: false,
    day_ordinal: true,
    time_words: &[
        "at",
        "by",
        "from",
        "until",
        "till",
        "to",
        "before",
        "after",
        "around",
        "about",
        "since",
        "and",
        "or",
        "between",
        "past",
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
        "sunday",
    ],
    ordinal_suffixes: &["st", "nd", "rd", "th"],
    counting_nouns: &[
        "chapter", "part", "volume", "vol", "act", "book", "phase", "section", "article", "title",
        "type", "class", "stage", "level", "episode", "season", "psalm", "war",
    ],
    century: "century",
    abbreviations: abbreviations![
        "Tel." => "Telephone" Phrase,
        "Mrs." => "Missus" Title, "Mrs" => "Missus" Title, "Mr." => "Mister" Title,
        "Mr" => "Mister" Title, "Ms." => "Miz" Title, "Dr." => "Doctor" Title,
        "Prof." => "Professor" Title, "St." => "Saint" Title, "Nos." => "numbers" Number,
        "No." => "number" Number, "Apt." => "apartment" Number, "Apt" => "apartment" Number,
        "Ste." => "suite" Number, "vs." => "versus" Phrase, "e.g." => "for example" Phrase,
        "i.e." => "that is" Phrase, "etc." => "et cetera" PhraseEnd,
    ],
    currencies: [
        ["euro", "euros", "cent", "cents"],
        ["dollar", "dollars", "cent", "cents"],
        ["pound", "pounds", "penny", "pence"],
        ["CFA franc", "CFA francs", "", ""],
    ],
    scales: &["thousand", "million", "billion", "trillion"],
    degrees: ["degree", "degrees"],
    bare_degrees: true,
    units: &[
        ("km/h", ["kilometer per hour", "kilometers per hour"]),
        ("m/s", ["meter per second", "meters per second"]),
        ("km²", ["square kilometer", "square kilometers"]),
        ("m²", ["square meter", "square meters"]),
        ("km", ["kilometer", "kilometers"]),
        ("cm", ["centimeter", "centimeters"]),
        ("mm", ["millimeter", "millimeters"]),
        ("mg", ["milligram", "milligrams"]),
        ("ml", ["milliliter", "milliliters"]),
        ("kg", ["kilogram", "kilograms"]),
        ("m", ["meter", "meters"]),
        ("g", ["gram", "grams"]),
        ("l", ["liter", "liters"]),
        ("cl", ["centiliter", "centiliters"]),
        ("dl", ["deciliter", "deciliters"]),
        ("h", ["hour", "hours"]),
        ("hr", ["hour", "hours"]),
        ("hrs", ["hour", "hours"]),
        ("min", ["minute", "minutes"]),
        ("mins", ["minute", "minutes"]),
        ("s", ["second", "seconds"]),
        ("sec", ["second", "seconds"]),
        ("secs", ["second", "seconds"]),
        ("ms", ["millisecond", "milliseconds"]),
        ("sq ft", ["square foot", "square feet"]),
        ("sq mi", ["square mile", "square miles"]),
        ("ft", ["foot", "feet"]),
        ("in", ["inch", "inches"]),
        ("mi", ["mile", "miles"]),
        ("mph", ["mile per hour", "miles per hour"]),
        ("mpg", ["mile per gallon", "miles per gallon"]),
        ("lb", ["pound", "pounds"]),
        ("lbs", ["pound", "pounds"]),
        ("oz", ["ounce", "ounces"]),
        ("KB", ["kilobyte", "kilobytes"]),
        ("kB", ["kilobyte", "kilobytes"]),
        ("MB", ["megabyte", "megabytes"]),
        ("GB", ["gigabyte", "gigabytes"]),
        ("TB", ["terabyte", "terabytes"]),
        ("MHz", ["megahertz", "megahertz"]),
        ("GHz", ["gigahertz", "gigahertz"]),
    ],
    abbreviated_units: &[
        "min", "mins", "sec", "secs", "hr", "hrs", "ft", "in", "mi", "sq ft", "sq mi", "lb", "lbs",
        "oz",
    ],
    fractions: [
        "one half",
        "one third",
        "two thirds",
        "one quarter",
        "three quarters",
    ],
    and: "and",
    plus: "plus",
    equals: "equals",
    number_word: "number",
    about: "about",
    section: ["section", "sections"],
    books: BIBLE_BOOKS,
    book_abbreviations: BOOK_ABBREVIATIONS,
    book_first_names: &["Dan", "Sam", "Phil", "Tim", "Josh", "Matt"],
    one_chapter_books: &["John"],
    numbered_books: &[
        ("Samuel", 2),
        ("Kings", 2),
        ("Chronicles", 2),
        ("Corinthians", 2),
        ("Thessalonians", 2),
        ("Timothy", 2),
        ("Peter", 2),
        ("John", 3),
    ],
    numbered_book_abbreviations: &[("Chron", "Chronicles")],
    time_markers: &[
        "a.m.",
        "p.m.",
        "a.m",
        "p.m",
        "am",
        "pm",
        "o'clock",
        "o’clock",
    ],
    capitalized: &["i"],
    capitals_after_number: &["am", "pm"],
    short_words: &[
        "the", "to", "that", "you", "is", "he", "in", "of", "and", "was", "do", "it", "she", "for",
        "have", "be", "we", "me", "this", "his", "they", "are", "with", "on", "what", "my", "can",
        "not", "know", "her", "at", "said", "has", "like", "your", "as", "did", "him", "want",
        "will", "had", "how", "all", "from", "go", "by", "were", "one", "if", "time", "out", "an",
        "up", "very", "told", "get", "who", "here", "when", "been", "but", "why", "no", "so",
        "just", "us", "good", "need", "more", "got", "help", "than", "tell", "now", "them", "let",
        "some", "see", "back", "much", "our", "only", "come", "too", "take", "or", "home", "won",
        "into", "any", "say", "does", "day", "make", "many", "work", "went", "way", "lot", "last",
        "knew", "new", "made", "life", "well", "over", "car", "off", "long", "done", "love",
        "left", "down", "sure", "am", "able", "find", "eat", "two", "room", "look", "used", "give",
        "man", "saw", "put", "talk", "next", "ever", "away", "even", "buy", "old", "says", "took",
        "came", "stay", "must", "live", "may", "book", "both", "dog", "hope", "year", "feel",
        "most", "job", "gave", "yet", "same", "ask", "stop", "hard", "door", "try", "its", "own",
        "read", "best", "soon", "call", "week", "keep", "name", "bad", "each", "play", "late",
        "seen", "use", "lost", "felt", "care", "few", "food", "kind", "else", "idea", "such",
        "big", "then", "wait", "days", "win", "plan", "mind", "wish", "hear", "open", "busy",
        "seem", "cold", "also", "bed", "met", "city", "high", "girl", "once", "wife", "face",
        "hand", "eyes", "bit", "show", "nice", "meet", "far", "pay", "true", "ago", "walk", "fun",
        "gone", "end", "easy", "died", "God", "bus", "word", "son", "ran", "cat", "hurt", "head",
        "turn", "hair", "part", "boy", "five", "sick", "fell", "four", "free", "men", "ate",
        "kept", "town", "park", "glad", "kids", "fire", "run", "full", "set", "game", "rain",
        "tree", "guy", "born", "red", "hot", "real", "hate", "mean", "sat", "war", "team", "goes",
        "fast", "move", "half", "dead", "ten", "gets", "paid", "near", "swim", "rich", "road",
        "cut", "die", "safe", "side", "dark", "age", "sent", "rest", "six", "sun", "hit", "baby",
        "past", "kill", "sing", "news", "air", "sit", "body", "fish", "hour", "wine", "fine",
        "wear", "mom", "tea", "trip", "less", "lose", "yes", "song", "area", "guys", "mine",
        "blue", "snow", "milk", "deal", "poor", "test", "box", "miss", "dogs", "cry", "lie",
        "cost", "mad", "sea", "dad", "law", "ice", "shot", "kiss", "pain", "case", "nor", "quit",
        "beer", "key", "sell", "fall", "pick", "upon", "bag", "pass", "cake", "hold", "land",
        "ones", "kid", "cook", "eye", "top", "wall", "boss", "fix", "hat", "held", "date", "send",
        "cup", "mark", "fear", "shut", "save", "list", "bank", "sky", "wash", "sad", "huge",
        "line", "grew", "oh", "cats", "wind", "meat", "feet", "art", "exam", "deep", "tall", "gun",
        "fact", "sold", "king", "ride", "sign", "self", "oil", "desk", "shop", "warm", "ship",
        "keys", "gift", "boys", "seat", "ill", "coat", "act", "cars", "hide", "ring", "eggs",
        "ball", "lied", "moon", "grow", "film", "cool", "bike", "wore", "gas", "join", "low",
        "woke", "arm", "bill", "lake", "due", "bird", "beat", "view", "form", "cute", "step",
        "wake", "main", "eats", "none", "fly", "foot", "bear", "calm", "type", "sex", "arms",
        "bar", "club", "add", "hang", "boat", "risk", "card", "fit", "tent", "post", "pool",
        "legs", "leg", "fat", "lead", "joke", "lots", "ways", "jail", "slow", "fair", "text",
        "jobs", "hid", "ivy", "skin", "soup", "lies", "gold", "star", "lend", "hell", "suit",
        "path", "tie", "bath", "lady", "rock", "uses", "nose", "rent", "sort", "luck", "race",
        "flat", "rice", "loud", "heat", "taxi", "mess", "drop", "shy", "mood", "dry", "till",
        "meal", "pen", "hey", "evil", "Lord", "farm", "soul", "pair", "west", "feed", "fool",
        "roof", "rude", "wet", "band", "goal", "wood", "lay", "led", "cash", "duty", "size",
        "lack", "whom", "salt", "wise", "rid", "bet", "shit", "thou", "vote", "wild", "rule",
        "nine", "army", "spot", "weak", "math", "hung", "joy", "rose", "sang", "lazy", "thy",
        "lock", "hall", "ugly", "east", "mail", "ears", "camp", "lift", "rise", "hole", "data",
        "ex", "wide", "cops", "owe", "fed", "golf", "map", "note", "per", "fuck", "zoo", "soft",
        "runs", "gate", "neck", "diet", "pull", "page", "laid", "rate", "drug", "onto", "hill",
        "dare", "fail", "role", "term", "okay", "flew", "cave", "draw", "aunt", "fan", "loss",
        "task", "site", "thin", "sees", "rang", "jump", "bite", "hire", "gay", "ear", "sons",
        "ends", "hug", "fill", "flag", "drew", "dear", "noon", "yeah", "fake", "rare", "seek",
        "harm", "gym", "mum", "male", "cell", "yen", "toys", "egg", "poem", "Jews", "laws", "edge",
        "push", "pack", "goat", "iron", "yard", "sand", "lent", "lips", "thee", "sale", "owns",
        "blew", "bags", "pet", "sir", "ass", "figs", "dust", "mall", "asks", "tiny", "June", "jam",
        "sofa", "copy", "debt", "pray", "rope", "pie", "tied", "bell", "belt", "rush", "van",
        "sink", "pot", "lit", "worn", "dish", "nuts", "burn", "earn", "hi", "hero", "pity", "pale",
        "fate", "tax", "weed", "liar", "dawn", "nap", "grab", "mass", "blow", "ages", "pink",
        "lion", "toy", "wolf", "warn", "tail", "odd", "code", "obey", "deaf", "grey", "aid",
        "mask", "tend", "deny", "rode", "dumb", "firm", "cows", "file", "pond", "pure", "July",
        "soap", "gain", "cow", "ski", "poet", "rely", "oven", "ruin", "cast", "roll", "sake",
        "bomb", "vain", "gods", "thus", "doll", "knee", "cafe", "bush", "link", "kick", "deer",
        "row", "raw", "swam", "trap", "bat", "gray", "pig", "web", "puts", "cap", "bowl", "soil",
        "jazz", "vast", "tip", "ease", "fond", "loan", "acts", "base", "junk", "lawn", "tour",
        "bone", "fog", "corn", "herd", "vase", "chat", "bees", "cop", "café", "tire", "ah", "bars",
        "app", "fig", "exit", "lamp", "damn", "mud", "barn", "ours", "tool", "crew", "shoe",
        "cups", "fox", "tear", "fuel", "guns", "pork", "pays", "dung", "holy", "cab", "menu",
        "sore", "fled", "zero", "beef", "aim", "eve", "dirt", "pipe", "pop", "fans", "tank", "flu",
        "tone", "cure", "wave", "wow", "sits", "mid", "era", "envy", "cage", "tore", "nail",
        "buys", "mix", "wing", "wars", "coin", "mile", "pace", "bent", "ewe", "tap", "log", "sets",
        "rage", "owes", "shed", "maid", "tune", "hats", "wins", "bare", "root", "twin", "tape",
        "bark", "pets", "bug", "palm", "hike", "mice", "visa", "pigs", "flow", "Arab", "pan",
        "gang", "ties", "hers", "duck", "spy", "jar", "lab", "chef", "fork", "sin", "hunt", "dies",
        "dug", "zone", "mere", "wipe", "stew", "torn", "frog", "bee", "skip", "sum", "port",
        "butt", "sour", "wool", "hath", "load", "coal", "jerk", "cope", "rat", "acid", "seed",
        "dig", "host", "ripe", "drag", "wig", "bore", "bald", "yell", "imam", "Pope", "pub",
        "unit", "rack", "tale", "user", "beg", "lets", "clue", "bake", "pole", "nest", "leaf",
        "jury", "fame", "fur", "sank", "tons", "verb", "tidy", "plus", "pile", "silk", "iced",
        "ink", "unto", "boil", "ye", "wire", "prey", "fits", "horn", "gear", "bond", "bow", "via",
        "Jew", "net", "ban", "bay", "chip", "tag", "dull", "pour", "crap", "bugs", "ton", "blog",
        "gaze", "ups", "arts", "slip", "ants", "sip", "wrap", "heal", "yoga", "hood", "sail",
        "toes", "coma", "dump", "mild", "beds", "sue", "soda", "prom", "rats", "plot", "item",
        "poop", "vice", "aged", "cult", "oak", "fist", "mug", "gum", "pin", "bend", "cuts", "scar",
        "lid", "bull", "dick", "toe", "crop", "lap", "bin", "tips", "hook", "ham", "jet", "wage",
        "bass", "core", "sexy", "sung", "mate", "hint", "pee", "ad", "dyed", "porn", "deck",
        "leak", "neat", "icy", "rug", "navy", "tide", "urge", "grip", "bury", "keen", "huh",
        "sack", "melt", "eyed", "pens", "spa", "inch", "flee", "peel", "lip", "tube", "owed",
        "bye", "fund", "dude", "peak", "lamb", "apt", "cane", "rob", "fold", "fry", "pine", "folk",
        "bats", "foul", "tech", "pear", "hut", "bold", "lung", "odds", "sigh", "lean", "tub",
        "pill", "pit", "gap", "guts", "fee", "hen", "chin", "suck", "cola", "rays", "rape", "slid",
        "spit", "sins", "ray", "owl", "piss", "bang", "rear", "slim", "dove", "boot", "idle",
        "cozy", "gulf", "dye", "adds", "crow", "oat", "tray", "dorm", "vet", "stir", "pro", "hail",
        "lane", "tyre", "sub", "lest", "hast", "coke", "pony", "sew", "ha", "bulb", "cent", "cart",
        "tin", "chew", "kit", "hay", "toll", "dive", "vest", "dam", "knit", "scam", "cans", "vary",
        "drum", "kite", "rank", "snap", "clay", "mode", "glow", "flip", "rod", "knot", "jaw",
        "oral", "bolt", "hits", "damp", "slap", "plug", "nut", "bun", "chop", "worm", "ego",
        "numb", "wink", "sued", "tram", "deed", "spin", "axe", "seal", "euro", "rust", "mat",
        "calf", "maps", "seas", "cock", "tomb", "zip", "fart", "rail", "gut", "mow", "raft",
        "kilo", "pose", "buck", "comb", "loaf", "dim", "pawn", "cord", "sped", "rash", "bait",
        "peed", "aims", "bra", "sole", "ward", "rip", "con", "wept", "fuss", "odor", "ache", "rub",
        "stem", "amid", "afar", "nerd", "glue", "ribs", "pots", "ox", "fare", "slam", "ash", "wax",
        "tuna", "bail", "fees", "buns", "uh", "eh", "mend", "gown", "bid", "pier", "rap", "wit",
        "hare", "auto", "bits", "punk", "tens", "mist", "lick", "pint", "nosy", "bunk", "hens",
        "mule", "pad", "robe", "toss", "disk", "dire", "heck", "oath", "beam", "myth", "cube",
        "monk", "dice", "lame", "sow", "sock", "rung", "pump", "cape", "mill", "void", "ant",
        "reef", "meow", "mock", "halt", "peas", "dusk", "bump", "coup", "mama", "mute", "oboe",
        "stab", "lump", "flea", "owls", "slut", "loo", "echo", "tofu", "bum", "nick", "ax", "fort",
        "noun", "avid", "spat", "crab", "hmm", "solo", "tan", "leap", "dial", "roar", "jog",
        "apes", "atom", "grin", "ally", "lava", "lily", "mini", "pat", "mob", "spun", "pies",
        "woe", "heir", "fuse", "hip", "wasp", "ma", "dose", "trek", "rum", "rows", "nod", "clip",
        "brat", "bro", "limo", "surf", "mint", "riot", "quiz", "apps", "inn", "curb", "bud", "awe",
        "icon", "whip", "fade", "epic", "axis", "sunk", "vine", "plum", "dock", "lo", "peer",
        "rot", "dip", "duke", "span", "skis", "nude", "trim", "den", "bean", "hub", "weep", "dash",
        "lens", "sane", "caps", "ewes", "fax", "yawn", "pod", "foam", "dot", "bulk", "soy", "spam",
        "vibe", "elf", "moss", "mold", "lush", "fury", "dew", "mop", "alas", "wary", "buzz",
        "limp", "um", "oxen", "disc", "err", "heel", "harp", "brim", "hop", "loop", "tow", "yo",
        "womb", "knob", "peek", "vile", "pal", "lime", "lone", "brag", "moor", "meds", "fir",
        "grim", "ark", "ace", "eel", "ugh", "ow", "arc", "yep", "ape", "elk", "ion", "oft", "oar",
        "opt", "ore", "aha", "ere", "yea", "aye", "pa", "aw", "elm", "aah", "ooh", "ado", "orb",
        "ebb", "oaf", "ire", "don't", "didn't", "it's", "isn't", "can't", "he's", "you're",
        "wasn't", "won't", "that's", "she's", "we're", "let's", "what's", "aren't", "they're",
        "he'd", "you'll", "you've", "we'll", "hasn't", "you'd", "we've", "she'd", "they'd",
        "he'll", "who's", "it'll", "hadn't", "they'll", "they've", "she'll", "we'd", "here's",
        "how's",
    ],
    acronyms: &["us", "it", "who", "pa", "or", "ad", "ups", "ma", "sat"],
    scale_symbols: &[
        ("k", ["", ""]),
        ("K", ["", ""]),
        ("M", ["million", "million"]),
        ("m", ["million", "million"]),
        ("mn", ["million", "million"]),
        ("B", ["billion", "billion"]),
        ("bn", ["billion", "billion"]),
        ("T", ["trillion", "trillion"]),
        ("tn", ["trillion", "trillion"]),
    ],
    mixed_fractions: [
        "a half",
        "a third",
        "two thirds",
        "a quarter",
        "three quarters",
    ],
    expressions: &[("24/7", "twenty-four seven"), ("50/50", "fifty-fifty")],
    times: "times",
    times_after: ["time", "times"],
    by: "by",
    comparisons: [
        "is less than",
        "is greater than",
        "is less than or equal to",
        "is greater than or equal to",
        "is not equal to",
    ],
    plus_minus: "plus or minus",
    score_words: &[
        "won", "win", "wins", "winning", "lost", "lose", "loses", "losing", "loss", "beat",
        "beats", "beating", "defeated", "defeat", "defeats", "victory", "lead", "leads", "led",
        "leading", "trail", "trails", "trailed", "trailing", "score", "scored", "drew", "draw",
        "tie", "tied",
    ],
    score_verbs: &["won", "wins", "win"],
    score_to: "to",
    ratio_words: &[
        "npk",
        "fertilizer",
        "fertiliser",
        "ratio",
        "ratios",
        "aspect",
        "odds",
        "scale",
        "proportion",
        "format",
    ],
    ratio_to: "to",
    of: "of",
    day_halves: &["a.m.", "p.m.", "a.m", "p.m", "am", "pm"],
    time_names: &["noon", "midnight"],
    quarters: &["Q"],
    quarter: ["quarter", "of"],
    decade_suffixes: &["'s", "’s", "s"],
    decade_words: &[
        "the", "their", "his", "her", "my", "your", "our", "its", "early", "mid", "late",
    ],
    duration_words: &[
        "in", "took", "takes", "take", "ran", "run", "runs", "finished", "finish", "for", "after",
        "lasted", "lasts", "time", "times", "record",
    ],
    durations_after: &["long", "record"],
    indefinite_articles: &["a", "an"],
    postcodes: &["#####-####", "#####"],
    postcode_words: &["zip", "zip code", "zipcode", "postcode", "postal code"],
    regions: &[
        "AL", "AK", "AZ", "AR", "CA", "CO", "CT", "DE", "DC", "FL", "GA", "HI", "ID", "IL", "IN",
        "IA", "KS", "KY", "LA", "ME", "MD", "MA", "MI", "MN", "MS", "MO", "MT", "NE", "NV", "NH",
        "NJ", "NM", "NY", "NC", "ND", "OH", "OK", "OR", "PA", "RI", "SC", "SD", "TN", "TX", "UT",
        "VT", "VA", "WA", "WV", "WI", "WY", "PR",
    ],
    id_words: &[
        "id",
        "account",
        "ref",
        "reference",
        "invoice",
        "isbn",
        "serial",
        "ticket",
        "booking",
        "confirmation",
        "tracking",
        "policy",
        "customer",
        "Order",
    ],
    number_words: &["no", "number"],
    code_words: &["flight", "room", "gate", "seat", "platform", "terminal"],
    list_words: &["or", "through", "thru"],
    phone_words: &[
        "phone",
        "tel",
        "telephone",
        "call",
        "dial",
        "text",
        "fax",
        "mobile",
        "cell",
    ],
    extensions: &["ext.", "ext", "x"],
    extension: "extension",
    link_words: ["at", "dot", "slash", "underscore", "dash"],
    hashtag: "hashtag",
    version: ["version", "point"],
    streets_after: &[
        ("St", "Street"),
        ("Ave", "Avenue"),
        ("Blvd", "Boulevard"),
        ("Rd", "Road"),
        ("Dr", "Drive"),
        ("Ln", "Lane"),
        ("Ct", "Court"),
        ("Pkwy", "Parkway"),
    ],
    ..BASIC
};

impl Language for English {
    fn data(&self) -> &'static Data {
        &DATA
    }

    fn ordinal_with_suffix(&self, digits: &str, suffix: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        let expected = match (n % 10, n % 100) {
            (_, 11..=13) => "th",
            (1, _) => "st",
            (2, _) => "nd",
            (3, _) => "rd",
            _ => "th",
        };
        (suffix == expected).then(|| self.ordinal(digits, false))?
    }

    /// "nineteen sixty-five", "nineteen oh five", "twenty twenty-four"; 2000 to 2009 are
    /// "two thousand eight".
    fn year(&self, digits: &str) -> Option<String> {
        let n: u64 = strip_zeros(digits).parse().ok()?;
        if !((1100..=1999).contains(&n) || (2010..=2099).contains(&n)) {
            return self.cardinal(digits);
        }
        let high = self.cardinal(&(n / 100).to_string())?;
        let low = n % 100;
        Some(match low {
            0 => format!("{high} hundred"),
            1..=9 => format!("{high} oh {}", self.cardinal(&low.to_string())?),
            _ => format!("{high} {}", self.cardinal(&low.to_string())?),
        })
    }

    fn reads_as_year(&self, digits: &str) -> bool {
        digits.len() == 4
            && digits
                .parse()
                .is_ok_and(|n: u64| (1100..=2099).contains(&n))
    }

    fn amount_cents(&self, main: &str, cents: &str, minor: &str) -> String {
        format!("{main} and {cents} {minor}")
    }

    fn time(&self, hours: u64, minutes: u64, _: bool) -> Option<String> {
        let hour = self.cardinal(&hours.to_string())?;
        let m = minutes.to_string();
        Some(match minutes {
            0 if hours <= 12 => format!("{hour} o'clock"),
            0 => format!("{hour} hundred"),
            1..=9 => format!("{hour} oh {}", self.cardinal(&m)?),
            _ => format!("{hour} {}", self.cardinal(&m)?),
        })
    }

    fn date(&self, day: u64, month: u64, year: &str, _: &str) -> Option<String> {
        let name = self.month_name(month)?;
        let day = self.ordinal(&day.to_string(), false)?;
        Some(format!("{name} {day}, {}", self.year(year)?))
    }

    /// "sixty-six" after "nineteen sixty-five" ("1965-66"), and the whole year in a new century
    /// ("1999-00").
    fn short_year(&self, year: &str, digits: &str) -> Option<String> {
        if digits == "00" {
            return self.year(year);
        }
        self.cardinal(digits)
    }

    /// "nineteen sixties", "the nineties", "'60s": a decade from 1100 to 2090, or of two digits
    /// when sure or after one of `Data::decade_words` ("in their 20s"), so that "45s" or "wait
    /// 30s" stay as written.
    fn decade(&self, digits: &str, _: &str, previous: &str, sure: bool) -> Option<String> {
        let n: u64 = digits.parse().ok()?;
        if !n.is_multiple_of(10) {
            return None;
        }
        let spoken = match digits.len() {
            4 if (1100..=2090).contains(&n) => self.year(digits)?,
            2 if (10..=90).contains(&n)
                && (sure
                    || DATA
                        .decade_words
                        .contains(&previous.to_lowercase().as_str())) =>
            {
                self.cardinal(digits)?
            }
            _ => return None,
        };
        Some(match spoken.strip_suffix('y') {
            Some(head) => format!("{head}ies"),
            None => format!("{spoken}s"),
        })
    }

    /// "third quarter of twenty twenty-four", and "the third quarter" after a preposition ("in Q3
    /// 2024"), not after a determiner or a name ("this Q3 2024", "Apple's Q3 2024").
    fn quarter(&self, number: u64, year: &str, previous: &str) -> Option<String> {
        let quarter = format!(
            "{} quarter of {}",
            self.ordinal(&number.to_string(), false)?,
            self.year(year)?
        );
        if QUARTER_PREPOSITIONS.contains(&previous.to_lowercase().as_str()) {
            Some(format!("the {quarter}"))
        } else {
            Some(quarter)
        }
    }

    /// "Henry the eighth". "I" alone is never a number in English.
    fn roman(&self, value: u64, previous: &str, letters: usize) -> Option<String> {
        if letters == 1 && value == 1 {
            return None;
        }
        let lower = previous.to_lowercase();
        if DATA.counting_nouns.contains(&lower.as_str()) {
            return self.cardinal(&value.to_string());
        }
        let is_name = previous.chars().next().is_some_and(char::is_uppercase);
        if !is_name || letters < 2 || value > 39 {
            return None;
        }
        Some(format!("the {}", self.ordinal(&value.to_string(), false)?))
    }
}
