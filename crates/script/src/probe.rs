//! macOS test entry point, inaccessible from JavaScript.
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Result};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

fn denied<T>(result: Result<T>) -> bool {
    // A missing file or an unreachable endpoint provides no denial evidence.
    result.is_err_and(|e| e.kind() == ErrorKind::PermissionDenied)
}

pub fn check(directory: &str, port: &str) -> ExitCode {
    let root = Path::new(directory);
    if root.parent() != Some(Path::new("/private/tmp"))
        || !directory.starts_with("/private/tmp/be-script-check.")
    {
        return ExitCode::FAILURE;
    }
    let Ok(port) = port.parse::<u16>() else {
        return ExitCode::FAILURE;
    };
    for name in ["document", "profile/history"] {
        let path = root.join(name);
        if !denied(File::open(&path)) || !denied(OpenOptions::new().write(true).open(&path)) {
            return ExitCode::FAILURE;
        }
    }
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    if !denied(TcpStream::connect_timeout(&addr, Duration::from_secs(1)))
        || !denied(TcpListener::bind((Ipv4Addr::LOCALHOST, 0)))
    {
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
