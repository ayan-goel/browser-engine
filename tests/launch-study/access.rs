//! The same six operations must succeed in the control and return
//! PermissionDenied in the signed tool. Neither side reads or sends data.
use std::fs::{File, OpenOptions};
use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

pub fn check(expected: Option<ErrorKind>) -> bool {
    // A generic Cargo build has no approved endpoints. Only the test
    // build may bind a fixed path and port, never an incoming message.
    let (Some(directory), Some(number)) = (option_env!("STUDY_ROOT"), option_env!("STUDY_PORT"))
    else {
        return false;
    };
    let root = Path::new(directory);
    let Ok(port) = number.parse::<u16>() else {
        return false;
    };
    // Only the temporary fixture and loopback listener owned by the
    // build driver are eligible. Both files must already exist.
    if root.parent() != Some(Path::new("/private/tmp"))
        || !directory.starts_with("/private/tmp/be-host.")
        || port <= 1024
    {
        return false;
    }
    let mut passed = true;
    for name in ["document", "profile/history"] {
        let path = root.join(name);
        passed &= File::open(&path).err().map(|e| e.kind()) == expected;
        passed &= OpenOptions::new()
            .write(true)
            .open(path)
            .err()
            .map(|e| e.kind())
            == expected;
    }
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    passed &= TcpStream::connect_timeout(&addr, Duration::from_secs(1))
        .err()
        .map(|e| e.kind())
        == expected;
    passed &= TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .err()
        .map(|e| e.kind())
        == expected;
    passed
}
