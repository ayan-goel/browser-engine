//! Whether a sheet is the one that its `link` describes (Subresource
//! Integrity, sections 3.3 and 3.5).
mod sha;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Sha256,
    Sha384,
    Sha512,
}

/// The digests of the strongest kind that the attribute names. None when it
/// names no known kind, which the standard treats like no attribute.
fn wanted(text: &str) -> Option<(Kind, Vec<Vec<u8>>)> {
    let mut best: Option<(Kind, Vec<Vec<u8>>)> = None;
    for part in text.split_ascii_whitespace() {
        let Some((name, value)) = part.split_once('-') else {
            continue;
        };
        let kind = match name.to_ascii_lowercase().as_str() {
            "sha256" => Kind::Sha256,
            "sha384" => Kind::Sha384,
            "sha512" => Kind::Sha512,
            _ => continue,
        };
        let digest = decode(value.split('?').next().unwrap_or_default()).unwrap_or_default();
        match &mut best {
            Some((known, all)) if *known == kind => all.push(digest),
            Some((known, _)) if *known > kind => {}
            _ => best = Some((kind, vec![digest])),
        }
    }
    best
}

/// False if no sheet at all could match, so that nobody asks for one.
pub(super) fn possible(text: &str) -> bool {
    wanted(text).is_none_or(|(kind, all)| {
        let size = match kind {
            Kind::Sha256 => 32,
            Kind::Sha384 => 48,
            Kind::Sha512 => 64,
        };
        all.iter().any(|digest| digest.len() == size)
    })
}

/// INVARIANT: A sheet that does not match is dropped whole. The page named
/// exactly this file, and another one must not style it.
pub(super) fn holds(text: &str, sheet: &str) -> bool {
    wanted(text).is_none_or(|(kind, all)| {
        let digest = match kind {
            Kind::Sha256 => sha::sha256(sheet.as_bytes()),
            Kind::Sha384 => sha::sha384(sheet.as_bytes()),
            Kind::Sha512 => sha::sha512(sheet.as_bytes()),
        };
        all.contains(&digest)
    })
}

fn decode(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let (mut bits, mut held) = (0u32, 0);
    for byte in text.trim_end_matches('=').bytes() {
        let value = match byte {
            b'A'..=b'Z' => byte - b'A',
            b'a'..=b'z' => byte - b'a' + 26,
            b'0'..=b'9' => byte - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => return None,
        };
        bits = bits << 6 | u32::from(value);
        held += 6;
        if held >= 8 {
            held -= 8;
            out.push((bits >> held) as u8);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    // printf 'p{}' | openssl dgst -shaN -binary | base64
    const A: &str = "sha256-gG2yISYereRMiG2lMXrbiUgi0Ubw9p7QCeWcroOvy9Y=";
    const B: &str = "sha384-l5tjHW8LADNSE1AyPUmwbkf/3UM+JeWJSCHSxsox6miUwcatnR+pEle0o/Ibe1pq";
    const C: &str = "sha512-p8dqhmVsLPqEdB056kDF2KraTK28BJyf7ApDyKaxzHDZwPLjoEKrJ/x/lI5KX34KnaW6Vv6hdzHLHqfH5VyxbQ==";

    #[test]
    fn the_strongest_named_digest_decides() {
        for good in [A, B, C] {
            assert!(holds(good, "p{}") && possible(good), "{good}");
            assert!(!holds(good, "p{} "), "{good}");
        }
        assert!(holds(&format!("{A}?x  {B}"), "p{}"));
        // A weaker match cannot rescue a stronger mismatch.
        let wrong = B.replace("sha384-", "sha384-AAAA");
        assert!(!holds(&format!("{A} {wrong}"), "p{}"));
        assert!(holds(&format!("{wrong} {B}"), "p{}"));
        for unknown in ["", "md5-AAAA", "invalid"] {
            assert!(holds(unknown, "p{}") && possible(unknown));
        }
        for hopeless in ["sha256-", "sha384-invalid", "sha512-*"] {
            assert!(!possible(hopeless) && !holds(hopeless, "p{}"));
        }
    }
}
