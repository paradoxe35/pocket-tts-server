//! Portuguese, spelled the Brazilian way (`dezesseis`, `dezenove`).

use crate::lang::es::{amount, is_regnal_name, regnal_gender};
use crate::lang::it::feminine_ordinal;
use crate::language::{BASIC, Currency, Data, Language, abbreviations, starts_name, strip_zeros};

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

/// Their usual abbreviations and the names read for them, for "Jo 3:16".
const BOOK_ABBREVIATIONS: &[(&str, &str)] = &[
    ("Gn", "Gênesis"),
    ("Êx", "Êxodo"),
    ("Ex", "Êxodo"),
    ("Lv", "Levítico"),
    ("Nm", "Números"),
    ("Dt", "Deuteronômio"),
    ("Js", "Josué"),
    ("Jz", "Juízes"),
    ("Rt", "Rute"),
    ("Sm", "Samuel"),
    ("Rs", "Reis"),
    ("Cr", "Crônicas"),
    ("Ed", "Esdras"),
    ("Ne", "Neemias"),
    ("Et", "Ester"),
    ("Sl", "Salmo"),
    ("Pv", "Provérbios"),
    ("Ec", "Eclesiastes"),
    ("Ct", "Cânticos"),
    ("Is", "Isaías"),
    ("Jr", "Jeremias"),
    ("Lm", "Lamentações"),
    ("Ez", "Ezequiel"),
    ("Dn", "Daniel"),
    ("Jl", "Joel"),
    ("Am", "Amós"),
    ("Ob", "Obadias"),
    ("Jn", "Jonas"),
    ("Mq", "Miqueias"),
    ("Hc", "Habacuque"),
    ("Sf", "Sofonias"),
    ("Ag", "Ageu"),
    ("Zc", "Zacarias"),
    ("Ml", "Malaquias"),
    ("Mt", "Mateus"),
    ("Mc", "Marcos"),
    ("Lc", "Lucas"),
    ("Jo", "João"),
    ("At", "Atos"),
    ("Rm", "Romanos"),
    ("Co", "Coríntios"),
    ("Cor", "Coríntios"),
    ("Gl", "Gálatas"),
    ("Ef", "Efésios"),
    ("Fp", "Filipenses"),
    ("Cl", "Colossenses"),
    ("Ts", "Tessalonicenses"),
    ("Tm", "Timóteo"),
    ("Tt", "Tito"),
    ("Fm", "Filemom"),
    ("Hb", "Hebreus"),
    ("Tg", "Tiago"),
    ("Pe", "Pedro"),
    ("Jd", "Judas"),
    ("Ap", "Apocalipse"),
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
    short_months: &[
        ("jan", "janeiro"),
        ("fev", "fevereiro"),
        ("mar", "março"),
        ("abr", "abril"),
        ("mai", "maio"),
        ("jun", "junho"),
        ("jul", "julho"),
        ("ago", "agosto"),
        ("set", "setembro"),
        ("out", "outubro"),
        ("nov", "novembro"),
        ("dez", "dezembro"),
    ],
    short_weekdays: &[
        ("seg", "segunda-feira"),
        ("ter", "terça-feira"),
        ("qua", "quarta-feira"),
        ("qui", "quinta-feira"),
        ("sex", "sexta-feira"),
        ("sáb", "sábado"),
        ("dom", "domingo"),
    ],
    short_month_words: &["set", "mar"],
    day_of: "de",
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
        "Tel." => "Telefone" Phrase,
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
    units: &[
        ("km/h", ["quilômetro por hora", "quilômetros por hora"]),
        ("m/s", ["metro por segundo", "metros por segundo"]),
        ("km²", ["quilômetro quadrado", "quilômetros quadrados"]),
        ("m²", ["metro quadrado", "metros quadrados"]),
        ("km", ["quilômetro", "quilômetros"]),
        ("cm", ["centímetro", "centímetros"]),
        ("mm", ["milímetro", "milímetros"]),
        ("mg", ["miligrama", "miligramas"]),
        ("ml", ["mililitro", "mililitros"]),
        ("kg", ["quilograma", "quilogramas"]),
        ("m", ["metro", "metros"]),
        ("g", ["grama", "gramas"]),
        ("l", ["litro", "litros"]),
        ("cl", ["centilitro", "centilitros"]),
        ("dl", ["decilitro", "decilitros"]),
        ("h", ["hora", "horas"]),
        ("min", ["minuto", "minutos"]),
        ("s", ["segundo", "segundos"]),
        ("seg", ["segundo", "segundos"]),
        ("ms", ["milissegundo", "milissegundos"]),
        ("KB", ["quilobyte", "quilobytes"]),
        ("kB", ["quilobyte", "quilobytes"]),
        ("MB", ["megabyte", "megabytes"]),
        ("GB", ["gigabyte", "gigabytes"]),
        ("TB", ["terabyte", "terabytes"]),
        ("MHz", ["mega-hertz", "mega-hertz"]),
        ("GHz", ["giga-hertz", "giga-hertz"]),
    ],
    abbreviated_units: &["min", "seg"],
    fractions: [
        "um meio",
        "um terço",
        "dois terços",
        "um quarto",
        "três quartos",
    ],
    duration_and: true,
    and: "e",
    plus: "mais",
    equals: "igual a",
    number_word: "número",
    about: "cerca de",
    section: ["parágrafo", "parágrafos"],
    books: BIBLE_BOOKS,
    book_abbreviations: BOOK_ABBREVIATIONS,
    book_first_names: &["Ed", "Jo"],
    one_chapter_books: &["João"],
    numbered_books: &[
        ("Samuel", 2),
        ("Reis", 2),
        ("Crônicas", 2),
        ("Crónicas", 2),
        ("Coríntios", 2),
        ("Tessalonicenses", 2),
        ("Timóteo", 2),
        ("Pedro", 2),
        ("João", 3),
    ],
    time_markers: &["horas", "hora", "h", "da manhã", "da tarde", "da noite"],
    roman_words: &["vi"],
    short_words: &[
        "de", "que", "não", "eu", "você", "um", "para", "se", "uma", "em", "ele", "com", "do",
        "está", "os", "por", "me", "da", "isso", "mais", "no", "ela", "as", "na", "tem", "como",
        "foi", "meu", "ao", "seu", "sua", "são", "eles", "nós", "mas", "casa", "ser", "vai", "te",
        "já", "aqui", "pode", "há", "dos", "quem", "nos", "bem", "vou", "onde", "era", "este",
        "esta", "quer", "ter", "nada", "ou", "ir", "acho", "tudo", "sei", "hoje", "sou", "dia",
        "das", "tão", "sabe", "anos", "lhe", "isto", "só", "vida", "seus", "esse", "até", "mim",
        "sem", "vez", "dele", "qual", "essa", "todo", "bom", "pelo", "fez", "novo", "pai", "três",
        "elas", "ver", "lo", "lá", "pela", "meus", "às", "faz", "dois", "algo", "nem", "será",
        "têm", "água", "mãe", "suas", "deve", "tu", "dela", "aos", "dias", "nome", "ano", "diz",
        "toda", "seja", "duas", "acha", "país", "fala", "Deus", "dar", "hora", "fui", "boa", "teu",
        "deu", "cada", "la", "fica", "café", "nova", "amor", "nas", "vi", "num", "fora", "medo",
        "vem", "pais", "vão", "mal", "sair", "tua", "numa", "viu", "ler", "cedo", "diga", "faça",
        "sim", "irmã", "sol", "vir", "meio", "teve", "fim", "dá", "jogo", "mesa", "rio", "veio",
        "lado", "sido", "tipo", "gato", "mora", "mão", "dez", "logo", "vê", "sala", "fiz", "vá",
        "eram", "alto", "trem", "tive", "mar", "luz", "pois", "lhes", "vejo", "si", "cama", "usar",
        "mãos", "devo", "mês", "ali", "cara", "amo", "frio", "és", "tal", "céu", "rua", "mil",
        "aula", "ouvi", "após", "vos", "falo", "aí", "dê", "saiu", "seis", "dor", "fome", "pé",
        "ama", "erro", "faço", "ti", "indo", "ar", "pão", "cor", "sete", "tens", "loja", "voz",
        "chá", "caso", "paz", "rei", "fogo", "ia", "azul", "irá", "cima", "vós", "meia", "vale",
        "pena", "come", "sul", "quis", "foto", "bolo", "além", "rico", "uns", "alta", "povo",
        "caiu", "quê", "fale", "pra", "bela", "vive", "for", "sob", "neve", "arte", "caro", "ouro",
        "teus", "avô", "vivo", "terá", "irei", "ovos", "copo", "lua", "chão", "cão", "oito",
        "pare", "iria", "moro", "boca", "lei", "bebê", "maçã", "pedi", "mau", "modo", "fato",
        "dito", "sono", "bons", "alma", "uso", "pés", "pior", "tio", "belo", "dei", "ruim", "boas",
        "peso", "li", "bola", "leva", "olha", "fico", "rir", "nele", "peça", "avó", "cães", "pôde",
        "táxi", "nove", "área", "lago", "virá", "pude", "ilha", "trás", "fará", "leve", "útil",
        "sede", "comi", "lê", "faca", "pôs", "eis", "leu", "umas", "cair", "doce", "sai", "toca",
        "pele", "real", "saia", "olho", "gelo", "som", "vim", "rosa", "amar", "duro", "olhe",
        "flor", "sopa", "cem", "toma", "voo", "bebe", "pôr", "ei", "ido", "arma", "má", "sal",
        "joga", "nela", "veja", "obra", "lixo", "tia", "cá", "ovo", "sofá", "quão", "rica", "ação",
        "aves", "vais", "peço", "mapa", "tome", "suco", "vêm", "cego", "liga", "asas", "ruas",
        "traz", "coma", "oh", "dói", "olá", "tuas", "abra", "abre", "par", "digo", "leia", "leão",
        "viva", "voar", "site", "dura", "base", "anda", "leis", "tê", "fila", "tais", "mel", "dou",
        "ah", "dado", "via", "solo", "teto", "nota", "gás", "lobo", "luta", "vês", "doze", "agir",
        "data", "né", "tire", "põe", "dão", "feio", "moda", "ex", "rede", "ora", "amam", "cai",
        "cadê", "mala", "dono", "saí", "fria", "cujo", "usam", "oi", "haja", "bebo", "tido",
        "maio", "mata", "rato", "pega", "irão", "abri", "anel", "pede", "urso", "zero", "dedo",
        "leio", "use", "neto", "avós", "moça", "usou", "voa", "saco", "óleo", "pego", "dama",
        "arco", "muda", "fé", "ave", "topo", "riu", "ouve", "cuja", "bar", "vaca", "ri", "ator",
        "sexo", "maus", "seca", "veem", "juiz", "raro", "lar", "fins", "cabo", "lava", "vela",
        "boi", "copa", "pré", "caça", "tira", "tema", "vaso", "raio", "más", "rios", "tomo",
        "tolo", "onze", "dera", "sois", "ouço", "pago", "face", "siga", "muro", "pó", "poço",
        "anjo", "gado", "ligo", "cena", "paga", "gata", "ódio", "juro", "cria", "tiro", "cega",
        "fio", "fiel", "ato", "bebi", "daí", "pura", "tá", "guia", "lia", "soa", "sons", "vier",
        "taxa", "bate", "uvas", "beba", "vila", "toco", "vaga", "jazz", "céus", "fuma", "tios",
        "lata", "sujo", "dará", "taça", "sê", "cabe", "feia", "ouça", "lido", "meta", "aço",
        "mães", "voto", "zona", "alvo", "fama", "moto", "suja", "dirá", "temo", "soma", "dava",
        "riso", "sumo", "luxo", "tela", "gol", "lama", "pesa", "fumo", "bobo", "atos", "reis",
        "peru", "bens", "seco", "Papa", "lave", "puro", "fino", "agiu", "levo", "roda", "fina",
        "bala", "onda", "gira", "nado", "voam", "pro", "raça", "capa", "alho", "rude", "seda",
        "grau", "crer", "iam", "caí", "move", "osso", "robô", "amou", "pau", "cruz", "nu", "amei",
        "neta", "sós", "mude", "cura", "fase", "bico", "rabo", "fita", "saio", "luar", "vire",
        "rumo", "dona", "vice", "ande", "gota", "vira", "dize", "bife", "mate", "baía", "ame",
        "nave", "íris", "sino", "voou", "erva", "deem", "peão", "cala", "gera", "bois", "colo",
        "nora", "ai", "pós", "suor", "dali", "fã", "dom", "ando", "vivi", "pneu", "saem", "luto",
        "rota", "tias", "piza", "rara", "pia", "raiz", "teme", "der", "ira", "giz", "lã", "rã",
        "ramo", "moço", "grão", "gay", "ida", "verá", "crê", "pera", "bebé", "mede", "galo",
        "hino", "neva", "age", "vens", "cale", "bata", "ria", "dita", "reta", "lavo", "gama",
        "Islã", "euro", "menu", "fuga", "alô", "eixo", "pato", "vovô", "pá", "dada", "hei", "mexa",
        "leem", "caos", "doar", "dó", "usei", "mota", "mato", "deva", "dose", "rãs", "gols",
        "ante", "lida", "caem", "luas", "boné", "ás", "crua", "voos", "late", "fãs", "pano",
        "ateu", "puxa", "arca", "fios", "fofo", "júri", "cru", "doer", "sebo", "irem", "selo",
        "foge", "reto", "vovó", "põem", "gole", "réu", "tô", "uva", "roxo", "nega", "papo", "doem",
        "azar", "amas", "piso", "sobe", "pus", "bote", "asa", "pães", "fada", "fixo", "coxa",
        "aja", "cume", "paus", "mera", "tevê", "ego", "lume", "seio", "fume", "mama", "pará",
        "zica", "babá", "joia", "sapo", "pico", "cera", "doou", "mudo", "mina", "ides", "vás",
        "mero", "eras", "flui", "fá", "coco", "foco", "cubo", "oral", "pipa", "revê", "asma",
        "bati", "nua", "orar", "ide", "pote", "soja", "ousa", "tubo", "teia", "iate", "dica",
        "jato", "riem", "mito", "usem", "dano", "viam", "saía", "visa", "cana", "erra", "remo",
        "tapa", "maré", "fede", "trai", "case", "nojo", "unir", "odor", "suma", "rolo", "puta",
        "faze", "óvni", "dás", "mete", "pisa", "teor", "atua", "noz", "ecrã", "pise", "fuja",
        "uau", "tese", "reza", "suba", "tupi", "bota", "véu", "elo", "caía", "jura", "tons",
        "cova", "nó", "xixi", "irás", "hão", "anão", "caia", "agem", "une", "saca", "gene", "sais",
        "doía", "pata", "dai", "mole", "soar", "lula", "alce", "duma", "eco", "ala", "ias", "mi",
        "eh", "vó",
    ],
    acronyms: &["ia"],
    scale_symbols: &[
        ("k", ["", ""]),
        ("K", ["", ""]),
        ("mi", ["milhão", "milhões"]),
        ("bi", ["bilhão", "bilhões"]),
        ("tri", ["trilhão", "trilhões"]),
    ],
    mixed_fractions: [
        "meio",
        "um terço",
        "dois terços",
        "um quarto",
        "três quartos",
    ],
    expressions: &[
        ("24/7", "vinte e quatro por sete"),
        ("50/50", "meio a meio"),
    ],
    times: "vezes",
    times_after: ["vez", "vezes"],
    by: "por",
    comparisons: [
        "menor que",
        "maior que",
        "menor ou igual a",
        "maior ou igual a",
        "diferente de",
    ],
    plus_minus: "mais ou menos",
    score_words: &[
        "venceu", "vence", "vencem", "ganhou", "ganha", "ganham", "perdeu", "perde", "perdem",
        "vitória", "derrota", "empate", "empatou", "placar", "goleou", "goleada",
    ],
    score_verbs: &["venceu", "ganhou", "vence"],
    score_to: "a",
    ratio_words: &["adubo", "npk", "proporção", "razão", "formato", "escala"],
    ratio_to: "para",
    of: "de",
    quarters: &["T"],
    quarter: ["trimestre", "de"],
    duration_words: &[
        "em", "após", "durante", "durou", "dura", "tempo", "recorde", "correu",
    ],
    durations_after: &["recorde"],
    indefinite_articles: &["um", "uma"],
    postcodes: &["#####-###", "####-###"],
    postcode_words: &["cep", "código postal"],
    id_words: &[
        "referência",
        "ref",
        "id",
        "isbn",
        "Pedido",
        "Conta",
        "Fatura",
        "Processo",
    ],
    number_words: &["n", "número"],
    code_words: &[
        "voo",
        "sala",
        "portão",
        "porta",
        "assento",
        "plataforma",
        "quarto",
        "terminal",
    ],
    list_words: &["ou"],
    phone_words: &["tel", "telefone", "telemóvel", "celular", "fax", "ligue"],
    link_words: ["arroba", "ponto", "barra", "underline", "hífen"],
    hashtag: "hashtag",
    version: ["versão", "ponto"],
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
    "xícara",
    "xícaras",
    "colher",
    "colheres",
    "libra",
    "libras",
    "onça",
    "onças",
    "polegada",
    "polegadas",
    "jarda",
    "jardas",
];

impl Language for Portuguese {
    fn data(&self) -> &'static Data {
        &DATA
    }

    /// "dois e meio", and before a feminine noun "duas e meia xícaras", "uma e meia horas".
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
            "meio" if feminine => (self.cardinal_feminine(whole)?, "meia"),
            fraction if feminine => (self.cardinal_feminine(whole)?, fraction),
            fraction => (self.cardinal(whole)?, fraction),
        };
        Some(format!("{number} e {fraction}"))
    }

    /// "primeira João", "segunda Coríntios", and "primeiro Samuel", "segundo Reis".
    fn numbered_book(&self, number: u64, book: &str) -> Option<String> {
        let feminine = !starts_name(
            book,
            &["Samuel", "Reis", "Crônicas", "Crónicas", "Sm", "Rs", "Cr"],
        );
        Some(format!(
            "{} {book}",
            self.ordinal(&number.to_string(), feminine)?
        ))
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

    fn month_year(&self, month: u64, year: &str) -> Option<String> {
        Some(format!(
            "{} de {}",
            self.month_name(month)?,
            self.year(year)?
        ))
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
