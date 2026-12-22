use super::Outcome;
use std::io::Read;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

pub(super) struct Worker {
    child: Child,
    deadline: Instant,
}

impl Worker {
    pub(super) fn start(worker: &Path, args: &[&str]) -> Self {
        // One deadline covers startup, native work and any signal wait.
        let deadline = Instant::now() + Duration::from_secs(2);
        let child = Command::new(worker)
            .args(args)
            .env_clear()
            .current_dir("/")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        Self { child, deadline }
    }

    pub(super) fn wait(mut self) -> Outcome {
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                self.check_silence();
                return Outcome::Code(status.code().expect("unexpected worker crash"));
            }
            if Instant::now() >= self.deadline {
                self.terminate();
                return Outcome::Killed;
            }
            thread::sleep(Duration::from_millis(5));
        }
    }

    /// Read one exact record of integers from a case that exits normally.
    pub(super) fn numbers<const N: usize>(mut self) -> [u64; N] {
        // Each record fits the pipe, so waiting before reading cannot block
        // the worker. Any extra byte fails the ordinary silence check.
        let mut bytes = vec![0; N * 8];
        let mut stdout = self.child.stdout.take().unwrap();
        while self.child.try_wait().unwrap().is_none() {
            assert!(Instant::now() < self.deadline, "measurement timed out");
            thread::sleep(Duration::from_millis(5));
        }
        stdout.read_exact(&mut bytes).unwrap();
        self.child.stdout = Some(stdout);
        assert_eq!(self.wait(), Outcome::Code(0));
        std::array::from_fn(|i| u64::from_le_bytes(bytes[i * 8..][..8].try_into().unwrap()))
    }

    pub(super) fn navigate(mut self) {
        // The callback signals after queuing stale work. Waiting on the pipe
        // directly would bypass the watchdog if the worker never reached it.
        let mut stdout = self.child.stdout.take().unwrap();
        let (tx, rx) = mpsc::channel();
        let reader = thread::spawn(move || {
            let mut signal = [0];
            let active = stdout.read_exact(&mut signal).is_ok() && signal == *b"T";
            let _ = tx.send(active);
            stdout
        });
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        assert!(
            matches!(rx.recv_timeout(remaining), Ok(true)),
            "missing timer signal"
        );
        assert!(Instant::now() < self.deadline);
        self.child.stdout = Some(reader.join().unwrap());
        self.terminate();
    }

    fn terminate(&mut self) {
        // INVARIANT: only this owned child may be killed. An ordinary exit
        // (including VM interruption) cannot prove mid-task cancellation.
        self.child.kill().unwrap();
        let status = self.child.wait().unwrap();
        assert_eq!(status.signal(), Some(9));
        self.check_silence();
    }

    fn check_silence(&mut self) {
        // Even the first unexpected byte is a failure. Never echo output or
        // accumulate a page-controlled buffer in the trusted parent.
        let mut byte = [0];
        assert_eq!(
            self.child.stdout.as_mut().unwrap().read(&mut byte).unwrap(),
            0
        );
        assert_eq!(
            self.child.stderr.as_mut().unwrap().read(&mut byte).unwrap(),
            0
        );
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        // Also reap on a missing signal, a reader error or a failed assertion.
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}
