mod web;

use std::fmt;

use crate::Origin;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UrlError {
    TooLong,
    UnsupportedScheme,
    InvalidReference,
    Credentials,
    InvalidHost,
    InvalidPort,
    ForbiddenAddress,
}

#[derive(Clone, Eq, Hash, PartialEq)]
pub struct Url {
    origin: Origin,
    serialized: String,
    path_start: usize,
}

// A query or fragment may contain sensitive user data even in an error report.
impl fmt::Debug for Url {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Url")
            .field("origin", &self.origin)
            .finish_non_exhaustive()
    }
}

impl Url {
    pub fn parse(input: &str) -> Result<Self, UrlError> {
        check_length(input)?;
        let (scheme, rest) = input.split_once(':').ok_or(UrlError::InvalidReference)?;
        let rest = rest.strip_prefix("//").ok_or(UrlError::InvalidReference)?;
        Self::from_authority(scheme, rest)
    }

    /// Address entry alone permits a bare host. Link targets use `join`.
    pub fn parse_address(input: &str) -> Result<Self, UrlError> {
        check_length(input)?;
        if input
            .split_once("://")
            .is_some_and(|(scheme, _)| !scheme.contains(['/', '?', '#']))
        {
            return Self::parse(input);
        }
        Self::from_authority("https", input)
    }

    fn from_authority(scheme: &str, input: &str) -> Result<Self, UrlError> {
        let end = input.find(['/', '?', '#']).unwrap_or(input.len());
        let origin = Origin::parse(scheme, &input[..end])?;
        Self::resolve(origin, "/", &input[end..])
    }

    pub fn join(&self, reference: &str) -> Result<Self, UrlError> {
        check_length(reference)?;
        if let Some(rest) = reference.strip_prefix("//") {
            return Self::from_authority(self.origin.scheme(), rest);
        }
        if reference
            .split(['/', '?', '#'])
            .next()
            .unwrap()
            .contains(':')
        {
            return Self::parse(reference);
        }
        Self::resolve(self.origin.clone(), self.request_target(), reference)
    }

    /// Resolve a reference as public pages write them. Nothing here sends in
    /// the clear: `http` becomes `https`, and a site without it fails there.
    pub fn join_web(&self, reference: &str) -> Result<Self, UrlError> {
        self.join(&web::normalize(reference)?)
    }

    /// An absolute address with the same allowances.
    pub fn parse_web(address: &str) -> Result<Self, UrlError> {
        Self::parse(&web::normalize(address)?)
    }

    fn resolve(origin: Origin, base: &str, reference: &str) -> Result<Self, UrlError> {
        let (path, suffix) =
            reference.split_at(reference.find(['?', '#']).unwrap_or(reference.len()));
        validate(reference)?;
        let mut serialized = origin.to_string();
        let path_start = serialized.len();
        let base_path = base.split_once('?').map_or(base, |(path, _)| path);
        if path.is_empty() {
            serialized.push_str(if suffix.starts_with('?') {
                base_path
            } else {
                base
            });
        } else if path.starts_with('/') {
            append_path(&mut serialized, path);
        } else {
            // The base always starts at the root, even for an empty absolute path.
            let (directory, _) = base_path.rsplit_once('/').unwrap();
            append_path(&mut serialized, &format!("{directory}/{path}"));
        }
        serialized.push_str(suffix);
        check_length(&serialized)?;
        Ok(Self {
            origin,
            serialized,
            path_start,
        })
    }

    pub fn origin(&self) -> &Origin {
        &self.origin
    }

    pub fn as_str(&self) -> &str {
        &self.serialized
    }

    pub fn fragment(&self) -> Option<&str> {
        self.serialized
            .split_once('#')
            .map(|(_, fragment)| fragment)
    }

    pub fn document_key(&self) -> &str {
        self.serialized
            .split_once('#')
            .map_or(&self.serialized, |(key, _)| key)
    }

    pub fn request_target(&self) -> &str {
        &self.document_key()[self.path_start..]
    }
}

fn check_length(input: &str) -> Result<(), UrlError> {
    // Bound both parser scratch space and the result of combining two references.
    if input.len() > 8192 {
        Err(UrlError::TooLong)
    } else {
        Ok(())
    }
}

fn validate(input: &str) -> Result<(), UrlError> {
    // Keep URI escapes opaque. Raw controls, backslashes and malformed escapes
    // must never cross the request-line boundary or alter authority parsing.
    let mut bytes = input.bytes();
    let mut fragment = false;
    while let Some(b) = bytes.next() {
        match b {
            b'#' if !fragment => fragment = true,
            b'%' if (0..2).all(|_| bytes.next().is_some_and(|b| b.is_ascii_hexdigit())) => (),
            b if b.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=:@/?".contains(&b) => (),
            _ => return Err(UrlError::InvalidReference),
        }
    }
    Ok(())
}

fn append_path(output: &mut String, path: &str) {
    // Only whole dot segments navigate. Encoded separators remain data so a
    // reference cannot acquire a new path boundary during fixture lookup.
    let mut parts = Vec::new();
    let mut segments = path[1..].split('/').peekable();
    while let Some(segment) = segments.next() {
        let dot = segment == "." || segment.eq_ignore_ascii_case("%2e");
        let parent = ["..", ".%2e", "%2e.", "%2e%2e"]
            .iter()
            .any(|s| segment.eq_ignore_ascii_case(s));
        if parent {
            parts.pop();
        }
        if !dot && !parent {
            parts.push(segment);
        } else if segments.peek().is_none() {
            parts.push("");
        }
    }
    for part in parts {
        output.push('/');
        output.push_str(part);
    }
}
