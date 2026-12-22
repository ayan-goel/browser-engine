//! The only executable that can open a socket. No shipped target builds it.
#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    broker::live::main(std::env::args().skip(1))
}
