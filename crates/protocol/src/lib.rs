//! One request and one unprivileged response per private fixture pipe pair.
#![deny(unsafe_code)]

mod discovery;
mod exchange;
mod frame;
mod grammar;
mod harness;
mod page;
#[cfg(all(feature = "page-abi", not(target_family = "wasm")))]
#[allow(unsafe_code)]
mod page_abi;
mod press;
mod raster;
pub mod render;
mod search;
mod section;
pub use press::press_target;
pub use search::search_target;
pub use section::{section_target, toggle_section};
mod supervisor;
mod wire;

pub use discovery::{Discovery, Phase, References};
pub use frame::{Frame, TextRun};
pub use grammar::Grammar;
pub use harness::DiscoveryTab;
pub use harness::{FixtureTab, PageTab, RasterTab};
#[cfg(not(target_family = "wasm"))]
pub use page::{Body, MAX_PRESSES, Need, ScriptReply, ScriptRequest};
pub use page::{PageFrame, PageRequest, PageScan, Pan, Scale, Window};
pub use raster::{HitRegion, RasterFrame, RasterRequest, Resource, local_target};
pub use wire::{Operation, Reply, Request};

#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    Document,
    Layout,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Io(std::io::ErrorKind),
    Unauthorized,
    Malformed,
    Limit,
    Rejected(Failure),
    WorkerExit,
    Timeout,
    Cancelled,
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        match error.kind() {
            std::io::ErrorKind::UnexpectedEof => Self::Malformed,
            kind => Self::Io(kind),
        }
    }
}

#[cfg(not(target_family = "wasm"))]
mod assembly;
#[cfg(not(target_family = "wasm"))]
pub use assembly::{Assembly, PageAssembly};

#[cfg(not(target_family = "wasm"))]
mod document;
#[cfg(not(target_family = "wasm"))]
pub use document::{DocumentLoad, PendingFrame, PreparedPage};
