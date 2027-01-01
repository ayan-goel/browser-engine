#![forbid(unsafe_code)]
//! The stage that runs a page's scripts before anything is laid out. It ends
//! with a document, the page's own one whenever something goes wrong.
use crate::{BrokerFailure, Counter, Effect, Reason, Received, Ticket, Viewport};
use protocol::{Body, Need, Operation, ScriptReply, ScriptRequest};
use resources::{MediaType, Subresource, page};
use std::time::{SystemTime, UNIX_EPOCH};

/// Each run starts over with more files. Deeper chains keep what they have.
const RUNS: u32 = 5;
/// INVARIANT: Scripts share the broker's attempts and bytes with sheets and
/// pictures, which have to keep most of both.
const FILES: usize = 48;
const BYTES: usize = 6 << 20;
/// Sheets come from the same page and the renderer needs them too, so they
/// are fetched once for both. More than this wait for the renderer.
const SHEETS: usize = 24;

/// Sheets that are already here, by their address.
pub(crate) type Sheets = Vec<(String, Vec<u8>)>;

/// The document to gather and what the scripts leave behind.
pub(crate) struct Done {
    pub page: Received,
    /// The last broker operation that was used.
    pub sequence: u64,
    pub sheets: Sheets,
    /// Everything that the same run needs again, once a person presses
    /// something that the finished document marks.
    pub replay: Option<Box<ScriptRequest>>,
}

pub(crate) struct Scripts {
    tab: u64,
    document: u64,
    page: Received,
    request: ScriptRequest,
    renders: Counter,
    runs: u32,
    bytes: usize,
    queue: Vec<Need>,
    waiting: Waiting,
    /// The broker counts every fetch it receives, including failed ones.
    sequence: u64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Waiting {
    Run(u64),
    File,
}

/// What the load does next.
pub(crate) enum Step {
    Go(Effect),
    Done(Box<Done>),
}

impl Scripts {
    /// None for a page that has nothing to run.
    pub fn start(
        tab: u64,
        document: u64,
        viewport: Viewport,
        page: Received,
        inline: bool,
        renders: Counter,
    ) -> Result<(Self, Effect), Box<Received>> {
        let named = page
            .body
            .windows(7)
            .any(|part| part.eq_ignore_ascii_case(b"<script"));
        if !named || page.media != MediaType::Html {
            return Err(Box::new(page));
        }
        let window = crate::Band::scan(viewport);
        let opened = SystemTime::now().duration_since(UNIX_EPOCH);
        let request = ScriptRequest {
            address: page.final_url.document_key().to_owned(),
            width: window.width,
            height: window.height,
            opened: opened.map_or(0, |time| time.as_millis() as u64),
            inline,
            last: false,
            presses: vec![],
            html: page.body.clone(),
            files: vec![],
        };
        let mut scripts = Self {
            tab,
            document,
            page,
            request,
            renders,
            runs: 0,
            bytes: 0,
            queue: vec![],
            waiting: Waiting::File,
            sequence: 1,
        };
        match scripts.run() {
            Step::Go(effect) => Ok((scripts, effect)),
            Step::Done(done) => Err(Box::new(done.page)),
        }
    }

    pub fn awaits(&self, ticket: Ticket) -> bool {
        ticket.document == self.document && self.waiting == Waiting::Run(ticket.operation)
    }

    pub fn resource(&self, ticket: Ticket) -> Option<Subresource> {
        let current = ticket.document == self.document && ticket.operation == self.sequence;
        let need = self.queue.first().filter(|_| current);
        need.filter(|_| self.waiting == Waiting::File)
            .map(|(kind, _)| *kind)
    }

    fn done(&mut self, scripted: bool) -> Step {
        let page = Received {
            final_url: self.page.final_url.clone(),
            media: self.page.media,
            body: std::mem::take(&mut self.page.body),
            style_blocks: self.page.style_blocks,
        };
        let files = self.request.files.iter();
        let sheets = files.filter_map(|((kind, name), file)| match (kind, file) {
            (Subresource::Style, Some((_, body))) => Some((name.clone(), body.clone())),
            _ => None,
        });
        let sheets = sheets.collect();
        // No file can come any more. A run that wants another goes without.
        self.request.last = true;
        let replay = scripted.then(|| Box::new(self.request.clone()));
        Step::Done(Box::new(Done {
            page,
            sequence: self.sequence,
            sheets,
            replay,
        }))
    }

    fn run(&mut self) -> Step {
        let operation = self.renders.allocate();
        let (Some(operation), true) = (operation, self.runs < RUNS) else {
            return self.done(false);
        };
        self.request.last = self.runs + 1 == RUNS || self.count(false) >= FILES;
        // A page with too much to send shows as it came.
        let id = Operation::new(self.tab, self.document, operation);
        if id
            .and_then(|id| self.request.write(std::io::sink(), id))
            .is_err()
        {
            return self.done(false);
        }
        self.runs += 1;
        self.waiting = Waiting::Run(operation);
        Step::Go(Effect::Script {
            ticket: Ticket {
                document: self.document,
                operation,
            },
            request: Box::new(self.request.clone()),
        })
    }

    fn count(&self, sheets: bool) -> usize {
        let files = self.request.files.iter();
        files
            .filter(|((kind, _), _)| (*kind == Subresource::Style) == sheets)
            .count()
    }

    fn next(&mut self) -> Step {
        let Some((role, name)) = self.queue.first().cloned() else {
            return self.run();
        };
        self.sequence += 1;
        self.waiting = Waiting::File;
        Step::Go(Effect::Fetch {
            ticket: Ticket {
                document: self.document,
                operation: self.sequence,
            },
            role,
            name,
            later: self
                .queue
                .iter()
                .skip(1)
                .filter(|(other, _)| *other == role)
                .take(crate::gather::AHEAD)
                .map(|(_, name)| name.clone())
                .collect(),
        })
    }

    /// Call only when `awaits` matched. No failure here costs the page.
    pub fn ran(&mut self, result: Result<ScriptReply, Reason>) -> Step {
        match result {
            Ok(ScriptReply::Document(html)) if html.len() <= page::HTML => {
                self.page.body = html;
                self.done(true)
            }
            Ok(ScriptReply::Needs(needs)) => {
                let (mut scripts, mut sheets) = (self.count(false), self.count(true));
                let files = &mut self.request.files;
                for need in needs {
                    // INVARIANT: A name is fetched once, whatever a later
                    // run says, and files that do not fit count as missing.
                    if files.iter().any(|(known, _)| *known == need) || self.queue.contains(&need) {
                        continue;
                    }
                    let fits = match need.0 {
                        Subresource::Style => sheets < SHEETS,
                        _ => scripts < FILES && self.bytes < BYTES,
                    };
                    if !fits {
                        files.push((need, None));
                        continue;
                    }
                    match need.0 {
                        Subresource::Style => sheets += 1,
                        _ => scripts += 1,
                    }
                    self.queue.push(need);
                }
                self.next()
            }
            _ => self.done(false),
        }
    }

    /// Call only when `resource` matched.
    pub fn attach(&mut self, result: Result<Received, BrokerFailure>) -> Result<Step, Reason> {
        let need = self.queue.remove(0);
        let file: Body = match result {
            Ok(part) if part.style_blocks != 0 => return Err(Reason::Unavailable),
            Ok(part) => {
                if need.0 != Subresource::Style {
                    self.bytes += part.body.len();
                }
                Some((part.media, part.body)).filter(|_| self.bytes <= BYTES)
            }
            // Any other failure already retired the broker's child.
            Err(failure) if failure.local() => None,
            Err(failure) => return Err(failure.reason()),
        };
        self.request.files.push((need, file));
        Ok(self.next())
    }
}
