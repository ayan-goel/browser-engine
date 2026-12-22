use crate::exchange::Exchange;
use crate::{Error, Operation};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

#[cfg(target_os = "macos")]
mod resident;

const TIMEOUT: Duration = Duration::from_secs(5);

pub(super) struct Worker<F> {
    stop: Sender<()>,
    task: JoinHandle<Result<F, Error>>,
}

impl<F: Send + 'static> Worker<F> {
    pub fn launch(
        path: &Path,
        id: Operation,
        request: impl Exchange<Output = F>,
    ) -> Result<Self, Error> {
        let mut command = Command::new(path);
        // Keep document bytes off the command line. Give the trusted fixture
        // binary a neutral directory and no ambient environment or log sink.
        command
            .args(id.ids().map(|n| n.to_string()))
            .env_clear()
            .current_dir("/");
        if let Some(mode) = request.mode() {
            command.arg(mode);
        }
        let (stop, receiver) = mpsc::channel();
        let task = thread::Builder::new()
            .spawn(move || supervise(command, id, request, receiver, TIMEOUT))?;
        Ok(Self { stop, task })
    }

    pub fn stop(self) -> Result<(), Error> {
        let _ = self.stop.send(());
        // A completed but unconsumed result is just as obsolete as a running job.
        match self.finish() {
            Err(Error::Io(kind)) => Err(Error::Io(kind)),
            _ => Ok(()),
        }
    }

    pub fn finish(self) -> Result<F, Error> {
        self.task.join().map_err(|_| Error::WorkerExit)?
    }
}

fn supervise<F: Send + 'static>(
    mut command: Command,
    id: Operation,
    request: impl Exchange<Output = F>,
    stop: Receiver<()>,
    timeout: Duration,
) -> Result<F, Error> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let deadline = Instant::now() + timeout;
    let input = child.stdin.take().unwrap();
    let output = child.stdout.take().unwrap();
    // A child may block either pipe. Keep termination independent of the
    // exchange and close stdin at the end of the single request.
    let exchange = thread::Builder::new().spawn(move || request.exchange(input, output, id));
    let exchange = match exchange {
        Ok(task) => task,
        Err(error) => {
            terminate(&mut child)?;
            return Err(error.into());
        }
    };
    let result = monitor(
        &mut child,
        stop,
        deadline,
        #[cfg(target_os = "macos")]
        resident::MAX_BYTES,
    );
    if result.is_err() {
        terminate(&mut child)?;
    }
    let reply = exchange.join().map_err(|_| Error::WorkerExit)?;
    result?;
    reply
}

fn remaining(deadline: Instant, now: Instant) -> Result<Duration, Error> {
    deadline
        .checked_duration_since(now)
        .filter(|left| !left.is_zero())
        .ok_or(Error::Timeout)
}

fn monitor(
    child: &mut Child,
    stop: Receiver<()>,
    deadline: Instant,
    #[cfg(target_os = "macos")] resident_limit: u64,
) -> Result<(), Error> {
    loop {
        let left = remaining(deadline, Instant::now())?;
        // Sample before reaping. Preserve an over-limit result even if the
        // child exits successfully between the measurement and the exit check.
        #[cfg(target_os = "macos")]
        resident::check(child, resident_limit)?;
        if let Some(status) = child.try_wait()? {
            return if status.success() {
                Ok(())
            } else {
                Err(Error::WorkerExit)
            };
        }
        // Wait on cancellation between exit checks. The short interval bounds
        // detection latency without a busy loop or a full-deadline wait on exit.
        match stop.recv_timeout(left.min(Duration::from_millis(5))) {
            Err(RecvTimeoutError::Timeout) => {}
            _ => return Err(Error::Cancelled),
        }
    }
}

fn terminate(child: &mut Child) -> Result<(), Error> {
    // Reap on every failure path. The worker may already have exited
    // between the last check and cancellation.
    if child.try_wait()?.is_none() {
        child.kill()?;
        child.wait()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
