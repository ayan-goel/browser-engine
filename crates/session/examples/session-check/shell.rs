//! Stands in for the Swift shell. It uses the C interface alone and treats
//! every effect as an instruction, with no navigation logic of its own.
use broker::ipc::Error;
use broker::pool::{Client, Pool};
use resources::{Delivery, Subresource};
use session::ffi::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

pub(super) const TAB: u64 = 9;

#[derive(Clone)]
pub struct Taken {
    pub record: Record,
    pub text: String,
    pub title: String,
    pub data: Vec<u8>,
}

enum Reply {
    Broker(Taken, Result<Delivery, Error>, u8),
    Renderer(Taken, Option<Vec<u8>>),
}

pub struct Shell<'a> {
    session: *mut Session,
    broker: Client<'a>,
    renderer: PathBuf,
    /// The visible frame, as a click would name it.
    frame: (u64, u64),
    pub fetched: usize,
    /// Keep the answer to this step instead of delivering it.
    pub hold: Option<usize>,
    held: Option<Reply>,
}

impl Drop for Shell<'_> {
    fn drop(&mut self) {
        // SAFETY: Shell owns the session and makes no later call.
        unsafe { session_free(self.session) };
    }
}

impl<'a> Shell<'a> {
    pub fn new(broker: &'a Pool, renderer: &Path, (width, height): (u16, u16)) -> Self {
        let launcher = session_launcher_new(0);
        // SAFETY: The session retains the count, so the handle can go first.
        let session = unsafe {
            let session = session_new(TAB, width, height, launcher);
            session_launcher_free(launcher);
            session
        };
        assert!(!session.is_null() && renderer.is_absolute());
        Self {
            session,
            broker: broker.client(TAB).unwrap(),
            renderer: renderer.into(),
            frame: (0, 0),
            fetched: 0,
            hold: None,
            held: None,
        }
    }

    pub fn go(&mut self, address: &str) -> Vec<Taken> {
        self.fetched = 0;
        // SAFETY: One owner and a string that outlives the call.
        let status = unsafe { session_navigate(self.session, address.as_ptr(), address.len()) };
        self.run(status)
    }

    pub fn command(&mut self, command: u32, value: u64) -> Vec<Taken> {
        // SAFETY: One owner.
        let status = unsafe { session_command(self.session, command, value) };
        self.run(status)
    }

    pub fn click(&mut self, x: u16, y: u16) -> Vec<Taken> {
        let (document, operation) = self.frame;
        // SAFETY: One owner.
        let status = unsafe { session_activate(self.session, document, operation, x, y) };
        self.run(status)
    }

    pub fn resize(&mut self, width: u16, height: u16) -> Vec<Taken> {
        // SAFETY: One owner.
        self.run(unsafe { session_resize(self.session, width, height) })
    }

    pub fn scroll(&mut self, offset: u32) -> Vec<Taken> {
        // SAFETY: One owner.
        self.run(unsafe { session_scroll(self.session, self.frame.0, offset) })
    }

    pub fn held_renderer(&mut self) -> &mut [u8] {
        let Some(Reply::Renderer(_, Some(bytes))) = &mut self.held else {
            panic!("expected a complete renderer reply")
        };
        bytes
    }

    pub fn held_receipt(&mut self) -> (&mut Result<Delivery, Error>, &mut u8) {
        let Some(Reply::Broker(_, result, bits)) = &mut self.held else {
            panic!("expected a broker receipt")
        };
        (result, bits)
    }

    pub fn release(&mut self) -> Vec<Taken> {
        let reply = self.held.take().expect("no reply was held");
        let status = self.deliver(reply);
        self.run(status)
    }

    /// Carry out effects until nothing is running.
    fn run(&mut self, status: i32) -> Vec<Taken> {
        assert_eq!(status, ACCEPTED);
        let mut all = vec![];
        let mut step = 0;
        loop {
            let mut reply = None;
            for effect in self.take() {
                let next = self.perform(&effect);
                assert!(reply.is_none() || next.is_none(), "parallel work");
                reply = reply.or(next);
                all.push(effect);
            }
            let Some(reply) = reply else { return all };
            if self.hold == Some(step) {
                self.hold = None;
                self.held = Some(reply);
                return all;
            }
            step += 1;
            assert_eq!(self.deliver(reply), ACCEPTED);
        }
    }

    fn take(&mut self) -> Vec<Taken> {
        let mut effects = vec![];
        let mut record = Record::default();
        // SAFETY: One owner, and each buffer has exactly the stated size.
        while unsafe { session_next(self.session, &mut record) } {
            let copy = |part, length: u32| {
                let mut bytes = vec![0; length as usize];
                let session = self.session;
                // SAFETY: As above. The destination is a fresh allocation.
                let n = unsafe { session_copy(session, part, bytes.as_mut_ptr(), bytes.len()) };
                assert_eq!(n, bytes.len());
                bytes
            };
            effects.push(Taken {
                record,
                text: String::from_utf8(copy(1, record.text_length)).unwrap(),
                title: String::from_utf8(copy(2, record.title_length)).unwrap(),
                data: copy(3, record.data_length),
            });
        }
        effects
    }

    fn perform(&mut self, effect: &Taken) -> Option<Reply> {
        let go = AtomicBool::new(false);
        let Record {
            document,
            operation,
            ..
        } = effect.record;
        match effect.record.kind {
            1 => {
                let result = self.broker.navigate(document, &effect.text, &go);
                // Read the mask while this exact document owns the child.
                // A held receipt may be delivered after the lease ends.
                let bits = if result.is_ok() {
                    self.broker.style_blocks(document).unwrap()
                } else {
                    0
                };
                Some(Reply::Broker(effect.clone(), result, bits))
            }
            3 => {
                self.fetched += 1;
                let role = match effect.record.role {
                    1 => Subresource::Style,
                    _ => Subresource::Image,
                };
                // Further lines only announce what follows.
                let name = effect.text.split('\n').next().unwrap();
                let result = self
                    .broker
                    .fetch_next([TAB, document, operation], role, name, &go);
                Some(Reply::Broker(effect.clone(), result, 0))
            }
            2 | 4 => Some(Reply::Renderer(
                effect.clone(),
                super::service::render(&self.renderer, effect),
            )),
            5 | 6 => {
                self.frame = (document, operation);
                None
            }
            _ => None,
        }
    }

    fn deliver(&mut self, reply: Reply) -> i32 {
        match reply {
            Reply::Renderer(effect, bytes) => {
                let Record {
                    document,
                    operation,
                    ..
                } = effect.record;
                let status = u32::from(bytes.is_none());
                let bytes = bytes.unwrap_or_default();
                let (reply, length) = (bytes.as_ptr(), bytes.len());
                // SAFETY: One owner and a buffer that outlives the call.
                unsafe { session_render(self.session, document, operation, status, reply, length) }
            }
            Reply::Broker(effect, result, bits) => {
                // SAFETY: This shell alone owns the live session.
                unsafe { super::service::receipt(self.session, &effect, result, bits) }
            }
        }
    }
}
