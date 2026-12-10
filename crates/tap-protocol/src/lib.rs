//! RFC 42TAP wire protocol: all three binaries share the protocol

mod command;
mod response;

pub use command::{Command, ParseError, Scope};
pub use response::{ErrorKind, Response};
