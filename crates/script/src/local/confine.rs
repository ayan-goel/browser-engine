//! Process limits and the denial check that precedes any page text.
use crate::runtime::Failure;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

#[cfg(all(target_os = "macos", feature = "unconfined-test"))]
compile_error!("A Mac worker must prove its sandbox. Never build it unconfined.");

const OPERATION: Duration = Duration::from_secs(2);
pub(crate) const MEMORY: i64 = 256 << 20;
pub(crate) const CPU_SECONDS: u64 = 60;
// Fixed statuses outside the VM's own range.
const OVER_MEMORY: i32 = 16;
const OVER_TIME: i32 = 17;
const LOST_OWNER: i32 = 19;

/// A second thread ends the process while an operation overruns, even in
/// native code that never polls the VM.
pub struct Watch(Arc<(Mutex<Option<Instant>>, Condvar)>);

impl Watch {
    pub fn arm(&self) {
        let (until, changed) = &*self.0;
        *until.lock().unwrap() = Some(Instant::now() + OPERATION);
        changed.notify_one();
    }

    /// An idle page needs no timer and must not wake the processor.
    pub fn rest(&self) {
        *self.0.0.lock().unwrap() = None;
    }

    fn start(present: impl Fn() -> bool + Send + 'static) -> Option<Self> {
        let watch = Self(Arc::default());
        watch.arm();
        let shared = watch.0.clone();
        std::thread::Builder::new()
            .spawn(move || {
                let (until, changed) = &*shared;
                let mut end = until.lock().unwrap();
                loop {
                    end = match *end {
                        None => changed.wait(end).unwrap(),
                        Some(at) if Instant::now() >= at => leave(OVER_TIME),
                        Some(_) => {
                            // Keep owner loss independent of VM execution or
                            // a blocked request read. Never run page cleanup.
                            if !present() {
                                leave(LOST_OWNER);
                            }
                            check_memory();
                            let pause = Duration::from_millis(5);
                            changed.wait_timeout(end, pause).unwrap().0
                        }
                    };
                }
            })
            .ok()?;
        Some(watch)
    }
}

#[allow(unsafe_code)]
fn leave(status: i32) -> ! {
    // SAFETY: _exit takes a plain integer. Skip destructors because the
    // main thread may hold any lock, including one inside the VM.
    unsafe { libc::_exit(status) }
}

#[allow(unsafe_code)]
fn check_memory() {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
    // SAFETY: getrusage fills the aligned structure on success. Read it
    // only then, and end the run if the measurement is unavailable.
    let peak = unsafe {
        if libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) != 0 {
            leave(OVER_MEMORY);
        }
        usage.assume_init().ru_maxrss
    };
    let unit = if cfg!(target_os = "macos") { 1 } else { 1024 };
    if peak.saturating_mul(unit) > MEMORY {
        leave(OVER_MEMORY);
    }
}

macro_rules! limit {
    ($resource:expr, $ceiling:expr) => {{
        let mut limit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: Each synchronous call uses one initialized, exclusively
        // owned structure. Lower the hard limit too, so it cannot return.
        #[allow(unsafe_code)]
        unsafe {
            libc::getrlimit($resource, &mut limit) == 0 && {
                let target = limit.rlim_cur.min($ceiling);
                (limit.rlim_cur, limit.rlim_max) = (target, target);
                libc::setrlimit($resource, &limit) == 0
                    && libc::getrlimit($resource, &mut limit) == 0
                    && limit.rlim_max == target
            }
        }
    }};
}

pub fn enter() -> Result<Watch, Failure> {
    // The interactive reader has a different lifetime and can rest.
    enter_while(|| true)
}

/// INVARIANT: the order matters. The denial check needs descriptors and
/// the watchdog needs a thread. Both limits below remove them for good.
pub fn enter_while(present: impl Fn() -> bool + Send + 'static) -> Result<Watch, Failure> {
    if !present() {
        return Err(Failure::Sandbox);
    }
    let watch = Watch::start(present).ok_or(Failure::Sandbox)?;
    let ready = limit!(libc::RLIMIT_FSIZE, 0)
        && limit!(libc::RLIMIT_CORE, 0)
        && limit!(libc::RLIMIT_CPU, CPU_SECONDS)
        && denied()
        // Standard input, output and error are open. With a ceiling of
        // three no later open, socket or duplicate can succeed.
        && limit!(libc::RLIMIT_NOFILE, 3)
        && limit!(libc::RLIMIT_NPROC, 0);
    ready.then_some(watch).ok_or(Failure::Sandbox)
}

#[cfg(feature = "unconfined-test")]
fn denied() -> bool {
    true
}

// No reviewed sandbox exists on another system, so the feature stays off.
#[cfg(not(any(
    target_os = "macos",
    feature = "unconfined-test",
    feature = "denial-root-test"
)))]
fn denied() -> bool {
    false
}

/// Only a permission error proves the sandbox. A missing file or a closed
/// port says nothing about it, so either one refuses the page.
#[cfg(all(
    any(target_os = "macos", feature = "denial-root-test"),
    not(feature = "unconfined-test")
))]
fn denied() -> bool {
    use std::io::{ErrorKind, Result};
    use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
    fn refused<T>(result: Result<T>) -> bool {
        result.is_err_and(|e| e.kind() == ErrorKind::PermissionDenied)
    }
    // INVARIANT: folders come first and end the check when one opens. An
    // unconfined worker therefore stops before it tries any socket.
    let folders = targets().is_some_and(|all| all.iter().all(|at| refused(std::fs::read_dir(at))));
    let loopback = SocketAddr::from((Ipv4Addr::LOCALHOST, 9));
    folders
        && refused(TcpStream::connect_timeout(
            &loopback,
            Duration::from_millis(200),
        ))
        && refused(TcpListener::bind((Ipv4Addr::LOCALHOST, 0)))
}

/// The control's synthetic folder. No argument, file or running process can
/// choose it, and no packaging recipe may enable this feature.
#[cfg(all(feature = "denial-root-test", not(feature = "unconfined-test")))]
fn targets() -> Option<Vec<std::path::PathBuf>> {
    Some(vec![env!("LOCAL_PAGE_DENIAL_ROOT").into()])
}

/// The account's real home, not the container that HOME would name, and the
/// shared temporary folder. The shipping worker has no other list.
#[cfg(all(
    target_os = "macos",
    not(any(feature = "denial-root-test", feature = "unconfined-test"))
))]
#[allow(unsafe_code)]
fn targets() -> Option<Vec<std::path::PathBuf>> {
    use std::os::unix::ffi::OsStrExt;
    // SAFETY: Only the main thread calls the account database. Copy the
    // returned C string before any later call could replace the record.
    let home = unsafe {
        let record = libc::getpwuid(libc::getuid());
        if record.is_null() || (*record).pw_dir.is_null() {
            return None;
        }
        let bytes = std::ffi::CStr::from_ptr((*record).pw_dir).to_bytes();
        std::path::PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
    };
    (home.is_absolute() && home.parent().is_some()).then(|| vec![home, "/private/tmp".into()])
}
