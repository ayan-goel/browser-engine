use super::wire::{HEADER, Reply, Request};
use std::io::{Read, Write};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::thread;

pub enum Event {
    Reply(Reply, Vec<u8>),
    /// The pipe ended or carried anything other than one valid reply.
    Closed,
}

/// One disposable worker bound to one document for its whole lifetime.
pub struct Peer {
    child: Child,
    input: Option<ChildStdin>,
}

fn read(output: &mut ChildStdout, document: u32) -> Option<Event> {
    let mut header = [0; HEADER];
    output.read_exact(&mut header).ok()?;
    let reply = Reply::decode(&header).filter(|reply| reply.document == document)?;
    let mut pixels = vec![0; reply.payload()];
    output.read_exact(&mut pixels).ok()?;
    Some(Event::Reply(reply, pixels))
}

impl Peer {
    /// The callback runs on a reading thread. It has no access to the slot
    /// and must hand each event to the thread that owns the document.
    pub fn start(
        worker: &Path,
        name: &str,
        document: u32,
        mut event: impl FnMut(Event) + Send + 'static,
    ) -> Self {
        let mut child = Command::new(worker)
            .args(["session", name])
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut output = child.stdout.take().unwrap();
        thread::spawn(move || {
            while let Some(reply) = read(&mut output, document) {
                event(reply);
            }
            event(Event::Closed);
        });
        let input = child.stdin.take();
        Self { child, input }
    }

    pub fn send(&mut self, request: Request) {
        // A worker may already have stopped. Its closed reply pipe reports
        // that once, so a failed write needs no second error path.
        if let Some(input) = &mut self.input {
            let _ = input.write_all(&request.encode());
        }
    }

    /// Kill a running worker and prove that our signal ended it.
    pub fn kill(&mut self) {
        self.child.kill().unwrap();
        assert_eq!(self.child.wait().unwrap().signal(), Some(9));
        self.check_silence();
    }

    /// Close the input and return the worker's own exit status.
    pub fn close(&mut self) -> Option<i32> {
        self.input = None;
        let status = self.child.wait().unwrap();
        self.check_silence();
        status.code()
    }

    fn check_silence(&mut self) {
        let mut byte = [0];
        if let Some(mut errors) = self.child.stderr.take() {
            assert_eq!(errors.read(&mut byte).unwrap(), 0, "worker diagnostic");
        }
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        // Replacement must reap the old process on every path.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
