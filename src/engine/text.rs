//! Port of `pocket_tts/models/text_chunking.py`: turning a text prompt into the chunks the model
//! generates one at a time.
//!
//! The model is trained on single sentences, so long inputs are split on sentence boundaries and
//! regrouped into chunks that fit `max_tokens`.

use anyhow::{Result, bail};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

pub trait TextTokenizer {
    fn encode(&self, text: &str) -> Result<Vec<u32>>;
    fn decode(&self, tokens: &[u32]) -> Result<String>;
}

impl TextTokenizer for crate::engine::tokenizer::Tokenizer {
    fn encode(&self, text: &str) -> Result<Vec<u32>> {
        crate::engine::tokenizer::Tokenizer::encode(self, text)
    }

    fn decode(&self, tokens: &[u32]) -> Result<String> {
        crate::engine::tokenizer::Tokenizer::decode(self, tokens)
    }
}

/// The text options of a model config.
#[derive(Debug, Clone)]
pub struct TextOptions {
    pub pad_with_spaces_for_short_inputs: bool,
    pub remove_semicolons: bool,
    pub append_terminal_punctuation: bool,
    pub capitalize_first_letter: bool,
    pub lowercase_split_capitals: bool,
    pub keep_capitals: BTreeSet<String>,
    pub replace_characters: BTreeMap<char, String>,
}

impl TextOptions {
    pub fn from_config(config: &crate::engine::config::Config) -> Self {
        let replace_characters = config
            .replace_characters
            .iter()
            .map(|(key, value)| {
                (
                    key.chars().next().unwrap(),
                    value.clone().unwrap_or_default(),
                )
            })
            .collect();
        Self {
            pad_with_spaces_for_short_inputs: config.pad_with_spaces_for_short_inputs,
            remove_semicolons: config.remove_semicolons,
            append_terminal_punctuation: config.append_terminal_punctuation,
            capitalize_first_letter: config.capitalize_first_letter,
            lowercase_split_capitals: config.lowercase_split_capitals,
            keep_capitals: config.keep_capitals.iter().cloned().collect(),
            replace_characters,
        }
    }
}

/// Python's `" ".join(text.split())`.
fn collapse_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Python's `re.sub(r"([.!?…])\s*[,;:]", r"\1", text)`: deleted quotes leave
/// '"Hi?", she said' as 'Hi?, she said', which reads as a sentence end followed by a stray comma;
/// keep the sentence mark only.
fn drop_punctuation_after_sentence_end(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        out.push(c);
        i += 1;
        if matches!(c, '.' | '!' | '?' | '\u{2026}') {
            let mut j = i;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && matches!(chars[j], ',' | ';' | ':') {
                i = j + 1;
            }
        }
    }
    out
}

/// Returns the prepared text and a guess of the frames to generate after the end of speech.
pub fn prepare_text_prompt(text: &str, options: &TextOptions) -> Result<(String, usize)> {
    let mut text = text.trim().to_string();
    if !options.replace_characters.is_empty() {
        let translated: String = text
            .chars()
            .map(|c| match options.replace_characters.get(&c) {
                Some(replacement) => replacement.clone(),
                None => c.to_string(),
            })
            .collect();
        text = drop_punctuation_after_sentence_end(&collapse_whitespace(&translated));
    }
    if text.is_empty() {
        bail!("Text prompt cannot be empty")
    }
    text = text.replace(['\n', '\r'], " ").replace("  ", " ");
    if options.remove_semicolons {
        text = text.replace(';', ",");
    }
    let number_of_words = text.split_whitespace().count();
    let frames_after_eos_guess = if number_of_words <= 4 { 3 } else { 1 };

    // Make sure it starts with an uppercase letter, after any opening quotes or brackets
    // ('"hello," she said' -> '"Hello," she said'). Only meaningful for orthographies that have
    // case; see the config's capitalize_first_letter.
    if options.capitalize_first_letter {
        let start = text.len() - text.trim_start_matches(|c| OPENERS.contains(c)).len();
        let (openers, rest) = text.split_at(start);
        let mut chars = rest.chars();
        if let Some(first) = chars.next()
            && !first.is_uppercase()
        {
            text = format!("{openers}{}{}", first.to_uppercase(), chars.as_str());
        }
    }

    if options.append_terminal_punctuation {
        text = ensure_terminal_punctuation(&text);
    }

    // The model does not perform well when there are very few tokens, so we can add empty spaces
    // at the beginning to increase the token count.
    if options.pad_with_spaces_for_short_inputs && text.split_whitespace().count() < 5 {
        text = format!("{}{text}", " ".repeat(8));
    }

    Ok((text, frames_after_eos_guess))
}

const TERMINAL_PUNCTUATION: &str = ".!?\u{2026}";
const WEAK_PUNCTUATION: &str = ",;:-\u{2013}\u{2014}";
const CLOSERS: &str = "\"'\u{201d}\u{2019})]\u{bb}";
const OPENERS: &str = "\"'\u{201c}\u{2018}([\u{ab}";

/// Make sure the prompt ends with sentence-final punctuation.
///
/// The model is trained on sentences that end with a period, a question mark or an exclamation
/// mark. Without one, the last word is often mispronounced or repeated. Text that already ends
/// with one, possibly followed by closing quotes or brackets, is left alone. A trailing comma,
/// colon or dash is replaced by a period. Anything else gets a period appended after the closing
/// quote or bracket.
fn ensure_terminal_punctuation(text: &str) -> String {
    let core = text.trim_end_matches(|c| CLOSERS.contains(c) || c == ' ');
    let closers = text[core.len()..].trim();
    match core.chars().last() {
        None => text.to_string(),
        Some(last) if TERMINAL_PUNCTUATION.contains(last) => text.to_string(),
        Some(last) if WEAK_PUNCTUATION.contains(last) => {
            let core = core.trim_end_matches(|c| WEAK_PUNCTUATION.contains(c) || c == ' ');
            format!("{core}.{closers}")
        }
        Some(_) => format!("{text}."),
    }
}

/// Whether the word starting at `start` follows a sentence end: the text start, a blank line, or
/// `.!?…`, with whitespace, quotes or brackets in between.
fn starts_sentence(chars: &[char], start: usize) -> bool {
    let mut k = start;
    let mut line_breaks = 0;
    while k > 0
        && (chars[k - 1].is_whitespace()
            || OPENERS.contains(chars[k - 1])
            || CLOSERS.contains(chars[k - 1]))
    {
        if chars[k - 1] == '\n' {
            line_breaks += 1;
        }
        k -= 1;
    }
    line_breaks >= 2 || k == 0 || TERMINAL_PUNCTUATION.contains(chars[k - 1])
}

/// The tokens of `word` alone, as inside a sentence, without the special tokens.
fn word_pieces(
    tokenizer: &dyn TextTokenizer,
    word: &str,
    special_tokens: &HashSet<u32>,
) -> Result<Vec<u32>> {
    Ok(tokenizer
        .encode(word)?
        .into_iter()
        .filter(|t| !special_tokens.contains(t))
        .collect())
}

/// `pieces` without a leading bare space marker ("esprit" -> ['▁', 'esprit'] -> ['esprit']).
fn without_bare_space(tokenizer: &dyn TextTokenizer, pieces: &[u32]) -> Result<Vec<u32>> {
    if pieces.len() > 1 && tokenizer.decode(&pieces[..1])?.trim().is_empty() {
        return Ok(pieces[1..].to_vec());
    }
    Ok(pieces.to_vec())
}

/// Whether the tokenizer reads `word` better in lowercase: it knows the lowercase word as one
/// token and splits the capitalized one ("Corps" -> ['▁Cor', 'p', 's'], "corps" -> ['▁corps']),
/// or it splits the lowercase word in fewer pieces ("Naissances" -> ['▁Na', 'iss', 'ances'],
/// "naissances" -> ['▁', 'naiss', 'ances']). A leading bare space marker is not a piece, and a
/// capital spelled in bytes counts as one ("Ève" -> ['▁', '<0xC3>', '<0x88>', 've']).
fn reads_better_in_lowercase(
    tokenizer: &dyn TextTokenizer,
    word: &str,
    special_tokens: &HashSet<u32>,
) -> Result<bool> {
    let capitalized = word_pieces(tokenizer, word, special_tokens)?;
    let lowercase = word_pieces(tokenizer, &word.to_lowercase(), special_tokens)?;
    if lowercase.len() == 1 && capitalized.len() > 1 {
        return Ok(true);
    }
    let capitalized = without_bare_space(tokenizer, &capitalized)?;
    let lowercase = without_bare_space(tokenizer, &lowercase)?;
    // A partial UTF-8 sequence may fail to decode: the capital is not complete yet.
    let Some(first_pieces) = (1..=capitalized.len()).find(|&end| {
        tokenizer
            .decode(&capitalized[..end])
            .is_ok_and(|first| !first.trim().is_empty() && !first.contains('\u{fffd}'))
    }) else {
        return Ok(false);
    };
    Ok(lowercase.len() + first_pieces - 1 < capitalized.len())
}

/// Lowercase the capitalized words inside a sentence that the tokenizer reads better in lowercase
/// (see `reads_better_in_lowercase`): "dans ce Corps" -> "dans ce corps", where "Corps" would be
/// read with its "s". The tokenizer is the dictionary, so names it knows ("Christ", "Jésus") and
/// capitalized words it knows whole ("Dieu") are kept, and so are the words of `keep`, names whose
/// lowercase is another word ("Lot"), and words joined to a neighbour ("Saint-Esprit", "l'Agneau").
fn lowercase_split_capitals(
    text: &str,
    tokenizer: &dyn TextTokenizer,
    keep: &BTreeSet<String>,
) -> Result<String> {
    let chars: Vec<char> = text.chars().collect();
    let special_tokens: HashSet<u32> = tokenizer.encode("")?.into_iter().collect();
    let mut decisions: HashMap<String, bool> = HashMap::new();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_alphabetic() {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && chars[i].is_alphabetic() {
            i += 1;
        }
        let word: String = chars[start..i].iter().collect();
        let capitalized = i - start >= 2
            && chars[start].is_uppercase()
            && chars[start + 1..i].iter().all(|c| c.is_lowercase());
        let before = match start.checked_sub(1).map(|p| chars[p]) {
            Some(c) if c.is_whitespace() => Some(start),
            Some(c) if OPENERS.contains(c) && start >= 2 && chars[start - 2].is_whitespace() => {
                Some(start - 1)
            }
            _ => None,
        };
        let joined = chars.get(i).is_some_and(|&c| {
            !(c.is_whitespace()
                || TERMINAL_PUNCTUATION.contains(c)
                || CLOSERS.contains(c) && !matches!(c, '\'' | '\u{2019}')
                || matches!(c, ',' | ';' | ':'))
        });
        let candidate = capitalized
            && !joined
            && !keep.contains(&word)
            && before.is_some_and(|before| !starts_sentence(&chars, before));
        if !candidate {
            out.push_str(&word);
            continue;
        }
        let lower = word.to_lowercase();
        let split = match decisions.get(&word) {
            Some(&split) => split,
            None => {
                let split = reads_better_in_lowercase(tokenizer, &word, &special_tokens)?;
                decisions.insert(word.clone(), split);
                split
            }
        };
        out.push_str(if split { &lower } else { &word });
    }
    Ok(out)
}

/// Abbreviations that always precede a name or an example, never end a sentence.
const TITLES: [&str; 9] = [
    "Mr.", "Mrs.", "Ms.", "Dr.", "Prof.", "Rev.", "vs.", "e.g.", "i.e.",
];

/// Whether the punctuation right before `segment_start_idx` does not end a sentence or clause: it
/// is followed by a letter or digit without a space ("3.14", "3,14" with a decimal comma,
/// "1,000", "4 p.m.", "www.kyutai.org"), or it ends a title that precedes a name ("Dr. Miller").
/// Only the tokens next to the boundary are decoded, as in Python.
fn is_inner_punctuation(
    tokens: &[u32],
    segment_start_idx: usize,
    tokenizer: &dyn TextTokenizer,
) -> Result<bool> {
    let after: Vec<char> = tokenizer
        .decode(&tokens[segment_start_idx - 1..=segment_start_idx])?
        .chars()
        .collect();
    if after.len() >= 2 && after[1].is_alphanumeric() {
        return Ok(true);
    }
    let window_start = segment_start_idx.saturating_sub(6);
    let window = tokenizer.decode(&tokens[window_start..segment_start_idx])?;
    let words: Vec<&str> = window.split_whitespace().collect();
    // The first word of the window may be cut, unless the window starts the text.
    Ok(words
        .last()
        .is_some_and(|w| TITLES.contains(w) && (words.len() > 1 || window_start == 0)))
}

/// Whether `text` ends on a decimal number, possibly followed by punctuation or symbols, as in
/// "... a fee of $822.95," or "... de 822,95 €," (Python's `\d[.,]\d+\W*$`).
fn ends_with_decimal_number(text: &str) -> bool {
    let core = text.trim_end_matches(|c: char| !(c.is_alphanumeric() || c == '_'));
    let decimals = core.trim_end_matches(|c: char| c.is_numeric());
    let mut rest = decimals.chars().rev();
    decimals.len() < core.len()
        && matches!(rest.next(), Some('.' | ','))
        && rest.next().is_some_and(char::is_numeric)
}

/// A closing quote can span several byte tokens; bound the lookahead so the check stays linear.
const MAX_CLOSER_TOKENS: usize = 8;

/// Where the segment starting at `segment_start_idx` should really start: after the closing quotes
/// and brackets that directly follow the punctuation, as in "“Stop.”" or "(quietly.)", so that
/// they stay with their sentence. A closer made of byte tokens only counts once it decodes
/// completely; a closer preceded by a space opens the next sentence and is left alone.
fn skip_closers(
    tokens: &[u32],
    segment_start_idx: usize,
    tokenizer: &dyn TextTokenizer,
) -> Result<usize> {
    let punctuation = tokenizer.decode(&tokens[segment_start_idx - 1..segment_start_idx])?;
    let mut start = segment_start_idx;
    let stop = tokens.len().min(segment_start_idx + MAX_CLOSER_TOKENS);
    for end in segment_start_idx + 1..=stop {
        // A partial UTF-8 sequence may fail to decode: the closer is not complete yet.
        let Ok(window) = tokenizer.decode(&tokens[segment_start_idx - 1..end]) else {
            continue;
        };
        let after = window.get(punctuation.len()..).unwrap_or("");
        if after.is_empty()
            || after
                .chars()
                .any(|c| !(CLOSERS.contains(c) || c == '\u{fffd}'))
        {
            break;
        }
        if !after.contains('\u{fffd}') {
            start = end;
        }
    }
    Ok(start)
}

/// Token indices where the text should be split. Each consecutive pair of the result delimits a
/// segment, the first is always 0 and the last `tokens.len()`.
fn find_boundary_indices(
    tokens: &[u32],
    boundary_tokens: &[u32],
    inner_tokenizer: Option<&dyn TextTokenizer>,
) -> Result<Vec<usize>> {
    let boundary_set: HashSet<u32> = boundary_tokens.iter().copied().collect();
    let mut indices = vec![0];
    let mut previous_was_boundary = false;
    for (idx, token) in tokens.iter().enumerate() {
        if boundary_set.contains(token) {
            previous_was_boundary = true;
            continue;
        }
        if previous_was_boundary {
            let is_inner = match inner_tokenizer {
                Some(tokenizer) => is_inner_punctuation(tokens, idx, tokenizer)?,
                None => false,
            };
            if !is_inner {
                let start = match inner_tokenizer {
                    Some(tokenizer) => skip_closers(tokens, idx, tokenizer)?,
                    None => idx,
                };
                if start < tokens.len() {
                    indices.push(start);
                }
            }
        }
        previous_was_boundary = false;
    }
    indices.push(tokens.len());
    Ok(indices)
}

fn segments_from_boundaries(
    tokens: &[u32],
    boundaries: &[usize],
    tokenizer: &dyn TextTokenizer,
) -> Result<Vec<(usize, String)>> {
    boundaries
        .windows(2)
        .map(|w| Ok((w[1] - w[0], tokenizer.decode(&tokens[w[0]..w[1]])?)))
        .collect()
}

/// The tokens of `text` without the first one, which carries the leading space marker.
fn marker_tokens(tokenizer: &dyn TextTokenizer, text: &str) -> Result<Vec<u32>> {
    Ok(tokenizer.encode(text)?.into_iter().skip(1).collect())
}

pub fn split_into_best_sentences(
    tokenizer: &dyn TextTokenizer,
    text_to_generate: &str,
    max_tokens: usize,
    options: &TextOptions,
) -> Result<Vec<String>> {
    let lowercased;
    let text_to_generate = if options.lowercase_split_capitals {
        lowercased = lowercase_split_capitals(text_to_generate, tokenizer, &options.keep_capitals)?;
        &lowercased
    } else {
        text_to_generate
    };
    let (text, _) = prepare_text_prompt(text_to_generate, options)?;
    let text = text.trim();
    let tokens = tokenizer.encode(text)?;

    let end_of_sentence_tokens = marker_tokens(tokenizer, ".!...?")?;
    let sentence_boundaries =
        find_boundary_indices(&tokens, &end_of_sentence_tokens, Some(tokenizer))?;
    let sentences = segments_from_boundaries(&tokens, &sentence_boundaries, tokenizer)?;

    // Sub-split oversized sentences on commas, semicolons, and colons to prevent skipped words.
    let fallback_tokens = marker_tokens(tokenizer, ",;:")?;
    let mut refined_segments = Vec::new();
    for (nb_tokens, sentence) in sentences {
        if nb_tokens <= max_tokens {
            refined_segments.push((nb_tokens, sentence));
            continue;
        }
        let sub_tokens = tokenizer.encode(sentence.trim())?;
        let sub_boundaries = find_boundary_indices(&sub_tokens, &fallback_tokens, Some(tokenizer))?;
        let sub_segments = segments_from_boundaries(&sub_tokens, &sub_boundaries, tokenizer)?;
        if sub_segments.len() > 1 {
            refined_segments.extend(sub_segments);
        } else {
            refined_segments.push((nb_tokens, sentence));
        }
    }

    // Never end a chunk on a decimal number: "... $822.95," would become the chunk "... $822.95."
    // and the model takes the decimal point for the sentence end, stopping before the decimals.
    // Such a segment stays with the next one.
    let mut glued_segments: Vec<(usize, String)> = Vec::new();
    for (nb_tokens, text) in refined_segments {
        match glued_segments.last_mut() {
            Some((prev_tokens, prev_text)) if ends_with_decimal_number(prev_text) => {
                *prev_tokens += nb_tokens;
                *prev_text = format!("{} {}", prev_text.trim_end(), text.trim());
            }
            _ => glued_segments.push((nb_tokens, text)),
        }
    }
    let refined_segments = glued_segments;

    let mut chunks = Vec::new();
    let mut current_chunk = String::new();
    let mut current_nb_of_tokens = 0;
    for (nb_tokens, sentence) in refined_segments {
        if current_chunk.is_empty() {
            current_chunk = sentence;
            current_nb_of_tokens = nb_tokens;
            continue;
        }
        if current_nb_of_tokens + nb_tokens > max_tokens {
            chunks.push(current_chunk.trim().to_string());
            current_chunk = sentence;
            current_nb_of_tokens = nb_tokens;
        } else {
            current_chunk.push(' ');
            current_chunk.push_str(&sentence);
            current_nb_of_tokens += nb_tokens;
        }
    }
    if !current_chunk.is_empty() {
        chunks.push(current_chunk.trim().to_string());
    }

    for chunk in chunks.iter() {
        let nb_tokens = tokenizer.encode(chunk.trim())?.len();
        if nb_tokens > max_tokens {
            let preview: String = chunk.chars().take(50).collect();
            log::warn!(
                "Chunk has {nb_tokens} tokens (max {max_tokens}), generation may skip words: '{preview}...'"
            );
        }
    }
    Ok(chunks)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One token per character, with a leading space marker like SentencePiece.
    struct CharTokenizer;

    impl TextTokenizer for CharTokenizer {
        fn encode(&self, text: &str) -> Result<Vec<u32>> {
            Ok(std::iter::once(0)
                .chain(text.chars().map(|c| c as u32))
                .collect())
        }

        fn decode(&self, tokens: &[u32]) -> Result<String> {
            Ok(tokens
                .iter()
                .filter(|&&t| t != 0)
                .map(|&t| char::from_u32(t).unwrap())
                .collect())
        }
    }

    fn options() -> TextOptions {
        TextOptions {
            pad_with_spaces_for_short_inputs: false,
            remove_semicolons: false,
            append_terminal_punctuation: true,
            capitalize_first_letter: true,
            lowercase_split_capitals: false,
            keep_capitals: BTreeSet::new(),
            replace_characters: BTreeMap::new(),
        }
    }

    /// `CharTokenizer` with a vocabulary: a listed word alone is encoded as its pieces, where '▁'
    /// is the space marker and "<0xC3>" a byte.
    struct VocabTokenizer(&'static [(&'static str, &'static [&'static str])]);

    const PIECES: u32 = 0x20_0000;

    impl TextTokenizer for VocabTokenizer {
        fn encode(&self, text: &str) -> Result<Vec<u32>> {
            if text.is_empty() {
                return Ok(Vec::new());
            }
            match self.0.iter().position(|(word, _)| *word == text) {
                Some(entry) => Ok((0..self.0[entry].1.len() as u32)
                    .map(|piece| PIECES + entry as u32 * 16 + piece)
                    .collect()),
                None => CharTokenizer.encode(text),
            }
        }

        fn decode(&self, tokens: &[u32]) -> Result<String> {
            let mut bytes = Vec::new();
            for &token in tokens {
                if token < PIECES {
                    bytes.extend(CharTokenizer.decode(&[token])?.bytes());
                    continue;
                }
                let index = (token - PIECES) as usize;
                let piece = self.0[index / 16].1[index % 16];
                match piece
                    .strip_prefix("<0x")
                    .and_then(|hex| hex.strip_suffix('>'))
                {
                    Some(hex) => bytes.push(u8::from_str_radix(hex, 16)?),
                    None => bytes.extend(piece.replace('\u{2581}', " ").bytes()),
                }
            }
            Ok(String::from_utf8_lossy(&bytes).into_owned())
        }
    }

    const VOCAB: VocabTokenizer = VocabTokenizer(&[
        ("corps", &["\u{2581}corps"]),
        ("sang", &["\u{2581}sang"]),
        ("épée", &["\u{2581}épée"]),
        ("Pierre", &["\u{2581}Pierre"]),
        ("pierre", &["\u{2581}pierre"]),
        ("esprit", &["\u{2581}", "esprit"]),
        ("Christ", &["\u{2581}", "Christ"]),
        ("christ", &["\u{2581}ch", "ris", "t"]),
        ("Lot", &["\u{2581}L", "ot"]),
        ("lot", &["\u{2581}", "lot"]),
        ("Naissance", &["\u{2581}N", "ai", "ssance"]),
        ("naissance", &["\u{2581}", "naiss", "ance"]),
        ("Naissances", &["\u{2581}Na", "iss", "ances"]),
        ("naissances", &["\u{2581}", "naiss", "ances"]),
        ("Marc", &["\u{2581}Mar", "c"]),
        ("marc", &["\u{2581}m", "arc"]),
        ("Job", &["\u{2581}J", "ob"]),
        ("job", &["\u{2581}j", "ob"]),
        ("Ève", &["\u{2581}", "<0xC3>", "<0x88>", "ve"]),
        ("ève", &["\u{2581}", "ève"]),
        ("Œuvrant", &["\u{2581}", "<0xC5>", "<0x92>", "uvrant"]),
        ("œuvrant", &["\u{2581}œuvr", "ant"]),
    ]);

    /// `VOCAB` with a start and an end token around every encoding.
    struct SpecialTokenizer;

    const START: u32 = u32::MAX - 1;
    const END: u32 = u32::MAX;

    impl TextTokenizer for SpecialTokenizer {
        fn encode(&self, text: &str) -> Result<Vec<u32>> {
            let tokens = if text.is_empty() {
                Vec::new()
            } else {
                VOCAB.encode(text)?
            };
            Ok([vec![START], tokens, vec![END]].concat())
        }

        fn decode(&self, tokens: &[u32]) -> Result<String> {
            let tokens: Vec<u32> = tokens
                .iter()
                .copied()
                .filter(|&t| t != START && t != END)
                .collect();
            VOCAB.decode(&tokens)
        }
    }

    #[test]
    fn split_capitals_are_lowercased_inside_sentences() {
        let keep = BTreeSet::from(["Lot".to_string()]);
        let lower = |text| lowercase_split_capitals(text, &VOCAB, &keep).unwrap();
        assert_eq!(
            lower("Et quand vous êtes dans ce Corps."),
            "Et quand vous êtes dans ce corps."
        );
        assert_eq!(
            lower("le Sang, le Corps et le Corps (Sang)"),
            "le sang, le corps et le corps (sang)"
        );
        assert_eq!(lower("dans ce Corps"), "dans ce corps");
        assert_eq!(lower("une Épée et l'Esprit"), "une épée et l'Esprit");
        assert_eq!(
            lower("par le Saint Esprit et Christ avec Lot"),
            "par le Saint esprit et Christ avec Lot"
        );
        assert_eq!(
            lower("la Naissance du Jourdain"),
            "la naissance du Jourdain"
        );
        assert_eq!(lower("Naissance du Fils"), "Naissance du Fils");
        assert_eq!(
            lower("de nouvelles Naissances authentiques"),
            "de nouvelles naissances authentiques"
        );
        assert_eq!(
            lower("avec Ève, Marc, Job et Œuvrant"),
            "avec ève, Marc, Job et Œuvrant"
        );
        assert_eq!(
            lowercase_split_capitals("avec Lot", &VOCAB, &BTreeSet::new()).unwrap(),
            "avec lot"
        );
        assert_eq!(lower("Corps du Christ."), "Corps du Christ.");
        assert_eq!(
            lower("le Saint-Esprit et l'Agneau"),
            "le Saint-Esprit et l'Agneau"
        );
        assert_eq!(
            lower("le Corps-Sang et le Corps'"),
            "le Corps-Sang et le Corps'"
        );
        assert_eq!(lower("le Corps2 et leCorps"), "le Corps2 et leCorps");
        assert_eq!(lower("avec Pierre et Jean"), "avec Pierre et Jean");
        assert_eq!(lower("le CORPS et le C"), "le CORPS et le C");
        assert_eq!(
            lower("Où? Corps. Corps! Corps… Corps"),
            "Où? Corps. Corps! Corps… Corps"
        );
        assert_eq!(
            lower("Fin.» Corps. \" Corps\" Sang"),
            "Fin.» Corps. \" Corps\" sang"
        );
        assert_eq!(
            lower("il dit: Corps, « Corps » et (Corps) puis \"Sang\" (Ô Corps"),
            "il dit: corps, « corps » et (corps) puis \"sang\" (Ô corps"
        );
        assert_eq!(lower("Il dit : « Corps"), "Il dit : « corps");
        assert_eq!(
            lower("dans ce\nCorps du Christ"),
            "dans ce\ncorps du Christ"
        );
        assert_eq!(lower("dans ce\r\nCorps"), "dans ce\r\ncorps");
        assert_eq!(
            lower("la fin\n\nCorps du Christ"),
            "la fin\n\nCorps du Christ"
        );
        assert_eq!(lower("la fin\r\n\r\nCorps"), "la fin\r\n\r\nCorps");
        assert_eq!(
            lower("ce\u{a0}Corps et ce\u{202f}Sang\tCorps"),
            "ce\u{a0}corps et ce\u{202f}sang\tcorps"
        );
    }

    #[test]
    fn split_capitals_ignore_special_tokens() {
        assert_eq!(
            lowercase_split_capitals(
                "dans ce Corps et cet Esprit",
                &SpecialTokenizer,
                &BTreeSet::new()
            )
            .unwrap(),
            "dans ce corps et cet esprit"
        );
    }

    #[test]
    fn split_capitals_are_lowercased_only_when_enabled() {
        let text = "Il est dans ce Corps.";
        let mut o = options();
        assert_eq!(
            split_into_best_sentences(&VOCAB, text, 100, &o).unwrap(),
            ["Il est dans ce Corps."]
        );
        o.lowercase_split_capitals = true;
        assert_eq!(
            split_into_best_sentences(&VOCAB, text, 100, &o).unwrap(),
            ["Il est dans ce corps."]
        );
    }

    #[test]
    fn prompts_are_prepared_like_python() {
        let o = options();
        assert_eq!(
            prepare_text_prompt("hello world", &o).unwrap(),
            ("Hello world.".into(), 3)
        );
        assert_eq!(
            prepare_text_prompt("  one two three four five  ", &o).unwrap(),
            ("One two three four five.".into(), 1)
        );
        assert_eq!(prepare_text_prompt("Wait,", &o).unwrap().0, "Wait.");
        assert_eq!(
            prepare_text_prompt("He said \"hi\"", &o).unwrap().0,
            "He said \"hi\"."
        );
        assert_eq!(
            prepare_text_prompt("Is it \"so?\"", &o).unwrap().0,
            "Is it \"so?\""
        );
        assert_eq!(prepare_text_prompt("über", &o).unwrap().0, "Über.");
        assert_eq!(
            prepare_text_prompt("\"hello there,\" she said.", &o)
                .unwrap()
                .0,
            "\"Hello there,\" she said."
        );
        assert_eq!(
            prepare_text_prompt("(quietly) she left.", &o).unwrap().0,
            "(Quietly) she left."
        );
        assert_eq!(prepare_text_prompt("“über”", &o).unwrap().0, "“Über”.");
        assert_eq!(prepare_text_prompt("a\nb   c", &o).unwrap().0, "A b  c.");
        assert!(prepare_text_prompt("   ", &o).is_err());

        let mut o = options();
        o.pad_with_spaces_for_short_inputs = true;
        o.remove_semicolons = true;
        assert_eq!(prepare_text_prompt("a; b", &o).unwrap().0, "        A, b.");

        let mut o = options();
        o.replace_characters = [('"', String::new()), ('«', String::new())].into();
        assert_eq!(
            prepare_text_prompt("\"Hi?\", she said", &o).unwrap().0,
            "Hi? she said."
        );
    }

    // The expected values are what the Python implementation returns with the same tokenizer,
    // whose decoded segments keep their leading space (hence the double spaces).
    #[test]
    fn sentences_are_grouped_up_to_max_tokens() {
        let o = options();
        let text = "First one. Second one! Third one?";
        let chunks = split_into_best_sentences(&CharTokenizer, text, 25, &o).unwrap();
        assert_eq!(chunks, ["First one.  Second one!", "Third one?"]);
        let chunks = split_into_best_sentences(&CharTokenizer, text, 1000, &o).unwrap();
        assert_eq!(chunks, ["First one.  Second one!  Third one?"]);
    }

    #[test]
    fn decimal_periods_do_not_split() {
        let chunks =
            split_into_best_sentences(&CharTokenizer, "It costs 3.5 euros. Yes.", 5, &options())
                .unwrap();
        assert_eq!(chunks, ["It costs 3.5 euros.", "Yes."]);
    }

    #[test]
    fn long_sentences_split_on_commas() {
        let chunks =
            split_into_best_sentences(&CharTokenizer, "aaaa, bbbb, cccc.", 8, &options()).unwrap();
        assert_eq!(chunks, ["Aaaa,", "bbbb,", "cccc."]);
    }

    #[test]
    fn chunks_never_end_on_a_decimal_number() {
        let o = options();
        // Without the rule: ["A fee of 822.95,", "which is due."], then "A fee of 822.95." is read
        // as ending at the decimal point.
        let chunks =
            split_into_best_sentences(&CharTokenizer, "A fee of 822.95, which is due.", 18, &o)
                .unwrap();
        assert_eq!(chunks, ["A fee of 822.95, which is due."]);
        let chunks =
            split_into_best_sentences(&CharTokenizer, "Une note de 822,95 €, à payer.", 18, &o)
                .unwrap();
        assert_eq!(chunks, ["Une note de 822,95 €, à payer."]);
        let chunks =
            split_into_best_sentences(&CharTokenizer, "It is 3.14. Next one. Last.", 12, &o)
                .unwrap();
        assert_eq!(chunks, ["It is 3.14. Next one.", "Last."]);
    }

    #[test]
    fn closing_quotes_and_brackets_stay_with_their_sentence() {
        let o = options();
        let split = |text, max_tokens| {
            split_into_best_sentences(&CharTokenizer, text, max_tokens, &o).unwrap()
        };
        assert_eq!(split("He said “Stop.”", 100), ["He said “Stop.”"]);
        assert_eq!(
            split("He said “Stop.” Then he left.", 16),
            ["He said “Stop.”", "Then he left."]
        );
        assert_eq!(
            split("(quietly.) Okay then.", 11),
            ["(Quietly.)", "Okay then."]
        );
        // A quote after a space opens the next sentence.
        assert_eq!(
            split("He left. “Hi.” Bye.", 8),
            ["He left.", "“Hi.”", "Bye."]
        );
    }

    #[test]
    fn commas_between_digits_do_not_split() {
        let chunks = split_into_best_sentences(
            &CharTokenizer,
            "aaaa 1,500 bbbb, cccc 3,5 dd, eeee.",
            14,
            &options(),
        )
        .unwrap();
        assert_eq!(chunks, ["Aaaa 1,500 bbbb,", "cccc 3,5 dd,", "eeee."]);
    }

    #[test]
    fn decimal_number_endings() {
        for text in ["a 822.95,", "de 822,95 €,", "3.14.", "x 1,000"] {
            assert!(ends_with_decimal_number(text), "{text}");
        }
        for text in ["in 2008.", "822.95 dollars,", "1.", ".5", "v2"] {
            assert!(!ends_with_decimal_number(text), "{text}");
        }
    }

    #[test]
    fn punctuation_inside_words_and_titles_do_not_split() {
        let o = options();
        let chunks = split_into_best_sentences(
            &CharTokenizer,
            "Mail jo@mail.com at 4 p.m. Ask Dr. Who. Then go.",
            24,
            &o,
        )
        .unwrap();
        // Without the rule: ["Mail jo@mail.", "com at 4 p. m.  Ask Dr.", "Who.  Then go."].
        assert_eq!(
            chunks,
            ["Mail jo@mail.com at 4 p.m.", "Ask Dr. Who.  Then go."]
        );
    }
}
