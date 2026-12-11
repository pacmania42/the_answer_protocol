//! The TAP wire format: read one line, write one response

use crate::logging::{Event, log};
use std::io::Write;
use tap_protocol::Response;

pub(crate) const MAX_LINE_BYTES: usize = 1024;

pub(crate) fn send(
    stream: &mut impl Write,
    addr: &str,
    player: Option<&str>,
    response: &Response,
) -> std::io::Result<()> {
    let text = response.to_string();
    writeln!(stream, "{response}")?;
    log(Event::ResponseSent {
        addr,
        player,
        response: &text,
        code: response.code(),
    });
    Ok(())
}
