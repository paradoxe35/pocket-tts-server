//! What the server can serve: the Kyutai models and their built-in voices, the languages of the
//! Africa TTS model, and the names OpenAI clients use for both.

/// A Kyutai model: its config name, language code and name, and the voice made for it.
pub struct KyutaiModel {
    pub id: &'static str,
    pub language: &'static str,
    pub language_name: &'static str,
    pub native_voice: &'static str,
}

pub const KYUTAI_LANGUAGES: &[KyutaiModel] = &[
    KyutaiModel {
        id: "english",
        language: "en",
        language_name: "English",
        native_voice: "alba",
    },
    KyutaiModel {
        id: "french",
        language: "fr",
        language_name: "French",
        native_voice: "estelle",
    },
    KyutaiModel {
        id: "german",
        language: "de",
        language_name: "German",
        native_voice: "juergen",
    },
    KyutaiModel {
        id: "portuguese",
        language: "pt",
        language_name: "Portuguese",
        native_voice: "rafael",
    },
    KyutaiModel {
        id: "italian",
        language: "it",
        language_name: "Italian",
        native_voice: "giovanni",
    },
    KyutaiModel {
        id: "spanish",
        language: "es",
        language_name: "Spanish",
        native_voice: "lola",
    },
    KyutaiModel {
        id: "dutch",
        language: "nl",
        language_name: "Dutch",
        native_voice: "daan",
    },
];

pub struct BuiltinVoice {
    pub id: &'static str,
    pub name: &'static str,
    pub language: &'static str,
    pub gender: &'static str,
    pub license: &'static str,
}

/// The 27 voices Kyutai ships, with the language of their recording and the licence of its
/// source, from https://huggingface.co/kyutai/tts-voices.
pub const BUILTIN_VOICES: &[BuiltinVoice] = &[
    BuiltinVoice {
        id: "alba",
        name: "Alba",
        language: "en",
        gender: "female",
        license: "CC-BY-4.0",
    },
    BuiltinVoice {
        id: "anna",
        name: "Anna",
        language: "en",
        gender: "female",
        license: "CC-BY-4.0",
    },
    BuiltinVoice {
        id: "azelma",
        name: "Azelma",
        language: "en",
        gender: "female",
        license: "CC-BY-4.0",
    },
    BuiltinVoice {
        id: "bill_boerst",
        name: "Bill Boerst",
        language: "en",
        gender: "male",
        license: "CC0-1.0",
    },
    BuiltinVoice {
        id: "caro_davy",
        name: "Caro Davy",
        language: "en",
        gender: "female",
        license: "CC0-1.0",
    },
    BuiltinVoice {
        id: "charles",
        name: "Charles",
        language: "en",
        gender: "male",
        license: "CC-BY-4.0",
    },
    BuiltinVoice {
        id: "cosette",
        name: "Cosette",
        language: "en",
        gender: "female",
        license: "CC-BY-NC-4.0",
    },
    BuiltinVoice {
        id: "eponine",
        name: "Eponine",
        language: "en",
        gender: "female",
        license: "CC-BY-4.0",
    },
    BuiltinVoice {
        id: "eve",
        name: "Eve",
        language: "en",
        gender: "female",
        license: "CC-BY-4.0",
    },
    BuiltinVoice {
        id: "fantine",
        name: "Fantine",
        language: "en",
        gender: "female",
        license: "CC-BY-4.0",
    },
    BuiltinVoice {
        id: "george",
        name: "George",
        language: "en",
        gender: "male",
        license: "CC-BY-4.0",
    },
    BuiltinVoice {
        id: "jane",
        name: "Jane",
        language: "en",
        gender: "female",
        license: "CC-BY-4.0",
    },
    BuiltinVoice {
        id: "jean",
        name: "Jean",
        language: "en",
        gender: "male",
        license: "CC-BY-NC-4.0",
    },
    BuiltinVoice {
        id: "javert",
        name: "Javert",
        language: "en",
        gender: "male",
        license: "CC0-1.0",
    },
    BuiltinVoice {
        id: "marius",
        name: "Marius",
        language: "en",
        gender: "male",
        license: "CC0-1.0",
    },
    BuiltinVoice {
        id: "mary",
        name: "Mary",
        language: "en",
        gender: "female",
        license: "CC-BY-4.0",
    },
    BuiltinVoice {
        id: "michael",
        name: "Michael",
        language: "en",
        gender: "male",
        license: "CC-BY-4.0",
    },
    BuiltinVoice {
        id: "paul",
        name: "Paul",
        language: "en",
        gender: "male",
        license: "CC-BY-4.0",
    },
    BuiltinVoice {
        id: "peter_yearsley",
        name: "Peter Yearsley",
        language: "en",
        gender: "male",
        license: "CC0-1.0",
    },
    BuiltinVoice {
        id: "stuart_bell",
        name: "Stuart Bell",
        language: "en",
        gender: "male",
        license: "CC0-1.0",
    },
    BuiltinVoice {
        id: "vera",
        name: "Vera",
        language: "en",
        gender: "female",
        license: "CC-BY-4.0",
    },
    BuiltinVoice {
        id: "estelle",
        name: "Estelle",
        language: "fr",
        gender: "female",
        license: "CC0-1.0",
    },
    BuiltinVoice {
        id: "juergen",
        name: "Jürgen",
        language: "de",
        gender: "male",
        license: "see the kyutai/pocket-tts model card",
    },
    BuiltinVoice {
        id: "rafael",
        name: "Rafael",
        language: "pt",
        gender: "male",
        license: "see the kyutai/pocket-tts model card",
    },
    BuiltinVoice {
        id: "giovanni",
        name: "Giovanni",
        language: "it",
        gender: "male",
        license: "CC0-1.0",
    },
    BuiltinVoice {
        id: "lola",
        name: "Lola",
        language: "es",
        gender: "female",
        license: "CC0-1.0",
    },
    BuiltinVoice {
        id: "daan",
        name: "Daan",
        language: "nl",
        gender: "male",
        license: "CC-BY-4.0",
    },
];

/// OpenAI's voice names and the built-in voice each one stands for. `alloy`, the default of
/// OpenAI's clients, takes the native voice of the model instead.
pub const OPENAI_VOICES: &[(&str, &str)] = &[
    ("alloy", "alba"),
    ("ash", "paul"),
    ("ballad", "george"),
    ("cedar", "michael"),
    ("coral", "jane"),
    ("echo", "jean"),
    ("fable", "charles"),
    ("marin", "mary"),
    ("nova", "eve"),
    ("onyx", "javert"),
    ("sage", "anna"),
    ("shimmer", "vera"),
    ("verse", "marius"),
];

/// Model names of OpenAI's speech API, accepted as other names of the model of the voice's
/// language, or of the default model.
pub const OPENAI_MODELS: &[&str] = &[
    "tts-1",
    "tts-1-hd",
    "gpt-4o-mini-tts",
    "gpt-4o-mini-tts-2025-03-20",
    "gpt-4o-mini-tts-2025-12-15",
    "pocket-tts",
];

pub fn is_openai_model(name: &str) -> bool {
    OPENAI_MODELS
        .iter()
        .any(|m| m.eq_ignore_ascii_case(name.trim()))
}

/// The Africa TTS model's languages, by ISO 639-3 code, sorted by name, the gender of the
/// language's voice, and that of its second voice (Bible readings, `voices/jw/`) when it has one.
/// The genders come from the speaker labels of `voices/voices.json` and from each recording's
/// pitch, formants and two speech classifiers (README, Africa TTS voices).
pub const AFRICA_LANGUAGES: &[(&str, &str, &str, Option<&str>)] = &[
    ("aha", "Ahanta", "male", None),
    ("ajg", "Aja", "male", None),
    ("amh", "Amharic", "female", Some("male")),
    ("bci", "Baoule", "male", None),
    ("bas", "Bassa (Cameroon)", "male", None),
    ("bsq", "Bassa (Liberia)", "male", None),
    ("pov", "Bissau Guinean Creole", "male", None),
    ("bum", "Boulou", "male", None),
    ("tso", "Changana (Mozambique)", "female", Some("male")),
    ("toi", "Chitonga", "male", None),
    ("tog", "Chitonga (Malawi)", "male", None),
    ("tum", "Chitumbuka", "male", None),
    ("yao", "Chiyao", "male", None),
    ("cjk", "Chokwe", "male", None),
    ("cce", "Chopi", "male", None),
    ("bem", "Cibemba", "male", None),
    ("nya", "Cinyanja", "female", Some("male")),
    ("dga", "Dagaare", "male", None),
    ("naq", "Damara", "male", None),
    ("ada", "Dangme", "male", None),
    ("din", "Dinka", "male", None),
    ("dua", "Douala", "male", None),
    ("bin", "Edo", "male", None),
    ("ewe", "Ewe", "male", None),
    ("ewo", "Ewondo", "male", None),
    ("fat", "Fante", "male", None),
    ("fon", "Fon", "male", None),
    ("gur", "Frafra", "male", None),
    ("gaa", "Ga", "male", None),
    ("toh", "Gitonga", "male", None),
    ("guw", "Gun", "male", None),
    ("gxx", "Guéré", "male", None),
    ("hau", "Hausa", "female", Some("male")),
    ("her", "Herero", "male", None),
    ("ibo", "Igbo", "female", Some("male")),
    ("iso", "Isoko", "male", None),
    ("dyu", "Jula", "male", None),
    ("kbp", "Kabiye", "male", None),
    ("kea", "Kabuverdianu", "female", None),
    ("kab", "Kabyle", "male", None),
    ("kam", "Kamba", "male", None),
    ("kik", "Kikuyu", "male", None),
    ("lub", "Kiluba", "male", None),
    ("kmb", "Kimbundu", "male", None),
    ("nnb", "Kinande", "male", None),
    ("kin", "Kinyarwanda", "female", Some("male")),
    ("run", "Kirundi", "female", Some("male")),
    ("kss", "Kisi", "male", None),
    ("sop", "Kisonge", "male", None),
    ("xpe", "Kpelle", "male", None),
    ("kri", "Krio", "male", None),
    ("leh", "Lenje", "male", None),
    ("lin", "Lingala", "male", None),
    ("lom", "Loma", "male", None),
    ("ngl", "Lomwe", "male", None),
    ("lug", "Luganda", "male", None),
    ("lun", "Lunda", "male", None),
    ("lue", "Luvale", "male", None),
    ("vmw", "Macua", "male", None),
    ("mgh", "Makhuwa-Meetto", "male", None),
    ("mlg", "Malagasy", "male", None),
    ("shr", "Mashi", "male", None),
    ("mfe", "Mauritian Creole", "male", None),
    ("mer", "Meru", "male", None),
    ("mos", "Mooré", "male", None),
    ("ndo", "Ndonga", "male", None),
    ("nba", "Ngangela", "male", None),
    ("ngb", "Ngbandi (Northern)", "male", None),
    ("nse", "Nsenga (Mozambique)", "male", None),
    ("nzi", "Nzema", "male", None),
    ("tll", "Otetela", "male", None),
    ("rng", "Ronga", "male", None),
    ("sag", "Sango", "male", None),
    ("sfw", "Sehwi", "male", None),
    ("seh", "Sena", "male", None),
    ("nso", "Sepedi", "female", Some("male")),
    ("sna", "Shona", "female", Some("male")),
    ("swh", "Swahili", "female", Some("male")),
    ("ssw", "Swati", "male", Some("male")),
    ("tir", "Tigrinya", "female", Some("female")),
    ("tiv", "Tiv", "male", None),
    ("tui", "Toupouri", "male", None),
    ("tsc", "Tshwa", "male", None),
    ("twi", "Twi", "female", Some("male")),
    ("umb", "Umbundu", "male", None),
    ("urh", "Urhobo", "male", None),
    ("ven", "Venda", "female", Some("male")),
    ("wol", "Wolof", "male", None),
    ("xho", "Xhosa", "female", Some("male")),
    ("daf", "Yacouba", "male", None),
    ("yor", "Yoruba", "female", Some("male")),
    ("zul", "Zulu", "female", Some("male")),
];

/// ISO 639-1 codes of the African languages that have one.
pub const AFRICA_ISO1: &[(&str, &str)] = &[
    ("am", "amh"),
    ("ee", "ewe"),
    ("ha", "hau"),
    ("ig", "ibo"),
    ("ki", "kik"),
    ("lg", "lug"),
    ("ln", "lin"),
    ("mg", "mlg"),
    ("ny", "nya"),
    ("rn", "run"),
    ("rw", "kin"),
    ("sg", "sag"),
    ("sn", "sna"),
    ("ss", "ssw"),
    ("sw", "swh"),
    ("ti", "tir"),
    ("ts", "tso"),
    ("tw", "twi"),
    ("ve", "ven"),
    ("wo", "wol"),
    ("xh", "xho"),
    ("yo", "yor"),
    ("zu", "zul"),
];

pub const AFRICA_NETWORK: &str = "africa";
pub const AFRICA_REVISION: &str = "579e914821800c461b72e06ee8c906aa6bd71b6e";

pub fn africa_g2p_source(code: &str) -> String {
    format!("hf://AfriSpeech/africa-tts/g2p/{code}.afg2p@{AFRICA_REVISION}")
}

pub fn africa_voice_source(code: &str, second: bool) -> String {
    let dir = if second { "voices/jw" } else { "voices" };
    format!("hf://AfriSpeech/africa-tts/{dir}/{code}.wav@{AFRICA_REVISION}")
}

/// What a model id of the API runs on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelSpec {
    pub id: String,
    /// The config the network loads from; Africa TTS languages share one.
    pub network: String,
    pub language: String,
    pub language_name: String,
    /// The ISO 639-3 code of its G2P table, for Africa TTS languages.
    pub g2p: Option<String>,
}

impl ModelSpec {
    pub fn is_africa(&self) -> bool {
        self.g2p.is_some()
    }
}

/// The models a `MODELS` entry names: a Kyutai config (`english`, `french_24l`, ...), a language
/// code or name, `africa` for every Africa TTS language, or `africa-<code>` for one.
pub fn expand_model(entry: &str, configs: &[&str]) -> Option<Vec<ModelSpec>> {
    let entry = entry.trim().to_lowercase();
    if entry == AFRICA_NETWORK {
        return Some(
            AFRICA_LANGUAGES
                .iter()
                .map(|(code, ..)| africa_spec(code))
                .collect(),
        );
    }
    resolve_model(&entry, configs).map(|spec| vec![spec])
}

/// The model a request's or a setting's name stands for, not counting OpenAI's model names.
pub fn resolve_model(name: &str, configs: &[&str]) -> Option<ModelSpec> {
    let name = name.trim().to_lowercase();
    if let Some(code) = name.strip_prefix("africa-") {
        let code = africa_code(code)?;
        return Some(africa_spec(code));
    }
    if let Some(m) = KYUTAI_LANGUAGES
        .iter()
        .find(|m| m.language == name || m.language_name.eq_ignore_ascii_case(&name))
    {
        return Some(kyutai_spec(m.id));
    }
    if name != AFRICA_NETWORK && configs.contains(&name.as_str()) {
        return Some(kyutai_spec(&name));
    }
    let code = africa_code(&name)?;
    Some(africa_spec(code))
}

fn africa_code(name: &str) -> Option<&'static str> {
    AFRICA_LANGUAGES
        .iter()
        .find(|(code, lang, ..)| *code == name || lang.eq_ignore_ascii_case(name))
        .map(|(code, ..)| *code)
        .or_else(|| {
            AFRICA_ISO1
                .iter()
                .find(|(iso1, _)| *iso1 == name)
                .map(|(_, code)| *code)
        })
}

fn kyutai_spec(config: &str) -> ModelSpec {
    let base = KYUTAI_LANGUAGES
        .iter()
        .find(|m| config.starts_with(m.id))
        .unwrap_or(&KYUTAI_LANGUAGES[0]);
    ModelSpec {
        id: config.to_string(),
        network: config.to_string(),
        language: base.language.to_string(),
        language_name: base.language_name.to_string(),
        g2p: None,
    }
}

fn africa_spec(code: &str) -> ModelSpec {
    let (code, name, ..) = AFRICA_LANGUAGES.iter().find(|(c, ..)| *c == code).unwrap();
    let language = AFRICA_ISO1
        .iter()
        .find(|(_, c)| c == code)
        .map_or(*code, |(iso1, _)| *iso1);
    ModelSpec {
        id: format!("africa-{code}"),
        network: AFRICA_NETWORK.to_string(),
        language: language.to_string(),
        language_name: name.to_string(),
        g2p: Some(code.to_string()),
    }
}

/// The native voice of a Kyutai model, by the language of its config.
pub fn native_voice(spec: &ModelSpec) -> String {
    match &spec.g2p {
        Some(code) => code.clone(),
        None => KYUTAI_LANGUAGES
            .iter()
            .find(|m| m.language == spec.language)
            .map_or("alba", |m| m.native_voice)
            .to_string(),
    }
}

/// A built-in voice of an Africa TTS language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AfricaVoice {
    pub id: String,
    pub name: String,
    pub gender: &'static str,
    pub source: String,
}

/// The built-in voices of an Africa TTS language: its own, and a second one for some.
pub fn africa_voices(code: &str) -> Vec<AfricaVoice> {
    let Some((code, name, gender, second)) = AFRICA_LANGUAGES.iter().find(|(c, ..)| *c == code)
    else {
        return Vec::new();
    };
    let mut voices = vec![AfricaVoice {
        id: code.to_string(),
        name: name.to_string(),
        gender,
        source: africa_voice_source(code, false),
    }];
    if let Some(gender) = second {
        voices.push(AfricaVoice {
            id: format!("{code}_2"),
            name: format!("{name} 2"),
            gender,
            source: africa_voice_source(code, true),
        });
    }
    voices
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIGS: &[&str] = &["english", "french", "french_24l", "english_7m_2026-10"];

    #[test]
    fn models_resolve_by_config_code_or_name() {
        assert_eq!(resolve_model("french", CONFIGS).unwrap().language, "fr");
        assert_eq!(resolve_model("FR", CONFIGS).unwrap().id, "french");
        assert_eq!(resolve_model("French", CONFIGS).unwrap().id, "french");
        let big = resolve_model("french_24l", CONFIGS).unwrap();
        assert_eq!(
            (big.network.as_str(), big.language.as_str()),
            ("french_24l", "fr")
        );
        assert_eq!(
            resolve_model("english_7m_2026-10", CONFIGS)
                .unwrap()
                .language,
            "en"
        );
        assert!(resolve_model("klingon", CONFIGS).is_none());
        assert!(resolve_model("tts-1", CONFIGS).is_none());
    }

    #[test]
    fn swahili_resolves_to_the_africa_network() {
        for name in ["africa-swh", "swh", "sw", "Swahili", "africa-sw"] {
            let spec = resolve_model(name, CONFIGS).unwrap_or_else(|| panic!("{name}"));
            assert_eq!(spec.id, "africa-swh");
            assert_eq!(spec.network, "africa");
            assert_eq!(spec.language, "sw");
            assert_eq!(spec.g2p.as_deref(), Some("swh"));
        }
    }

    #[test]
    fn africa_expands_to_92_languages() {
        let all = expand_model("africa", CONFIGS).unwrap();
        assert_eq!(all.len(), 92);
        assert!(all.iter().all(|m| m.network == "africa"));
        assert!(expand_model("africa-eng", CONFIGS).is_none());
    }

    #[test]
    fn native_voices_follow_the_language() {
        assert_eq!(
            native_voice(&resolve_model("french_24l", CONFIGS).unwrap()),
            "estelle"
        );
        assert_eq!(
            native_voice(&resolve_model("english", CONFIGS).unwrap()),
            "alba"
        );
        assert_eq!(native_voice(&resolve_model("sw", CONFIGS).unwrap()), "swh");
    }

    #[test]
    fn the_catalogs_are_consistent() {
        assert_eq!(BUILTIN_VOICES.len(), 27);
        for (_, voice) in OPENAI_VOICES {
            assert!(BUILTIN_VOICES.iter().any(|v| v.id == *voice), "{voice}");
        }
        for m in KYUTAI_LANGUAGES {
            assert!(BUILTIN_VOICES.iter().any(|v| v.id == m.native_voice));
        }
        assert_eq!(africa_voices("swh").len(), 2);
        assert_eq!(africa_voices("ada").len(), 1);
        assert_eq!(
            AFRICA_LANGUAGES
                .iter()
                .filter(|(.., second)| second.is_some())
                .count(),
            17
        );
        for (code, ..) in AFRICA_LANGUAGES {
            for voice in africa_voices(code) {
                assert!(["female", "male"].contains(&voice.gender), "{}", voice.id);
            }
        }
    }

    #[test]
    fn africa_voices_have_their_speakers_gender() {
        let gender = |id: &str| {
            let code = id.trim_end_matches("_2");
            africa_voices(code)
                .into_iter()
                .find(|v| v.id == id)
                .unwrap()
                .gender
        };
        assert_eq!(gender("swh"), "female");
        assert_eq!(gender("swh_2"), "male");
        assert_eq!(gender("tir_2"), "female");
        assert_eq!(gender("ssw"), "male");
        assert_eq!(gender("kea"), "female");
        assert_eq!(gender("lin"), "male");
        let female = AFRICA_LANGUAGES
            .iter()
            .flat_map(|(code, ..)| africa_voices(code))
            .filter(|v| v.gender == "female")
            .count();
        assert_eq!(female, 18);
    }
}
