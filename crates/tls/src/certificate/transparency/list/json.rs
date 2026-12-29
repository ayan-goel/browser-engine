//! A strict JSON reader for one reviewed document. It accepts less than
//! RFC 8259 allows, because every refusal here is safe and no guess is.

// ADR 238 fetches at most this much.
pub const MAX_BYTES: usize = 4 * 1024 * 1024;
// A tree head inside a read-only log state is the deepest documented value.
pub(super) const MAX_DEPTH: usize = 8;
// The log set itself holds at most 512 entries in one array.
pub(super) const MAX_ITEMS: usize = 512;
pub(super) const MAX_VALUES: usize = 65_536;
pub(super) const MAX_TEXT: usize = 4096;

/// The documented fields need no nulls, signs or fractions.
#[derive(Debug, PartialEq)]
pub(in crate::certificate) enum Value {
    Flag(bool),
    Number(u64),
    Text(String),
    Array(Vec<Value>),
    Object(Vec<(String, Value)>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    Size,
    Encoding,
    Depth,
    /// Too many items in one container, or values in the whole document.
    Count,
    Text,
    Number,
    Duplicate,
    Syntax,
    Trailing,
}

pub(in crate::certificate) fn parse(bytes: &[u8]) -> Result<Value, Fault> {
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return Err(Fault::Size);
    }
    let mut reader = Reader {
        rest: std::str::from_utf8(bytes).map_err(|_| Fault::Encoding)?,
        values: 0,
    };
    let value = reader.value(0)?;
    reader.space();
    if reader.rest.is_empty() {
        Ok(value)
    } else {
        Err(Fault::Trailing)
    }
}

struct Reader<'a> {
    rest: &'a str,
    values: usize,
}

impl Reader<'_> {
    fn space(&mut self) {
        self.rest = self.rest.trim_start_matches([' ', '\t', '\r', '\n']);
    }

    fn eat(&mut self, token: char) -> bool {
        let next = self.rest.strip_prefix(token);
        self.rest = next.unwrap_or(self.rest);
        next.is_some()
    }

    /// `depth` counts the containers already open around this value.
    fn value(&mut self, depth: usize) -> Result<Value, Fault> {
        self.values += 1;
        if self.values > MAX_VALUES {
            return Err(Fault::Count);
        }
        self.space();
        match self.rest.as_bytes().first() {
            // INVARIANT: Recursion stops here. Nesting chosen by a document
            // must never decide how much stack the broker uses.
            Some(b'{' | b'[') if depth == MAX_DEPTH => Err(Fault::Depth),
            Some(b'{') => self.object(depth + 1),
            Some(b'[') => self.array(depth + 1),
            Some(b'"') => self.text().map(Value::Text),
            Some(b'0'..=b'9') => self.number(),
            _ => self.flag(),
        }
    }

    fn flag(&mut self) -> Result<Value, Fault> {
        // Take the whole word, so `trueish` is never read as a shorter one.
        let end = self
            .rest
            .find(|c: char| !c.is_ascii_alphanumeric())
            .unwrap_or(self.rest.len());
        let (word, rest) = self.rest.split_at(end);
        self.rest = rest;
        match word {
            "true" => Ok(Value::Flag(true)),
            "false" => Ok(Value::Flag(false)),
            _ => Err(Fault::Syntax),
        }
    }

    fn array(&mut self, depth: usize) -> Result<Value, Fault> {
        let mut items = Vec::new();
        self.eat('[');
        self.series(']', |reader| {
            items.push(reader.value(depth)?);
            Ok(())
        })?;
        Ok(Value::Array(items))
    }

    fn object(&mut self, depth: usize) -> Result<Value, Fault> {
        let mut members: Vec<(String, Value)> = Vec::new();
        self.eat('{');
        self.series('}', |reader| {
            reader.space();
            // Compare decoded names. An escape must not hide a repeat, since
            // readers disagree about which of two members would win.
            let name = reader.text()?;
            if members.iter().any(|(known, _)| *known == name) {
                return Err(Fault::Duplicate);
            }
            reader.space();
            if !reader.eat(':') {
                return Err(Fault::Syntax);
            }
            members.push((name, reader.value(depth)?));
            Ok(())
        })?;
        Ok(Value::Object(members))
    }

    fn series(
        &mut self,
        close: char,
        mut item: impl FnMut(&mut Self) -> Result<(), Fault>,
    ) -> Result<(), Fault> {
        self.space();
        if self.eat(close) {
            return Ok(());
        }
        for _ in 0..MAX_ITEMS {
            item(self)?;
            self.space();
            if self.eat(close) {
                return Ok(());
            }
            if !self.eat(',') {
                return Err(Fault::Syntax);
            }
        }
        Err(Fault::Count)
    }

    fn number(&mut self) -> Result<Value, Fault> {
        // Take everything that could belong to a number, so a fraction or an
        // exponent is refused whole and never read as a shorter integer.
        let end = self
            .rest
            .find(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '.' | '+' | '-'))
            .unwrap_or(self.rest.len());
        let (digits, rest) = self.rest.split_at(end);
        self.rest = rest;
        integer(digits).map(Value::Number).ok_or(Fault::Number)
    }

    fn text(&mut self) -> Result<String, Fault> {
        if !self.eat('"') {
            return Err(Fault::Syntax);
        }
        let mut out = String::new();
        loop {
            let mut chars = self.rest.chars();
            let next = chars.next().ok_or(Fault::Syntax)?;
            self.rest = chars.as_str();
            let decoded = match next {
                '"' => return Ok(out),
                '\\' => super::escape::read(&mut self.rest).ok_or(Fault::Text)?,
                '\0'..='\x1f' => return Err(Fault::Text),
                plain => plain,
            };
            if out.len() + decoded.len_utf8() > MAX_TEXT {
                return Err(Fault::Text);
            }
            out.push(decoded);
        }
    }
}

/// One spelling per value: digits only, no leading zero, below 2^63. The
/// maintenance tool applies the same bound to both list versions.
pub(super) fn integer(digits: &str) -> Option<u64> {
    let canonical = !digits.is_empty()
        && digits.bytes().all(|byte| byte.is_ascii_digit())
        && (digits.len() == 1 || !digits.starts_with('0'));
    let value: u64 = canonical.then(|| digits.parse().ok())??;
    (value < 1 << 63).then_some(value)
}
