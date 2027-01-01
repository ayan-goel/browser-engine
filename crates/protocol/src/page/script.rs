//! What the script worker is given, and what it may answer. Its answer is
//! another document or a list of files, and never more authority.
use super::{HEADER, VERSION};
use crate::raster::{take, word};
use crate::wire::read_exact_message;
use crate::{Error, Grammar, Operation};
use resources::{MediaType, Subresource, page};
use std::io::{Read, Write};

const REQUEST: u8 = 12;
const NEEDS: u8 = 13;
const DOCUMENT: u8 = 14;
const UNCHANGED: u8 = 15;

/// A file by the role that a script wants it in and by its full address.
pub type Need = (Subresource, String);

/// None for a file that the broker refused or could not get.
pub type Body = Option<(MediaType, Vec<u8>)>;

#[derive(Clone, PartialEq, Eq)]
pub struct ScriptRequest {
    /// The page's final address, without a fragment.
    pub address: String,
    /// The window in CSS pixels.
    pub width: u16,
    pub height: u16,
    /// Milliseconds since 1970. Every run of one page gets the same value.
    pub opened: u64,
    /// Whether the page's headers let its inline scripts run.
    pub inline: bool,
    /// No further run follows, so a file that is missing now stays missing.
    pub last: bool,
    /// What the person pressed since the page came to rest, in order.
    pub presses: Vec<u32>,
    pub html: Vec<u8>,
    pub files: Vec<(Need, Body)>,
}

/// More presses than this would take longer to repeat than a run may take.
pub const MAX_PRESSES: usize = 32;

// Page content must stay out of diagnostics, including test failures.
impl std::fmt::Debug for ScriptRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScriptRequest")
            .field("html_len", &self.html.len())
            .field("files", &self.files.len())
            .finish()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ScriptReply {
    /// Run again once these are here.
    Needs(Vec<Need>),
    /// The document after its scripts.
    Document(Vec<u8>),
    /// The scripts changed nothing worth keeping, or did not finish.
    Unchanged,
}

fn role(kind: Subresource) -> Result<u8, Error> {
    match kind {
        Subresource::Script => Ok(1),
        Subresource::Code => Ok(2),
        Subresource::Data => Ok(3),
        Subresource::Style => Ok(4),
        _ => Err(Error::Unauthorized),
    }
}

fn kind(role: u8) -> Result<Subresource, Error> {
    match role {
        1 => Ok(Subresource::Script),
        2 => Ok(Subresource::Code),
        3 => Ok(Subresource::Data),
        4 => Ok(Subresource::Style),
        _ => Err(Error::Malformed),
    }
}

fn media(kind: Subresource, code: u8) -> Result<MediaType, Error> {
    match (kind, code) {
        (Subresource::Script | Subresource::Code, 1) => Ok(MediaType::Script),
        (Subresource::Data, 2) => Ok(MediaType::Json),
        (Subresource::Data, 3) => Ok(MediaType::Text),
        (Subresource::Style, 4) => Ok(MediaType::Css),
        _ => Err(Error::Malformed),
    }
}

/// INVARIANT: The same admission as any address a page names. The broker
/// decides again, with the page's own policy, before it looks up a host.
fn admit(name: &str) -> bool {
    Grammar::Page.names_resource(name) && name.starts_with("https://") && !name.contains('#')
}

fn text(data: &mut &[u8], limit: usize) -> Result<String, Error> {
    let size = usize::from(u16::from_le_bytes(take(data, 2)?.try_into().unwrap()));
    if size > limit {
        return Err(Error::Limit);
    }
    String::from_utf8(take(data, size)?.to_vec()).map_err(|_| Error::Malformed)
}

fn blob(data: &mut &[u8], limit: usize) -> Result<Vec<u8>, Error> {
    let size = u32::from_le_bytes(take(data, 4)?.try_into().unwrap());
    if u64::from(size) > limit as u64 {
        return Err(Error::Limit);
    }
    Ok(take(data, size as usize)?.to_vec())
}

fn put(out: &mut Vec<u8>, name: &str) -> Result<(), Error> {
    let size = u16::try_from(name.len()).map_err(|_| Error::Limit)?;
    out.extend(size.to_le_bytes());
    out.extend(name.as_bytes());
    Ok(())
}

impl ScriptRequest {
    pub fn write(&self, mut output: impl Write, id: Operation) -> Result<(), Error> {
        let mut body = Vec::new();
        body.extend(self.width.to_le_bytes());
        body.extend(self.height.to_le_bytes());
        body.extend(self.opened.to_le_bytes());
        body.push(u8::from(self.inline) | u8::from(self.last) << 1);
        if self.presses.len() > MAX_PRESSES {
            return Err(Error::Limit);
        }
        body.push(self.presses.len() as u8);
        for press in &self.presses {
            body.extend(press.to_le_bytes());
        }
        put(&mut body, &self.address)?;
        if self.html.len() > page::HTML || self.files.len() > Grammar::Page.names() {
            return Err(Error::Limit);
        }
        body.extend((self.html.len() as u32).to_le_bytes());
        body.extend(&self.html);
        for ((kind, name), file) in &self.files {
            body.push(role(*kind)?);
            put(&mut body, name)?;
            let code = match file {
                None => 0,
                Some((MediaType::Script, _)) => 1,
                Some((MediaType::Json, _)) => 2,
                Some((MediaType::Text, _)) => 3,
                Some((MediaType::Css, _)) => 4,
                Some(_) => return Err(Error::Unauthorized),
            };
            body.push(code);
            if let Some((_, bytes)) = file {
                body.extend((bytes.len() as u32).to_le_bytes());
                body.extend(bytes);
            }
        }
        if body.len() > Grammar::Page.packet() {
            return Err(Error::Limit);
        }
        output.write_all(&id.header(VERSION, REQUEST, body.len()))?;
        output.write_all(&body)?;
        Ok(())
    }

    pub fn read(mut input: impl Read, id: Operation) -> Result<Self, Error> {
        let (tag, size) = id.check(VERSION, &mut input)?;
        if tag != REQUEST {
            return Err(Error::Unauthorized);
        }
        if size > Grammar::Page.packet() {
            return Err(Error::Limit);
        }
        let mut body = vec![0; size];
        read_exact_message(input, &mut body)?;
        let data = &mut &body[..];
        let (width, height) = (word(data)?, word(data)?);
        let opened = u64::from_le_bytes(take(data, 8)?.try_into().unwrap());
        let flags = take(data, 1)?[0];
        if flags > 3 {
            return Err(Error::Malformed);
        }
        let count = usize::from(take(data, 1)?[0]);
        if count > MAX_PRESSES {
            return Err(Error::Limit);
        }
        let presses = (0..count)
            .map(|_| Ok(u32::from_le_bytes(take(data, 4)?.try_into().unwrap())))
            .collect::<Result<_, Error>>()?;
        let address = text(data, 8192)?;
        let html = blob(data, page::HTML)?;
        let mut files = Vec::new();
        while !data.is_empty() {
            if files.len() == Grammar::Page.names() {
                return Err(Error::Limit);
            }
            let kind = kind(take(data, 1)?[0])?;
            let name = text(data, page::NAME)?;
            let file = match take(data, 1)?[0] {
                0 => None,
                code => Some((media(kind, code)?, blob(data, page::SCRIPT)?)),
            };
            files.push(((kind, name), file));
        }
        Ok(Self {
            address,
            width,
            height,
            opened,
            inline: flags & 1 != 0,
            last: flags & 2 != 0,
            presses,
            html,
            files,
        })
    }
}

impl ScriptReply {
    /// The largest reply, including its header.
    pub const MAX_REPLY: usize = HEADER + page::HTML;

    pub fn write(&self, mut output: impl Write, id: Operation) -> Result<(), Error> {
        let mut body = Vec::new();
        let tag = match self {
            Self::Needs(names) => {
                for (kind, name) in names {
                    body.push(role(*kind)?);
                    put(&mut body, name)?;
                }
                NEEDS
            }
            Self::Document(html) => {
                body.extend(html);
                DOCUMENT
            }
            Self::Unchanged => UNCHANGED,
        };
        if body.len() > page::HTML {
            return Err(Error::Limit);
        }
        output.write_all(&id.header(VERSION, tag, body.len()))?;
        output.write_all(&body)?;
        Ok(())
    }

    pub fn read(mut input: impl Read, id: Operation) -> Result<Self, Error> {
        let (tag, size) = id.check(VERSION, &mut input)?;
        if size > page::HTML {
            return Err(Error::Limit);
        }
        let mut body = vec![0; size];
        read_exact_message(input, &mut body)?;
        let data = &mut &body[..];
        match tag {
            NEEDS => {
                let mut names = Vec::new();
                while !data.is_empty() {
                    let kind = kind(take(data, 1)?[0])?;
                    let name = text(data, page::NAME)?;
                    if !admit(&name) || names.len() == Grammar::Page.names() {
                        return Err(Error::Malformed);
                    }
                    names.push((kind, name));
                }
                // An empty list would ask for the same run again.
                (!names.is_empty())
                    .then_some(Self::Needs(names))
                    .ok_or(Error::Malformed)
            }
            DOCUMENT => match std::str::from_utf8(&body) {
                Ok(_) => Ok(Self::Document(body)),
                Err(_) => Err(Error::Malformed),
            },
            UNCHANGED if size == 0 => Ok(Self::Unchanged),
            _ => Err(Error::Unauthorized),
        }
    }
}
