use std::io::{self, PipeReader, PipeWriter, Read, Write};
use std::os::fd::AsRawFd;

pub(super) struct Marker(PipeReader, PipeWriter);

impl Marker {
    pub(super) fn arm() -> Self {
        let (mut reader, mut writer) = io::pipe().unwrap();
        let read = reader.as_raw_fd();
        let write = writer.as_raw_fd();
        assert!(read > 2 && write > 2);
        // SAFETY: These fcntl commands take integer flags on our own live
        // endpoints. Only this synthetic writer is made inheritable.
        unsafe {
            let flags = libc::fcntl(read, libc::F_GETFL);
            assert!(flags >= 0);
            assert_eq!(
                libc::fcntl(read, libc::F_SETFL, flags | libc::O_NONBLOCK),
                0
            );
            assert_eq!(libc::fcntl(write, libc::F_SETFD, 0), 0);
            assert_eq!(libc::fcntl(write, libc::F_GETFD), 0);
        }
        writer.write_all(b"x").unwrap();
        let mut byte = [0];
        reader.read_exact(&mut byte).unwrap();
        assert_eq!(byte, *b"x");
        assert_eq!(
            reader.read(&mut byte).unwrap_err().kind(),
            io::ErrorKind::WouldBlock
        );
        Self(reader, writer)
    }

    pub(super) fn check(self) {
        let Self(mut reader, writer) = self;
        drop(writer);
        // EOF must precede the next successful fetch on this same child.
        // Any inherited copy keeps the pipe open and yields WouldBlock.
        assert_eq!(reader.read(&mut [0]).expect("broker retained writer"), 0);
    }
}

// Inspect only the three designated streams of the harness-free test
// binary. Keep filesystem metadata checks out of ordinary child delivery.
#[cfg(test)]
pub(super) fn check_stdio() {
    use std::fs::File;
    use std::os::fd::AsFd;
    use std::os::unix::fs::{FileTypeExt, MetadataExt};

    assert!(std::env::vars_os().next().is_none());
    assert_eq!(std::env::current_dir().unwrap(), std::path::Path::new("/"));
    let metadata = |stream: &dyn AsFd| {
        File::from(stream.as_fd().try_clone_to_owned().unwrap())
            .metadata()
            .unwrap()
    };
    assert!(metadata(&io::stdin()).file_type().is_fifo());
    assert!(metadata(&io::stdout()).file_type().is_fifo());
    let sink = metadata(&io::stderr());
    assert!(sink.file_type().is_char_device());
    assert_eq!(sink.rdev(), std::fs::metadata("/dev/null").unwrap().rdev());
    // SAFETY: F_GETFL reads flags on the live standard error stream.
    let flags = unsafe { libc::fcntl(libc::STDERR_FILENO, libc::F_GETFL) };
    assert!(flags >= 0 && flags & libc::O_ACCMODE == libc::O_WRONLY);
}

// Run only in the disposable test child before acknowledging held.png.
// The parent never uses a PID to probe signal disposition.
#[cfg(test)]
pub(super) fn resist_term() {
    let mut set = std::mem::MaybeUninit::uninit();
    // SAFETY: No handler runs. Unblock only SIGTERM on this thread after
    // installing SIG_IGN. raise targets this child and no other process.
    unsafe {
        assert_ne!(libc::signal(libc::SIGTERM, libc::SIG_IGN), libc::SIG_ERR);
        assert_eq!(libc::sigemptyset(set.as_mut_ptr()), 0);
        assert_eq!(libc::sigaddset(set.as_mut_ptr(), libc::SIGTERM), 0);
        assert_eq!(
            libc::pthread_sigmask(libc::SIG_UNBLOCK, set.as_ptr(), std::ptr::null_mut()),
            0
        );
        assert_eq!(libc::raise(libc::SIGTERM), 0);
    }
}
