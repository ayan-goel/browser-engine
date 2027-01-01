#![forbid(unsafe_code)]
use crate::scripts::Sheets;
use crate::{Band, BrokerFailure, Counter, Effect, Packet, Reason, Received, Ticket, Viewport};
use protocol::{Error, Operation, PageAssembly, Phase, References};
use resources::{Get, MediaType, Subresource, Url};

/// Calls after the one that opens a document. The broker has the same limit.
const ATTEMPTS: u64 = 128;
/// Parts that one fetch announces. The broker begins no more than this early.
pub(crate) const AHEAD: usize = 5;

/// Both discovery passes and their fetches, one operation at a time.
pub(crate) struct Gather {
    tab: u64,
    document: u64,
    pub base: Url,
    assembly: PageAssembly,
    phase: Phase,
    waiting: Waiting,
    /// The broker counts every fetch it receives, including failed ones.
    sequence: u64,
    renders: Counter,
    /// Whether a sheet of this round may name another one.
    imports: bool,
    /// What the page's scripts already needed. Nothing is fetched twice.
    sheets: Sheets,
}

#[derive(Clone, Copy)]
enum Waiting {
    Names(Operation),
    Resource,
    Nothing,
}

/// The guest owns its limits. Anything else wrong with names is its fault.
fn names_refused(error: Error) -> Reason {
    match error {
        Error::Limit => Reason::TooLarge,
        _ => Reason::Renderer,
    }
}

/// A hint that saves most pages a scan. Only the renderer reads sheets.
fn mentions_import(sheet: &[u8]) -> bool {
    let word = b"@import";
    sheet
        .windows(word.len())
        .any(|part| part[0] == b'@' && part.eq_ignore_ascii_case(word))
}

impl Gather {
    pub fn start(
        tab: u64,
        document: u64,
        viewport: Viewport,
        page: Received,
        (sequence, sheets): (u64, Sheets),
        renders: Counter,
    ) -> Result<(Self, Effect), Reason> {
        // The broker service follows moves between origins with a fresh child
        // for each, so the last address names the peer that sent these bytes.
        if Get::public_document(page.final_url.clone()).is_err()
            || page.final_url.fragment().is_some()
        {
            return Err(Reason::Unavailable);
        }
        if page.media != MediaType::Html {
            return Err(Reason::Unsupported);
        }
        let window = Band::scan(viewport);
        let assembly =
            PageAssembly::with_style_blocks(tab, document, window, page.body, page.style_blocks)
                .map_err(|error| match error {
                    Error::Limit => Reason::TooLarge,
                    _ => Reason::Unavailable,
                })?;
        let mut gather = Self {
            tab,
            document,
            base: page.final_url,
            assembly,
            phase: Phase::Sheets,
            waiting: Waiting::Nothing,
            sequence,
            renders,
            imports: false,
            sheets,
        };
        let scan = gather.scan(Phase::Sheets)?;
        Ok((gather, scan))
    }

    pub fn names(&self, ticket: Ticket) -> Option<Phase> {
        match self.waiting {
            Waiting::Names(id) if id.ids() == [self.tab, ticket.document, ticket.operation] => {
                Some(self.phase)
            }
            _ => None,
        }
    }

    fn role(&self) -> Subresource {
        match self.phase {
            Phase::Sheets => Subresource::Style,
            Phase::Images => Subresource::Image,
        }
    }

    pub fn resource(&self, ticket: Ticket) -> Option<Subresource> {
        (matches!(self.waiting, Waiting::Resource) && self.ticket(self.sequence) == ticket)
            .then(|| self.role())
    }

    fn ticket(&self, operation: u64) -> Ticket {
        Ticket {
            document: self.document,
            operation,
        }
    }

    fn scan(&mut self, phase: Phase) -> Result<Effect, Reason> {
        let operation = self.renders.allocate().ok_or(Reason::Unavailable)?;
        // The manifest and the launcher must agree even when another tab
        // draws operations between the two scans.
        let id = Operation::new(self.tab, self.document, operation).map_err(names_refused)?;
        let scan = self.assembly.begin(phase, id).map_err(names_refused)?;
        self.phase = phase;
        self.waiting = Waiting::Names(id);
        Ok(Effect::Scan {
            ticket: self.ticket(operation),
            phase,
            packet: Packet(scan.request),
        })
    }

    /// Call only when `names` matched. The manifest admits every name before
    /// one of them can be fetched.
    pub fn accept(&mut self, names: References) -> Result<(), Reason> {
        let Waiting::Names(id) = self.waiting else {
            return Err(Reason::Renderer);
        };
        self.waiting = Waiting::Nothing;
        self.assembly.accept(id, names).map_err(names_refused)
    }

    /// Call only when `resource` matched. A local failure leaves the page
    /// without this sheet or image. Nothing asks for it again.
    pub fn attach(
        &mut self,
        result: Result<Received, BrokerFailure>,
    ) -> Result<Option<Effect>, Reason> {
        self.waiting = Waiting::Nothing;
        let name = self.assembly.next_name().ok_or(Reason::Unavailable)?;
        let name = name.to_owned();
        let reason = match result {
            Ok(part)
                if part.style_blocks != 0
                    || Get::public_document(part.final_url.clone()).is_err()
                    || part.final_url.fragment().is_some() =>
            {
                return Err(Reason::Unavailable);
            }
            Ok(part) => {
                let imports = self.phase == Phase::Sheets && mentions_import(&part.body);
                match self.assembly.attach(&name, part.media, part.body) {
                    Ok(()) => {
                        self.imports |= imports;
                        return Ok(None);
                    }
                    Err(Error::Limit) => Reason::TooLarge,
                    Err(_) => Reason::Unsupported,
                }
            }
            Err(failure) if failure.local() => failure.reason(),
            Err(failure) => return Err(failure.reason()),
        };
        self.omit(name, reason).map(Some)
    }

    fn omit(&mut self, mut name: String, reason: Reason) -> Result<Effect, Reason> {
        self.assembly.omit(&name).map_err(|_| Reason::Unavailable)?;
        // Queries can identify a visit. They belong to the exact request
        // and manifest only, never to the diagnostic shown by the shell.
        if let Some(mark) = name.find('?') {
            name.truncate(mark);
        }
        Ok(Effect::Omit {
            document: self.document,
            name,
            reason,
        })
    }

    /// The next fetch or scan. False means the manifest is complete.
    pub fn advance(&mut self, out: &mut Vec<Effect>) -> Result<bool, Reason> {
        while let Some(name) = self.assembly.next_name().map(str::to_owned) {
            let role = self.role();
            // Refuse a bad join here. The broker would refuse it before
            // sending and its sequence would no longer match this one.
            let part = Get::public_document(self.base.clone())
                .and_then(|page| page.subresource(role, &name));
            let Ok(part) = part else {
                out.push(self.omit(name, Reason::Address)?);
                continue;
            };
            let address = part.url().document_key();
            let here = |(known, _): &(String, _)| role == Subresource::Style && known == address;
            if let Some(at) = self.sheets.iter().position(here) {
                let (_, body) = self.sheets.swap_remove(at);
                out.extend(self.attach(Ok(Received {
                    final_url: self.base.clone(),
                    media: MediaType::Css,
                    body,
                    style_blocks: 0,
                }))?);
                continue;
            }
            // The broker answers only so many calls for one page, and scripts
            // may have used some of them.
            if self.sequence > ATTEMPTS {
                out.push(self.omit(name, Reason::TooLarge)?);
                continue;
            }
            self.sequence += 1;
            self.waiting = Waiting::Resource;
            // A sheet that is here already is never asked for, so it must not
            // be announced either. Only the first round of sheets has any.
            let later = match self.sheets.is_empty() {
                true => self.assembly.later_names(AHEAD),
                false => vec![],
            };
            out.push(Effect::Fetch {
                ticket: self.ticket(self.sequence),
                role,
                name,
                later,
            });
            return Ok(true);
        }
        if self.phase == Phase::Sheets {
            if std::mem::take(&mut self.imports) && self.assembly.can_repeat() {
                out.push(self.scan(Phase::Sheets)?);
                return Ok(true);
            }
            out.push(self.scan(Phase::Images)?);
            return Ok(true);
        }
        Ok(false)
    }

    pub fn finish(self) -> Result<Packet, Reason> {
        self.assembly.finish().map(Packet).map_err(names_refused)
    }
}
