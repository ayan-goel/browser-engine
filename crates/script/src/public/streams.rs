//! Check the worker's own stream metadata without opening paths or reading input.
use std::io;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};

fn accepted(mode: libc::mode_t, flags: i32, access: i32) -> bool {
    // A nonblocking endpoint can truncate the synchronous one-shot
    // exchange. Never repair a descriptor supplied by another process.
    mode & libc::S_IFMT == libc::S_IFIFO
        && flags >= 0
        && flags & libc::O_ACCMODE == access
        && flags & libc::O_NONBLOCK == 0
}

#[allow(unsafe_code)]
fn pipe(stream: BorrowedFd<'_>, access: i32) -> bool {
    let fd = stream.as_raw_fd();
    let mut info = std::mem::MaybeUninit::<libc::stat>::uninit();
    // SAFETY: The stream stays borrowed throughout both metadata calls.
    // fstat initializes the aligned output on success. F_GETFL has no
    // third argument and cannot modify the descriptor.
    unsafe {
        libc::fstat(fd, info.as_mut_ptr()) == 0
            && accepted(
                info.assume_init().st_mode,
                libc::fcntl(fd, libc::F_GETFL),
                access,
            )
    }
}

pub fn valid() -> bool {
    pipe(io::stdin().as_fd(), libc::O_RDONLY)
        && pipe(io::stdout().as_fd(), libc::O_WRONLY)
        && pipe(io::stderr().as_fd(), libc::O_WRONLY)
}

/// The same for a worker whose launcher sends its error stream nowhere.
#[allow(dead_code, reason = "Only the public page worker has no error pipe.")]
pub fn exchange() -> bool {
    pipe(io::stdin().as_fd(), libc::O_RDONLY) && pipe(io::stdout().as_fd(), libc::O_WRONLY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_blocking_pipes_with_the_expected_direction_pass() {
        let (reader, writer) = io::pipe().unwrap();
        assert!(pipe(reader.as_fd(), libc::O_RDONLY));
        assert!(pipe(writer.as_fd(), libc::O_WRONLY));
        assert!(!pipe(reader.as_fd(), libc::O_WRONLY));
        assert!(!pipe(writer.as_fd(), libc::O_RDONLY));
    }

    #[test]
    fn other_types_and_unknown_flags_are_refused() {
        for direction in [libc::O_RDONLY, libc::O_WRONLY] {
            for mode in [libc::S_IFREG, libc::S_IFSOCK, libc::S_IFDIR, libc::S_IFCHR] {
                assert!(!accepted(mode, direction, direction));
            }
            for flags in [-1, libc::O_RDWR, direction | libc::O_NONBLOCK] {
                assert!(!accepted(libc::S_IFIFO, flags, direction));
            }
        }
    }
}
