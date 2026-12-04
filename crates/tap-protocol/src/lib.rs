//! RFC 42TAP wire protocol: all three binaries share the protocol.
//!
//! Owner: A. Agree changes as a group, because everything depends on this.

/// A command sent by a client. TODO(A): add the rest from the RFC.
#[derive(Debug)]
pub enum Command {
    Connect { username: String },
    Look,
    Quit,
}

/// Parse one line received from a client.
pub fn parse(_line: &str) -> Option<Command> {
    todo!("TODO(A): parse a command line")
}
