//! Only the development sandbox check invokes this mode, never document IPC.
use std::fs::{File, OpenOptions};
use std::io::{self, ErrorKind};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

fn denied<T>(label: &str, result: io::Result<T>) -> bool {
    // A missing path, refused connection or timeout proves nothing about
    // sandbox policy. Keep diagnostics independent of file contents.
    match result {
        Err(error) if error.kind() == ErrorKind::PermissionDenied => {
            println!("{label} denied");
            true
        }
        Err(error) => {
            println!("{label} inconclusive {:?}", error.kind());
            false
        }
        Ok(_) => {
            println!("{label} allowed");
            false
        }
    }
}

pub fn check() -> ExitCode {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 {
        return ExitCode::FAILURE;
    }
    // The host creates both files and owns the listener. This branch never
    // reads file data, creates or truncates a file, resolves DNS or sends data.
    let root = Path::new(&args[2]);
    if root.parent() != Some(Path::new("/private/tmp"))
        || !args[2].starts_with("/private/tmp/be-protocol-check.")
    {
        return ExitCode::FAILURE;
    }
    let Ok(port) = args[3].parse::<u16>() else {
        return ExitCode::FAILURE;
    };
    let mut passed = true;
    for (label, name) in [("file", "document"), ("profile", "profile/history")] {
        let path = root.join(name);
        passed &= denied(&format!("{label} read"), File::open(&path));
        passed &= denied(
            &format!("{label} write"),
            OpenOptions::new().write(true).open(path),
        );
    }
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    passed &= denied(
        "connect",
        TcpStream::connect_timeout(&address, Duration::from_secs(1)),
    );
    passed &= denied("listen", TcpListener::bind((Ipv4Addr::LOCALHOST, 0)));
    if passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
