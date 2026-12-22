//! Stands in for the Swift shell. It uses the C interface alone and treats
//! every effect as an instruction, with no navigation logic of its own.
use broker::ipc::{Error, Tab};
use resources::{Delivery, MediaType, Subresource};
use session::ffi::*;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::AtomicBool;

const TAB: u64 = 9;

#[derive(Clone)]
pub struct Taken {
    pub record: Record,
    pub text: String,
    pub data: Vec<u8>,
}

enum Reply {
    Broker(Taken, Result<Delivery, Error>),
    Renderer(Taken, Option<Vec<u8>>),
}

pub struct Shell {
    session: *mut Session,
    broker: Tab,
    renderer: PathBuf,
    /// The visible frame, as a click would name it.
    frame: (u64, u64),
    pub fetched: usize,
    /// Keep the answer to this step instead of delivering it.
    pub hold: Option<usize>,
    held: Option<Reply>,
}

impl Drop for Shell {
    fn drop(&mut self) {
        // SAFETY: Shell owns the session and makes no later call.
        unsafe { session_free(self.session) };
    }
}

impl Shell {
    pub fn new(broker: &Path, renderer: &Path, (width, height): (u16, u16)) -> Self {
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
            broker: Tab::new(TAB, broker).unwrap(),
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
                Some(Reply::Broker(effect.clone(), result))
            }
            3 => {
                self.fetched += 1;
                let role = match effect.record.role {
                    1 => Subresource::Style,
                    _ => Subresource::Image,
                };
                let result = self.broker.fetch(document, role, &effect.text, &go);
                Some(Reply::Broker(effect.clone(), result))
            }
            2 | 4 => Some(Reply::Renderer(effect.clone(), self.render(effect))),
            5 | 6 => {
                self.frame = (document, operation);
                None
            }
            _ => None,
        }
    }

    /// One disposable process per call. Its fuel limit ends a runaway guest.
    fn render(&self, effect: &Taken) -> Option<Vec<u8>> {
        let mode = ["", "--sheets", "--images", "--raster"][usize::from(effect.record.mode)];
        let ids = [TAB, effect.record.document, effect.record.operation];
        let mut child = Command::new(&self.renderer)
            .args(ids.map(|id| id.to_string()))
            .arg(mode)
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        // The child reads its whole request before it writes anything.
        child.stdin.take().unwrap().write_all(&effect.data).unwrap();
        let mut reply = vec![];
        child
            .stdout
            .take()
            .unwrap()
            .read_to_end(&mut reply)
            .unwrap();
        child.wait().unwrap().success().then_some(reply)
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
            Reply::Broker(effect, result) => self.receipt(&effect, result),
        }
    }

    fn receipt(&mut self, effect: &Taken, result: Result<Delivery, Error>) -> i32 {
        let (status, http_status) = match &result {
            Ok(_) => (0, 0),
            Err(Error::Denied) => (1, 0),
            Err(Error::Transport) => (3, 0),
            Err(Error::Protocol) => (4, 0),
            Err(Error::Certificate) => (5, 0),
            Err(Error::Missing) => (6, 404),
            Err(Error::HttpStatus(code)) => (6, *code),
            Err(Error::Policy) => (7, 0),
            Err(Error::Limit) => (8, 0),
            Err(Error::Timeout) => (9, 0),
            Err(_) => (10, 0),
        };
        let delivery = result.ok();
        let media = delivery.as_ref().map_or(0, |d| match d.media {
            MediaType::Html => 1,
            MediaType::Css => 2,
            MediaType::Png => 3,
            MediaType::Jpeg => 4,
            MediaType::Gif => 5,
        });
        if let Some(delivery) = &delivery {
            let ids = [delivery.tab, delivery.document, delivery.sequence];
            // The session's own count must match the broker's wire sequence.
            assert_eq!(ids, [TAB, effect.record.document, effect.record.operation]);
        }
        let url = delivery.as_ref().map_or("", |d| d.final_url.as_str());
        let body = delivery.as_ref().map_or(&[][..], |d| &d.body);
        let receipt = Receipt {
            document: effect.record.document,
            operation: effect.record.operation,
            status,
            http_status,
            media,
            url: url.as_ptr(),
            url_length: url.len(),
            body: body.as_ptr(),
            body_length: body.len(),
        };
        // SAFETY: One owner. The receipt and both buffers outlive the call.
        unsafe { session_broker(self.session, &receipt) }
    }
}
