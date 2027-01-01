//! A synthetic host. It answers effects, keeps replies for retired work so
//! a test can deliver them late, and checks every effect against the rules.
#![allow(dead_code, reason = "Each suite uses a different part of the host.")]
pub mod effects;
mod rules;

use protocol::{HitRegion, Phase, References, Window};
use resources::{MediaType, Subresource, Url};
pub use rules::Rules;
use session::{
    Band, BrokerFailure, Counter, Effect, Event, Painted, Reason, Received, Tab, Ticket, Viewport,
};

pub const SMALL: (u16, u16) = (20, 10);
pub const LARGE: (u16, u16) = (30, 15);

/// Content height depends on width, as reflow would make it.
pub fn extent(width: u16) -> u32 {
    if width == SMALL.0 { 35 } else { 25 }
}

pub fn size((width, height): (u16, u16)) -> Viewport {
    Viewport::new(width, height).unwrap()
}

#[derive(Clone)]
pub enum Work {
    Open(Url),
    Scan(Phase),
    Fetch(Subresource),
    Raster(Band),
}

pub struct Host {
    pub tab: Tab,
    pub rules: Rules,
    /// Work not yet answered, including work whose document was cancelled.
    pub waiting: Vec<(Ticket, Work)>,
    pub answered: Option<(Ticket, Work)>,
    pub offer: u64,
    /// What every stylesheet says.
    pub sheet: &'static [u8],
}

impl Host {
    pub fn new() -> Self {
        let tab = Tab::new(3, size(SMALL), Counter::after(6), Counter::after(90)).unwrap();
        Self {
            tab,
            rules: Rules::new(size(SMALL)),
            waiting: vec![],
            answered: None,
            offer: 0,
            sheet: b"p{}",
        }
    }

    pub fn send(&mut self, event: Event) -> Vec<Effect> {
        self.rules.before(&self.tab, &event);
        let effects = self.tab.handle(event);
        self.rules.after(&self.tab, &effects);
        for effect in &effects {
            let work = match effect {
                Effect::Open { ticket, url } => (*ticket, Work::Open(url.clone())),
                Effect::Scan { ticket, phase, .. } => (*ticket, Work::Scan(*phase)),
                Effect::Fetch { ticket, role, .. } => (*ticket, Work::Fetch(*role)),
                Effect::Raster { ticket, band, .. } => (*ticket, Work::Raster(*band)),
                Effect::Fail { retry, .. } => {
                    self.offer = retry.unwrap_or(self.offer);
                    continue;
                }
                _ => continue,
            };
            self.waiting.push(work);
        }
        effects
    }

    pub fn go(&mut self, path: &str) -> Vec<Effect> {
        self.send(Event::Navigate {
            address: format!("https://fixture.test{path}"),
        })
    }

    /// Answer the oldest unanswered work that is live or, instead, retired.
    pub fn answer(&mut self, live: bool, skip: usize, ok: bool) -> Vec<Effect> {
        let is_live = |t: &Ticket| self.rules.live(t.document);
        let found = self.waiting.iter().enumerate();
        let mut found = found.filter(|(_, (ticket, _))| is_live(ticket) == live);
        let Some(index) = found.nth(skip).map(|(index, _)| index) else {
            return vec![];
        };
        let (ticket, work) = self.waiting.remove(index);
        self.answered = Some((ticket, work.clone()));
        self.reply(ticket, work, ok)
    }

    pub fn repeat(&mut self) -> Vec<Effect> {
        match self.answered.clone() {
            Some((ticket, work)) => self.reply(ticket, work, true),
            None => vec![],
        }
    }

    fn reply(&mut self, ticket: Ticket, work: Work, ok: bool) -> Vec<Effect> {
        let event = match work {
            Work::Open(url) => Event::Broker {
                ticket,
                result: failing(ok, || {
                    received(url.document_key(), MediaType::Html, b"<p>x")
                }),
            },
            Work::Fetch(role) => Event::Broker {
                ticket,
                result: failing(ok, || match role {
                    Subresource::Style => {
                        received("https://fixture.test/s.css", MediaType::Css, self.sheet)
                    }
                    Subresource::Image => {
                        received("https://fixture.test/i.gif", MediaType::Gif, b"GIF89a")
                    }
                    other => panic!("nothing here asks for {other:?}"),
                }),
            },
            Work::Scan(phase) => {
                let names = match phase {
                    Phase::Sheets => vec!["s.css".into()],
                    Phase::Images => vec!["i.gif".into()],
                };
                if ok && self.tab.awaiting(ticket).is_some() {
                    self.rules.admit(ticket.document, phase, &names);
                }
                Event::Scanned {
                    ticket,
                    result: ok.then_some(References { names }).ok_or(Reason::Renderer),
                }
            }
            Work::Raster(band) => Event::Painted {
                ticket,
                result: ok.then(|| painted(band)).ok_or(Reason::Renderer),
            },
        };
        let effects = self.send(event);
        // Every good reply here is valid. Work the view has outgrown must be
        // dropped quietly, not reported to the person as a crash.
        let failed = effects.iter().any(|e| matches!(e, Effect::Fail { .. }));
        assert!(!(ok && failed), "a good reply was reported as a failure");
        effects
    }

    /// Answer everything live until the tab is idle.
    pub fn settle(&mut self) -> Vec<Effect> {
        let mut all = vec![];
        while self
            .waiting
            .iter()
            .any(|(t, _)| self.rules.live(t.document))
        {
            all.extend(self.answer(true, 0, true));
        }
        all
    }

    pub fn load(&mut self, path: &str) -> Vec<Effect> {
        let mut all = self.go(path);
        all.extend(self.settle());
        all
    }

    pub fn url(&self) -> &str {
        self.tab.address().map_or("", Url::as_str)
    }
}

fn failing(ok: bool, reply: impl Fn() -> Received) -> Result<Received, BrokerFailure> {
    ok.then(reply).ok_or(BrokerFailure::Transport)
}

pub fn received(url: &str, media: MediaType, body: &[u8]) -> Received {
    Received {
        final_url: Url::parse(url).unwrap(),
        media,
        style_blocks: 0,
        body: body.to_vec(),
    }
}

/// The top row of every frame links to /b, under an inert left half.
pub fn painted(band: Band) -> Painted {
    let (width, height) = (band.viewport.width(), band.viewport.height());
    let hit = |right, target: Option<&str>| HitRegion {
        left: 0,
        top: 0,
        right,
        bottom: 1,
        target: target.map(str::to_owned),
    };
    Painted {
        pan: None,
        window: Window {
            width,
            height,
            offset: band.offset,
        },
        rgba: vec![255; usize::from(width) * usize::from(height) * 4],
        hits: vec![hit(width, Some("/b")), hit(width / 2, None)],
        content_height: extent(width),
        title: "Fixture".into(),
    }
}
