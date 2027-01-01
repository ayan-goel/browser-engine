//! The sequence that takes trusted shell intent to a committed page.
//! Events go in and effects come out. The caller owns every process, pipe
//! and clock, so each ordering can be tested without a service.
#![deny(unsafe_code)]

mod counter;
mod effect;
mod event;
#[allow(unsafe_code)]
pub mod ffi;
mod gather;
mod history;
mod load;
mod reason;
mod scripts;
mod surface;
mod tab;
mod wire;

pub use counter::Counter;
pub use effect::{Band, Effect, Frame, Packet, Ticket, View, Viewport};
pub use event::{Event, Painted, Received};
pub use protocol::Scale;
pub use reason::{BrokerFailure, Reason};
pub use surface::MAX_EXTENT;
pub use tab::{Awaiting, Tab};
