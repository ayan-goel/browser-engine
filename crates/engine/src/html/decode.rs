use super::ParseError;

pub(super) fn decode<'a>(
    chunks: impl IntoIterator<Item = &'a [u8]>,
    charset: Option<&str>,
) -> Result<String, ParseError> {
    if let Some(label) = charset {
        if !matches!(label.trim().to_ascii_lowercase().as_str(), "utf-8" | "utf8") {
            return Err(ParseError::UnsupportedEncoding);
        }
    }

    let mut bytes = 0;
    let mut pending = Vec::new();
    let mut output = Text::default();
    for chunk in chunks {
        // Reject oversized resources before copying the next buffer. A short
        // invalid byte sequence may expand when represented in UTF-8.
        if chunk.len() > (8 << 20) - bytes {
            return Err(ParseError::Limit("input bytes"));
        }
        bytes += chunk.len();
        pending.extend_from_slice(chunk);
        let mut rest = pending.as_slice();
        while !rest.is_empty() {
            match std::str::from_utf8(rest) {
                Ok(valid) => {
                    output.append(valid)?;
                    rest = &[];
                }
                Err(error) => {
                    let (prefix, tail) = rest.split_at(error.valid_up_to());
                    output.append(std::str::from_utf8(prefix).expect("validated UTF-8 prefix"))?;
                    rest = tail;
                    // An incomplete sequence may continue in the next chunk.
                    // Only a known malformed sequence consumes a replacement now.
                    let Some(length) = error.error_len() else {
                        break;
                    };
                    output.append("�")?;
                    rest = &tail[length..];
                }
            }
        }
        pending.drain(..pending.len() - rest.len());
    }
    if !pending.is_empty() {
        output.append("�")?;
    }
    Ok(output.text)
}

#[derive(Default)]
struct Text {
    text: String,
    started: bool,
    after_cr: bool,
}

impl Text {
    fn append(&mut self, valid: &str) -> Result<(), ParseError> {
        let mut rest = valid;
        if !self.started && !rest.is_empty() {
            self.started = true;
            rest = rest.strip_prefix('\u{feff}').unwrap_or(rest);
        }
        // A CR and LF in separate buffers still form one line ending.
        if std::mem::take(&mut self.after_cr) {
            rest = rest.strip_prefix('\n').unwrap_or(rest);
        }
        // Copy whole runs between the two bytes that need replacement. Both
        // are ASCII, so every split falls on a character boundary.
        while let Some(at) = rest.bytes().position(|b| matches!(b, b'\r' | 0)) {
            let (run, tail) = rest.split_at(at);
            self.push(run)?;
            let carriage = tail.starts_with('\r');
            self.push(if carriage { "\n" } else { "\u{fffd}" })?;
            rest = &tail[1..];
            if carriage {
                self.after_cr = rest.is_empty();
                rest = rest.strip_prefix('\n').unwrap_or(rest);
            }
        }
        self.push(rest)
    }

    fn push(&mut self, run: &str) -> Result<(), ParseError> {
        // Limit the final representation including NUL replacements and
        // incomplete UTF-8 at EOF, before either can expand past the cap.
        if self.text.len() + run.len() > 16 << 20 {
            return Err(ParseError::Limit("decoded bytes"));
        }
        self.text.push_str(run);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_boundaries_cannot_change_text() {
        let input = b"\xef\xbb\xbfa\r\nb\rc\0\xf0\x9f\x8c\x8d\xff\xe2\x82";
        for size in 1..=input.len() {
            assert_eq!(
                decode(input.chunks(size), Some("Utf-8")).unwrap(),
                "a\nb\nc�🌍��"
            );
        }
    }

    #[test]
    fn explicit_unknown_charset_is_rejected() {
        assert_eq!(
            decode([], Some("latin1")),
            Err(ParseError::UnsupportedEncoding)
        );
    }
}
