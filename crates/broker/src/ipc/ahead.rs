//! Several parts of one page at once. The pipe still answers one request at a
//! time and in order. Each request also names the parts that follow it, and
//! this child begins those early.
use super::child::{Source, answer, content, queue};
use super::contract::Contract;
use super::reply::Content;
use super::wire::{AHEAD, ATTEMPTS};
use super::{Error, Subresource};
use crate::Outcome;
use crate::driver::Books;
use resources::broker::{
    Broker, BrokerError, Completion, Dispatch, DocumentId, Failure, RequestId,
};
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

const RULES: Contract = Contract::Public;
/// How long the pipe's side sleeps before it looks at the clock again.
const TICK: Duration = Duration::from_millis(50);

/// The scheduler of one page, shared by its transfers. It decides about each
/// of them as it does for one. Nothing here adds a limit or lifts one.
pub struct Desk {
    state: Mutex<State>,
    changed: Condvar,
    /// Outside the lock, because a transfer reads it with its clock.
    over: AtomicBool,
}

struct State {
    broker: Broker,
    /// What ended before the pipe asked for it.
    ended: HashMap<RequestId, Result<Content, Error>>,
}

impl State {
    /// The first report counts. A transfer that was retired by the clock
    /// learns of it only later and then says something less exact.
    fn end(&mut self, request: RequestId, result: Result<Content, Error>) {
        self.ended.entry(request).or_insert(result);
    }

    fn advance(
        &mut self,
        elapsed: &dyn Fn() -> Duration,
    ) -> Result<(Duration, Vec<Failure>), BrokerError> {
        let now = elapsed();
        let failures = self.broker.advance(now)?;
        for failure in &failures {
            self.end(failure.request, Err(failure.error.into()));
        }
        Ok((now, failures))
    }
}

impl Desk {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    pub fn with<T>(&self, act: impl FnOnce(&mut Broker) -> T) -> T {
        act(&mut self.state().broker)
    }

    /// The page needs nothing more, so its transfers should stop.
    pub fn over(&self) -> bool {
        self.over.load(Ordering::Acquire)
    }

    /// Take work until the page is over.
    fn work(&self, drive: &impl Fn(&Desk, Dispatch) -> Outcome) {
        let mut state = self.state();
        while !self.over() {
            let Some(work) = state.broker.dispatch() else {
                state = self.changed.wait(state).unwrap();
                continue;
            };
            let request = work.ticket.request();
            let role = work.kind;
            // A Location may lead anywhere. Cancel a refused hop before its
            // first DNS question, as the serial child does.
            if RULES.admit(&work.url).is_err() {
                let _ = state.broker.cancel(request);
                state.end(request, Err(Error::Policy));
            } else {
                let target = work.url.clone();
                drop(state);
                let result = drive(self, work).result;
                state = self.state();
                match result {
                    // The next hop is already in the queue.
                    Ok(Completion::Redirect(_)) => {}
                    Ok(Completion::Moved(url)) => state.end(request, Err(Error::Moved(url))),
                    Ok(Completion::Loaded(found))
                        if found.request == request && found.url == target =>
                    {
                        let found = content(RULES, &state.broker, found, role);
                        state.end(request, found);
                    }
                    Ok(Completion::Loaded(_)) => state.end(request, Err(Error::Stale)),
                    Err(error) => state.end(request, Err(error.into())),
                }
            }
            self.changed.notify_all();
        }
    }
}

impl Books for &Desk {
    fn with<T>(&mut self, act: impl FnOnce(&mut Broker) -> T) -> T {
        Desk::with(self, act)
    }

    fn advance(
        &mut self,
        elapsed: &dyn Fn() -> Duration,
    ) -> Result<(Duration, Vec<Failure>), BrokerError> {
        let ended = self.state().advance(elapsed)?;
        if !ended.1.is_empty() {
            self.changed.notify_all();
        }
        Ok(ended)
    }
}

/// The pipe's side of the desk.
struct Ahead<'a> {
    desk: &'a Desk,
    base: Option<DocumentId>,
    /// Parts that were begun and not asked for yet.
    begun: Vec<(Subresource, String, RequestId)>,
    /// INVARIANT: Parts begun early count like the others. At the limit no
    /// more begin early, and the pipe's own count ends the page.
    attempts: u64,
    start: Instant,
}

impl Ahead<'_> {
    fn begin(&mut self, kind: Option<Subresource>, name: &str) -> Result<RequestId, Error> {
        self.attempts += 1;
        let broker = &mut self.desk.state().broker;
        queue(RULES, broker, self.base, kind, name)
    }
}

impl Source for Ahead<'_> {
    fn load(&mut self, kind: Option<Subresource>, names: &[&str]) -> Result<Content, Error> {
        let elapsed = || self.start.elapsed();
        self.desk.state().advance(&elapsed)?;
        let name = names[0];
        let known = self
            .begun
            .iter()
            .position(|(role, begun, _)| Some(*role) == kind && begun == name);
        let request = match known {
            Some(at) => self.begun.remove(at).2,
            None => self.begin(kind, name)?,
        };
        if let Some(role) = kind {
            for name in &names[1..] {
                let known = |(other, begun, _): &(Subresource, String, RequestId)| {
                    *other == role && begun == name
                };
                let full = self.begun.len() >= AHEAD || self.attempts >= ATTEMPTS;
                if full || self.begun.iter().any(known) {
                    continue;
                }
                // A refusal is reported when the pipe asks for this part.
                if let Ok(id) = self.begin(kind, name) {
                    self.begun.push((role, (*name).to_owned(), id));
                }
            }
        }
        self.desk.changed.notify_all();
        let mut state = self.desk.state();
        loop {
            state.advance(&|| self.start.elapsed())?;
            if let Some(result) = state.ended.remove(&request) {
                let content = result?;
                self.base = Some(request.document());
                return Ok(content);
            }
            state = self.desk.changed.wait_timeout(state, TICK).unwrap().0;
        }
    }
}

/// As `serve_public`, with up to six transfers at once. `drive` runs on
/// several threads and has to stop soon after the desk is over.
pub fn serve_ahead(
    tab: u64,
    document: u64,
    input: impl BufRead,
    output: impl Write,
    drive: impl Fn(&Desk, Dispatch, &Instant) -> Outcome + Sync,
) -> Result<(), Error> {
    let desk = &Desk {
        state: Mutex::new(State {
            broker: RULES.broker(),
            ended: HashMap::new(),
        }),
        changed: Condvar::new(),
        over: AtomicBool::new(false),
    };
    let start = Instant::now();
    let drive = &|desk: &Desk, work: Dispatch| drive(desk, work, &start);
    std::thread::scope(|threads| {
        for _ in 0..=AHEAD {
            threads.spawn(move || desk.work(drive));
        }
        let source = Ahead {
            desk,
            base: None,
            begun: vec![],
            attempts: 0,
            start,
        };
        let served = answer(RULES, tab, document, input, output, source);
        // Set it under the lock, or a worker about to sleep could miss it.
        let state = desk.state();
        desk.over.store(true, Ordering::Release);
        drop(state);
        desk.changed.notify_all();
        served
    })
}
