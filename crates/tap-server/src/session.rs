//! One TAP session: greet, read a line, dispatch it, write the response

use crate::logging::{Event, RejectReason, log};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use tap_protocol::Command;
use tap_protocol::ErrorKind::{AlreadyAuthenticated, NotAuthenticated, UnknownCommand};
use tap_protocol::Response;

const MAX_LINE_BYTES: usize = 1024;

fn send(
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

fn run_session(
    input: &mut impl BufRead,
    output: &mut impl Write,
    client_addr: &str,
) -> std::io::Result<()> {
    let mut message = String::new();

    send(output, client_addr, None, &Response::Hello)?;

    let mut player: Option<String> = None;

    loop {
        message.clear();
        let bytes_read = input
            .by_ref()
            .take(MAX_LINE_BYTES as u64)
            .read_line(&mut message)?;

        if bytes_read == 0 {
            break; // client disconnected
        }

        if !message.ends_with('\n') {
            if bytes_read == MAX_LINE_BYTES {
                log(Event::LineRejected {
                    addr: client_addr,
                    player: player.as_deref(),
                    reason: RejectReason::TooLong,
                    bytes: bytes_read,
                });
            } else {
                log(Event::LineRejected {
                    addr: client_addr,
                    player: player.as_deref(),
                    reason: RejectReason::NoNewline,
                    bytes: bytes_read,
                });
            }
            break;
        }

        log(Event::LineReceived {
            addr: client_addr,
            player: player.as_deref(),
            line: message.trim(),
        });

        let command = message.parse::<Command>();
        let res = match command {
            Ok(Command::Connect { username }) => {
                if player.is_none() {
                    player = Some(username);
                    Response::Connected
                } else {
                    Response::Error(AlreadyAuthenticated)
                }
            }
            Ok(Command::Quit) => {
                send(output, client_addr, player.as_deref(), &Response::Bye)?;
                break;
            }
            Err(e) => Response::Error(e.into()),
            _ => {
                if player.is_none() {
                    Response::Error(NotAuthenticated)
                } else {
                    Response::Error(UnknownCommand)
                }
            }
        };

        send(output, client_addr, player.as_deref(), &res)?;
    }

    Ok(())
}

pub(crate) fn handle_client(mut stream: TcpStream, client_addr: &str) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    run_session(&mut reader, &mut stream, client_addr)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GREETING: &str = "OK hello proto=1\n";

    /// Run a whole session against in-memory input and return everything written back.
    fn session(input: &str) -> String {
        let mut reader = input.as_bytes();
        let mut output = Vec::new();
        run_session(&mut reader, &mut output, "test").expect("in-memory I/O cannot fail");
        String::from_utf8(output).expect("the server only writes UTF-8")
    }

    #[test]
    fn greeting_comes_before_the_first_read() {
        assert_eq!(session(""), GREETING);
    }

    #[test]
    fn connect_then_quit_is_the_happy_path() {
        assert_eq!(
            session("CONNECT alice\nQUIT\n"),
            format!("{GREETING}OK connected\nOK bye\n")
        );
    }

    #[test]
    fn commands_before_connect_are_refused() {
        assert_eq!(
            session("LOOK\n"),
            format!("{GREETING}ERR 400 NOT_AUTHENTICATED\n")
        );
    }

    #[test]
    fn unknown_command_is_refused() {
        assert_eq!(
            session("NONSENSE\n"),
            format!("{GREETING}ERR 400 UNKNOWN_COMMAND\n")
        );
    }

    #[test]
    fn verb_case_is_ignored() {
        assert_eq!(
            session("connect alice\nquit\n"),
            format!("{GREETING}OK connected\nOK bye\n")
        );
    }

    #[test]
    fn connect_rejects_a_second_username() {
        assert_eq!(
            session("CONNECT alice bob\n"),
            format!("{GREETING}ERR 400 BAD_ARGUMENTS\n")
        );
    }

    #[test]
    fn connecting_twice_is_refused() {
        assert_eq!(
            session("CONNECT alice\nCONNECT bob\n"),
            format!("{GREETING}OK connected\nERR 400 ALREADY_AUTHENTICATED\n")
        );
    }

    #[test]
    fn quit_stops_reading_further_commands() {
        assert_eq!(
            session("CONNECT alice\nQUIT\nLOOK\n"),
            format!("{GREETING}OK connected\nOK bye\n")
        );
    }

    #[test]
    fn several_commands_in_one_packet_are_all_handled() {
        assert_eq!(
            session("LOOK\nCONNECT alice\nQUIT\n"),
            format!("{GREETING}ERR 400 NOT_AUTHENTICATED\nOK connected\nOK bye\n")
        );
    }
}
