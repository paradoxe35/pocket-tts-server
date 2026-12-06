//! Text to IPA for the Africa TTS model, through africa-g2p's C converter (`third_party/afrig2p`)
//! and the language's `.afg2p` table, as the model's own front end does for African languages.

use anyhow::{Result, bail};
use std::ffi::{CStr, CString, c_char, c_int, c_void};
use std::path::Path;

#[repr(C)]
struct RawG2p {
    _private: [u8; 0],
}

unsafe extern "C" {
    fn afrig2p_create_from_memory(
        data: *const c_char,
        len: usize,
        error: *mut *mut c_char,
    ) -> *mut RawG2p;
    fn afrig2p_destroy(g: *mut RawG2p);
    fn afrig2p_has_ipa(g: *const RawG2p) -> c_int;
    fn afrig2p_to_ipa(g: *const RawG2p, text: *const c_char, sep: *const c_char) -> *mut c_char;
    fn afrig2p_free(p: *mut c_void);
}

/// Greek and Cyrillic lookalikes that keyboards and websites use for African Latin letters, which
/// the tables only know in Latin (`LOOKALIKES` of Africa TTS's front end).
const LOOKALIKES: &[(char, char)] = &[
    ('ͻ', 'ɔ'),
    ('Ͻ', 'Ɔ'),
    ('ԑ', 'ɛ'),
    ('Ԑ', 'Ɛ'),
    ('ε', 'ɛ'),
    ('Ε', 'Ɛ'),
    ('Γ', 'Ɣ'),
    ('γ', 'ɣ'),
    ('ῖ', 'ĩ'),
];

pub struct G2p {
    raw: *mut RawG2p,
}

// The C handle is immutable after creation, and its conversions are documented thread-safe.
unsafe impl Send for G2p {}
unsafe impl Sync for G2p {}

impl G2p {
    pub fn load(path: &Path) -> Result<Self> {
        Self::from_bytes(&std::fs::read(path)?)
    }

    pub fn from_bytes(table: &[u8]) -> Result<Self> {
        let mut error: *mut c_char = std::ptr::null_mut();
        let raw =
            unsafe { afrig2p_create_from_memory(table.as_ptr().cast(), table.len(), &mut error) };
        if raw.is_null() {
            let message = take_string(error).unwrap_or_else(|| "unknown error".into());
            bail!("cannot load the G2P table: {message}")
        }
        let g2p = Self { raw };
        if unsafe { afrig2p_has_ipa(g2p.raw) } == 0 {
            bail!("the G2P table has no IPA mapping")
        }
        Ok(g2p)
    }

    pub fn to_ipa(&self, text: &str) -> Result<String> {
        let text: String = text
            .chars()
            .map(|c| {
                LOOKALIKES
                    .iter()
                    .find(|(from, _)| *from == c)
                    .map_or(c, |(_, to)| *to)
            })
            .filter(|&c| c != '\0')
            .collect();
        let text = CString::new(text)?;
        let out = unsafe { afrig2p_to_ipa(self.raw, text.as_ptr(), c"".as_ptr()) };
        match take_string(out) {
            Some(ipa) => Ok(ipa),
            None => bail!("the G2P converter rejected the text"),
        }
    }
}

impl Drop for G2p {
    fn drop(&mut self) {
        unsafe { afrig2p_destroy(self.raw) }
    }
}

fn take_string(ptr: *mut c_char) -> Option<String> {
    if ptr.is_null() {
        return None;
    }
    let s = unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned();
    unsafe { afrig2p_free(ptr.cast()) };
    Some(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "afrig2p 1\n[meta]\nlang\tswh\npassthrough\t1\nipa\t1\n[graphemes]\na\tɑ\nb\tɓ\nch\tt͡ʃ\nh\th\ni\ti\nj\tʄ\nk\tk\nm\tm\nn\tn\nny\tɲ\no\tɔ\nu\tu\nw\tw\n[diacritics]\n[universal_reverse]\nɓ\tb\n";

    #[test]
    fn a_table_converts_multigraphs_to_ipa() {
        let Ok(g2p) = G2p::from_bytes(TABLE.as_bytes()) else {
            panic!("the inline table loads")
        };
        let ipa = g2p.to_ipa("Habari, jina").unwrap();
        assert!(ipa.contains("ɓ"), "{ipa}");
        assert!(ipa.contains("ʄ"), "{ipa}");
        assert!(ipa.contains(','), "{ipa}");
    }

    #[test]
    fn capitals_read_like_lowercase() {
        let Ok(g2p) = G2p::from_bytes(TABLE.as_bytes()) else {
            panic!("the inline table loads")
        };
        let ipa = g2p.to_ipa("Habari, jina chako nani?").unwrap();
        assert_eq!(g2p.to_ipa("HABARI, JINA CHAKO NANI?").unwrap(), ipa);
        assert_eq!(g2p.to_ipa("Habari, JINA chako nani?").unwrap(), ipa);
    }

    #[test]
    fn garbage_tables_are_refused() {
        assert!(G2p::from_bytes(b"not a table").is_err());
    }
}
