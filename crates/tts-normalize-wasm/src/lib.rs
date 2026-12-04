//! The C ABI of `tts-normalize` for WebAssembly, which `js/tts_normalize.mjs` wraps:
//!
//! - `tts_alloc(len) -> ptr` reserves `len` bytes for an argument, which the call that takes it
//!   frees;
//! - `tts_normalize(text, text_len, language, language_len) -> len` normalizes UTF-8 text;
//! - `tts_supported_languages() -> len` lists the language codes, comma-separated;
//! - `tts_support_level(language, language_len)` is 2 for full support, 1 for partial, 0 for none;
//! - `tts_output() -> ptr` is where the last text result is, valid until the next call.

use std::cell::RefCell;
use tts_normalize::SupportLevel;

thread_local! {
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

fn set_output(text: &str) -> usize {
    OUTPUT.with_borrow_mut(|output| {
        output.clear();
        output.push_str(text);
        output.len()
    })
}

/// Takes back an argument buffer from `tts_alloc` as a string.
///
/// # Safety
/// `ptr` and `len` come from one `tts_alloc` call whose buffer was not freed yet.
unsafe fn take(ptr: *mut u8, len: usize) -> String {
    let bytes = unsafe { Vec::from_raw_parts(ptr, len, len) };
    String::from_utf8(bytes)
        .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
}

#[unsafe(no_mangle)]
extern "C" fn tts_alloc(len: usize) -> *mut u8 {
    let mut buffer = Vec::<u8>::with_capacity(len);
    let ptr = buffer.as_mut_ptr();
    std::mem::forget(buffer);
    ptr
}

#[unsafe(no_mangle)]
extern "C" fn tts_output() -> *const u8 {
    OUTPUT.with_borrow(|output| output.as_ptr())
}

/// # Safety
/// Each pointer and length comes from a `tts_alloc` call, which this frees.
#[unsafe(no_mangle)]
unsafe extern "C" fn tts_normalize(
    text: *mut u8,
    text_len: usize,
    language: *mut u8,
    language_len: usize,
) -> usize {
    let text = unsafe { take(text, text_len) };
    let language = unsafe { take(language, language_len) };
    set_output(&tts_normalize::normalize(&text, &language))
}

#[unsafe(no_mangle)]
extern "C" fn tts_supported_languages() -> usize {
    set_output(&tts_normalize::supported_languages().join(","))
}

/// # Safety
/// The pointer and length come from a `tts_alloc` call, which this frees.
#[unsafe(no_mangle)]
unsafe extern "C" fn tts_support_level(language: *mut u8, language_len: usize) -> u32 {
    let language = unsafe { take(language, language_len) };
    match tts_normalize::support_level(&language) {
        Some(SupportLevel::Full) => 2,
        Some(SupportLevel::Partial) => 1,
        None => 0,
    }
}
