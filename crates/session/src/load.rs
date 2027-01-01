#![forbid(unsafe_code)]
use crate::gather::Gather;
use crate::history::Plan;
use crate::scripts::{Scripts, Sheets};
use crate::surface::{Arrival, Surface};
use crate::{
    Band, BrokerFailure, Counter, Effect, Frame, Painted, Reason, Received, Ticket, Viewport,
};
use protocol::References;
use resources::Url;

mod scripting;

/// One provisional document. It owns everything a commit needs and touches
/// nothing visible, so dropping it is a complete cancellation.
pub(crate) struct Load {
    pub document: u64,
    pub plan: Plan,
    pub search_allowed: bool,
    /// For the presses on this page, if its scripts ran.
    replay: Option<Box<protocol::ScriptRequest>>,
    stage: Stage,
}

/// Derive the expected media from the outstanding call, never from a reply.
pub(crate) enum BrokerRole {
    Document,
    Fetch(resources::Subresource),
}

enum Stage {
    Opening,
    Scripting(Box<Scripts>),
    // Only allocate the manifest or provisional surface during its own
    // stage. Keeping either inline bloats every pending open.
    Gathering(Box<Gather>),
    Painting { base: Url, surface: Box<Surface> },
}

/// What the first accepted frame hands to the tab in one step.
pub(crate) struct Ready {
    pub plan: Plan,
    pub surface: Surface,
    pub frame: Frame,
    pub title: String,
}

/// Shared values that belong to the tab rather than to one load.
pub(crate) struct Context {
    pub tab: u64,
    pub viewport: Viewport,
    pub renders: Counter,
    /// Whether this build has a script worker to send pages to.
    pub scripts: bool,
}

impl Load {
    pub fn open(document: u64, plan: Plan) -> (Self, Effect) {
        let effect = Effect::Open {
            ticket: Ticket {
                document,
                operation: 1,
            },
            url: plan.entry.url.clone(),
        };
        let stage = Stage::Opening;
        (
            Self {
                document,
                plan,
                search_allowed: false,
                replay: None,
                stage,
            },
            effect,
        )
    }

    /// Everything arrived during an earlier visit. Only a frame is missing.
    pub fn recalled(plan: Plan, surface: Surface, search_allowed: bool) -> Self {
        let mut base = plan.entry.url.clone();
        if let Some(whole) = base.fragment().and_then(|_| base.join_web("").ok()) {
            base = whole;
        }
        Self {
            document: surface.document(),
            plan,
            search_allowed,
            replay: None,
            stage: Stage::Painting {
                base,
                surface: Box::new(surface),
            },
        }
    }

    pub fn gather(&self) -> Option<&Gather> {
        match &self.stage {
            Stage::Gathering(gather) => Some(gather),
            _ => None,
        }
    }

    pub fn scripting(&self, ticket: Ticket) -> bool {
        matches!(&self.stage, Stage::Scripting(scripts) if scripts.awaits(ticket))
    }

    pub fn surface(&mut self) -> Option<&mut Surface> {
        match &mut self.stage {
            Stage::Painting { surface, .. } => Some(surface),
            _ => None,
        }
    }

    pub fn running(&self, ticket: Ticket) -> Option<Band> {
        match &self.stage {
            Stage::Painting { surface, .. } => surface.running(ticket),
            _ => None,
        }
    }

    /// Broker and launcher numbers can coincide. Only an open or an
    /// outstanding resource fetch owns a broker ticket.
    pub fn broker_role(&self, ticket: Ticket) -> Option<BrokerRole> {
        match &self.stage {
            Stage::Opening => (ticket.document == self.document && ticket.operation == 1)
                .then_some(BrokerRole::Document),
            Stage::Scripting(scripts) => scripts.resource(ticket).map(BrokerRole::Fetch),
            Stage::Gathering(gather) => gather.resource(ticket).map(BrokerRole::Fetch),
            Stage::Painting { .. } => None,
        }
    }

    /// A mismatched ticket is a late reply. It changes nothing.
    pub fn broker(
        &mut self,
        ticket: Ticket,
        result: Result<Received, BrokerFailure>,
        context: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<(), Reason> {
        // Rust callers can deliver events without the C admission check.
        if self.broker_role(ticket).is_none() {
            return Ok(());
        }
        match &mut self.stage {
            Stage::Opening => {
                let mut page = result.map_err(BrokerFailure::reason)?;
                // INVARIANT: No renderer reply or obsolete scan can grant
                // access. Keep the permission on the provisional load.
                self.search_allowed = page.style_blocks & resources::page::SEARCH != 0;
                let inline = page.style_blocks & resources::page::INLINE != 0;
                page.style_blocks &= !(resources::page::SEARCH | resources::page::INLINE);
                if context.scripts {
                    let (tab, document) = (context.tab, self.document);
                    let renders = context.renders.clone();
                    match Scripts::start(tab, document, context.viewport, page, inline, renders) {
                        Ok((scripts, effect)) => {
                            self.stage = Stage::Scripting(Box::new(scripts));
                            out.push(effect);
                            return Ok(());
                        }
                        Err(whole) => page = *whole,
                    }
                }
                self.gather_from(page, 1, vec![], context, out)
            }
            Stage::Scripting(scripts) => {
                let step = scripts.attach(result)?;
                self.follow(step, context, out)
            }
            Stage::Gathering(gather) => {
                out.extend(gather.attach(result)?);
                self.advance(context, out)
            }
            Stage::Painting { .. } => Ok(()),
        }
    }

    fn gather_from(
        &mut self,
        page: Received,
        sequence: u64,
        sheets: Sheets,
        context: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<(), Reason> {
        let (gather, scan) = Gather::start(
            context.tab,
            self.document,
            context.viewport,
            page,
            (sequence, sheets),
            context.renders.clone(),
        )?;
        self.stage = Stage::Gathering(Box::new(gather));
        out.push(scan);
        Ok(())
    }

    pub fn scanned(
        &mut self,
        ticket: Ticket,
        result: Result<References, Reason>,
        context: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<(), Reason> {
        let Stage::Gathering(gather) = &mut self.stage else {
            return Ok(());
        };
        if gather.names(ticket).is_none() {
            return Ok(());
        }
        gather.accept(result?)?;
        self.advance(context, out)
    }

    fn advance(&mut self, context: &Context, out: &mut Vec<Effect>) -> Result<(), Reason> {
        let Stage::Gathering(gather) = &mut self.stage else {
            return Ok(());
        };
        if gather.advance(out)? {
            return Ok(());
        }
        let Stage::Gathering(gather) = std::mem::replace(&mut self.stage, Stage::Opening) else {
            unreachable!("the stage was matched above");
        };
        let base = gather.base.clone();
        let mut surface = Surface::new(
            self.document,
            gather.finish()?,
            // The scans used the size at open. Paint at the current one.
            context.viewport,
            self.plan.entry.scroll,
            context.renders.clone(),
        );
        surface.answers_presses(self.replay.take());
        out.extend(surface.paint()?);
        self.stage = Stage::Painting {
            base,
            surface: Box::new(surface),
        };
        Ok(())
    }

    /// Returns the load itself while it still needs a frame.
    pub fn painted(
        mut self,
        result: Result<Painted, Reason>,
        out: &mut Vec<Effect>,
    ) -> (Self, Result<Option<Ready>, Reason>) {
        let Stage::Painting { base, mut surface } =
            std::mem::replace(&mut self.stage, Stage::Opening)
        else {
            unreachable!("the caller matched a running raster");
        };
        let outcome = match surface.arrive(result) {
            Arrival::Failed(reason) => Err(reason),
            // The restored scroll was past the end, or the window changed.
            // Commit only a frame that covers the view as it is now.
            Arrival::Obsolete => match surface.paint() {
                Ok(next) => {
                    out.extend(next);
                    self.stage = Stage::Painting { base, surface };
                    Ok(None)
                }
                Err(reason) => Err(reason),
            },
            Arrival::Ready { frame, title } => {
                let mut plan = self.plan.clone();
                plan.entry.url = committed(&plan.entry.url, base);
                Ok(Some(Ready {
                    plan,
                    surface: *surface,
                    frame,
                    title,
                }))
            }
        };
        (self, outcome)
    }
}

/// The broker never sees a fragment. Carry the requested one across any
/// redirect, unless the longer final path leaves no room for it.
fn committed(requested: &Url, base: Url) -> Url {
    requested
        .fragment()
        .and_then(|fragment| base.join(&format!("#{fragment}")).ok())
        .unwrap_or(base)
}
