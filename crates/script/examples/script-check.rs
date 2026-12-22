//! Unsandboxed positive controls for the signed development worker.
#![forbid(unsafe_code)]

#[path = "../tests/supervisor/mod.rs"]
mod supervisor;

use std::fs;
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let worker = Path::new(&args[1]);
    let root = Path::new(&args[2]);
    // Create only synthetic files. Prove the identical operations succeed
    // outside the worker, including a connection to this exact listener.
    fs::create_dir(root.join("profile")).unwrap();
    for name in ["document", "profile/history"] {
        let path = root.join(name);
        fs::File::create_new(&path).unwrap();
        fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)
            .unwrap();
    }
    let server = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let addr = server.local_addr().unwrap();
    let peer = TcpStream::connect_timeout(&addr, Duration::from_secs(1)).unwrap();
    assert_eq!(server.accept().unwrap().1, peer.local_addr().unwrap());
    let args = ["--probe", &args[2], &addr.port().to_string()];
    assert_eq!(supervisor::run(worker, &args), supervisor::Outcome::Code(0));
    println!("Signed worker denied file and profile reads and writes, connect and listen");
    supervisor::exercise(worker);
}
