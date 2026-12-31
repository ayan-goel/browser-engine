//! One archive for the trial app. Two would carry two Rust runtimes.
//! Every other symbol comes from the two libraries unchanged.
extern crate browser;
extern crate session;

use browser::entry::{Decision, Event, classify};
use resources::{Search, Url};

const HOME: &str = "fixture://reader/index.html";
/// The longest text the address field may submit, as in the reader.
const MAX_TEXT: usize = 4096;

/// Results that need no script. The page names itself, so a person always
/// sees where the words went.
const PROVIDER: &str = "https://html.duckduckgo.com/html/";

/// The offline classifier decides what is an address. Words that could not
/// be one go to the search provider instead.
fn remote(text: &str) -> Option<Url> {
    let home = Url::parse(HOME).ok()?;
    let text = text.trim_ascii();
    // Nothing here speaks plain HTTP, and most sites answer on both.
    let secure = text
        .get(..7)
        .filter(|scheme| scheme.eq_ignore_ascii_case("http://"))
        .map(|_| format!("https://{}", &text[7..]));
    match classify(&home, secure.as_deref().unwrap_or(text), Event::Submit) {
        Ok(Decision::Https(url)) => Some(url),
        Ok(_) => None,
        Err(_) => words(text),
    }
}

/// INVARIANT: A mistyped or refused address never reaches the provider. Text
/// counts as words only if no spelling of it could name a host or a file.
fn words(text: &str) -> Option<Url> {
    let plain = |c: char| c.is_alphanumeric() || " '\",?!&+()-".contains(c);
    let several = text.contains(' ');
    let one = text.chars().all(char::is_alphanumeric) && !text.eq_ignore_ascii_case("localhost");
    if !(text.chars().all(plain) && (several || one) && text.chars().any(char::is_alphabetic)) {
        return None;
    }
    let provider = Url::parse(PROVIDER).ok()?;
    Search::new(&provider, "", "q")?.destination(text)
}

/// # Safety
/// See LivePath.h. The text is readable, the output writable and separate,
/// and both last for this call.
#[unsafe(no_mangle)]
unsafe extern "C" fn live_classify(
    text: *const u8,
    length: usize,
    output: *mut u8,
    capacity: usize,
    used: *mut usize,
) -> i32 {
    if text.is_null() || output.is_null() || used.is_null() || length > MAX_TEXT {
        return 0;
    }
    // SAFETY: The caller supplies this checked, bounded range.
    let text = unsafe { std::slice::from_raw_parts(text, length) };
    let Some(url) = std::str::from_utf8(text).ok().and_then(remote) else {
        return 0;
    };
    let address = url.as_str().as_bytes();
    if address.len() > capacity {
        return 0;
    }
    // SAFETY: The output has room for the address and nothing else uses it.
    unsafe {
        std::ptr::copy_nonoverlapping(address.as_ptr(), output, address.len());
        *used = address.len();
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_public_https_addresses_leave_the_bundled_reader() {
        for (text, expected) in [
            ("https://fixture.test/", "https://fixture.test/"),
            (" fixture.test/a?b#c ", "https://fixture.test/a?b#c"),
            ("http://fixture.test/", "https://fixture.test/"),
        ] {
            assert_eq!(remote(text).unwrap().as_str(), expected);
        }
        for text in [
            "",
            "guide.html",
            "/index.html",
            "fixture://reader/color.html",
            "http://127.0.0.1/",
            "https://user@fixture.test/",
            "https://127.0.0.1/",
            "https://localhost/",
            "https://router.local/",
            "file:///etc/hosts",
            "javascript:void(0)",
            "https://fixture.test/\u{1}",
        ] {
            assert!(remote(text).is_none(), "{text}");
        }
    }

    #[test]
    fn only_words_that_cannot_be_an_address_are_searched() {
        for (text, query) in [
            ("two words", "two+words"),
            ("rust", "rust"),
            ("what's new, today?", "what%27s+new%2C+today%3F"),
            ("caf\u{e9} near me", "caf%C3%A9+near+me"),
        ] {
            let expected = format!("{PROVIDER}?q={query}");
            assert_eq!(remote(text).unwrap().as_str(), expected);
        }
        for text in [
            "localhost",
            "router.local",
            "10.0.0.1",
            "12345",
            "see router.local now",
            "a/b c",
            "name: value",
            "me@fixture.test now",
        ] {
            assert!(remote(text).is_none(), "{text}");
        }
    }

    #[test]
    fn the_bridge_copies_whole_addresses_only() {
        let text = b"fixture.test";
        let mut output = [0u8; 32];
        let mut used = 0;
        let mut call = |length, capacity| {
            // SAFETY: Both buffers are live, separate and long enough.
            unsafe {
                live_classify(
                    text.as_ptr(),
                    length,
                    output.as_mut_ptr(),
                    capacity,
                    &mut used,
                )
            }
        };
        assert_eq!(call(12, 20), 0);
        assert_eq!(call(MAX_TEXT + 1, 32), 0);
        assert_eq!(call(12, 32), 1);
        assert_eq!(&output[..used], b"https://fixture.test/");
    }
}
