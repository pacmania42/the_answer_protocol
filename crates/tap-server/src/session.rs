//! One TAP session: greet, read a line, dispatch it, write the response

use crate::logging::{Event, RejectReason, log};
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use tap_protocol::Command;
use tap_protocol::ErrorKind::{AlreadyAuthenticated, NameInUse, NotAuthenticated, UnknownCommand};
use tap_protocol::Response;

const MAX_LINE_BYTES: usize = 1024;

pub(crate) type Registry = Arc<Mutex<HashSet<String>>>;
pub(crate) fn new_registry() -> Registry {
    Arc::new(Mutex::new(HashSet::new()))
}

struct PlayerName {
    registry: Registry,
    name: String,
}

impl PlayerName {
    fn claim(registry: &Registry, name: String) -> Option<Self> {
        let mut reg = registry.lock().unwrap_or_else(|e| e.into_inner());
        if reg.insert(name.clone()) {
            Some(Self {
                registry: Arc::clone(registry),
                name,
            })
        } else {
            None
        }
    }
    fn name(&self) -> &str {
        &self.name
    }
}

impl Drop for PlayerName {
    fn drop(&mut self) {
        let mut reg = self.registry.lock().unwrap_or_else(|e| e.into_inner());
        reg.remove(&self.name);
    }
}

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
    names_registry: &Registry,
) -> std::io::Result<()> {
    let mut message = String::new();

    send(output, client_addr, None, &Response::Hello)?;

    let mut player: Option<PlayerName> = None;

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
                    player: player.as_ref().map(|p| p.name()),
                    reason: RejectReason::TooLong,
                    bytes: bytes_read,
                });
            } else {
                log(Event::LineRejected {
                    addr: client_addr,
                    player: player.as_ref().map(|p| p.name()),
                    reason: RejectReason::NoNewline,
                    bytes: bytes_read,
                });
            }
            break;
        }

        log(Event::LineReceived {
            addr: client_addr,
            player: player.as_ref().map(|p| p.name()),
            line: message.trim(),
        });

        let command = message.parse::<Command>();
        let res = match command {
            Ok(Command::Connect { username }) => {
                if player.is_some() {
                    Response::Error(AlreadyAuthenticated)
                } else if let Some(guard) = PlayerName::claim(names_registry, username) {
                    player = Some(guard);
                    Response::Connected
                } else {
                    Response::Error(NameInUse)
                }
            }
            Ok(Command::Quit) => {
                send(
                    output,
                    client_addr,
                    player.as_ref().map(|p| p.name()),
                    &Response::Bye,
                )?;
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

        send(output, client_addr, player.as_ref().map(|p| p.name()), &res)?;
    }

    Ok(())
}

pub(crate) fn handle_client(
    mut stream: TcpStream,
    client_addr: &str,
    names_registry: &Registry,
) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    run_session(&mut reader, &mut stream, client_addr, names_registry)
}

#[cfg(test)]
mod tests {
    use super::*;

    const GREETING: &str = "OK hello proto=1\n";

    /// Run a whole session against in-memory input and return everything written back.
    /// The registry is shared, so several calls can compete for the same name.
    fn session_with(input: &str, registry: &Registry) -> String {
        let mut reader = input.as_bytes();
        let mut output = Vec::new();
        run_session(&mut reader, &mut output, "test", registry).expect("in-memory I/O cannot fail");
        String::from_utf8(output).expect("the server only writes UTF-8")
    }

    /// Run a whole session with a registry of its own.
    fn session(input: &str) -> String {
        session_with(input, &new_registry())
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

    #[test]
    fn a_name_held_by_another_session_is_refused() {
        let registry = new_registry();
        registry
            .lock()
            .expect("no test poisons the lock")
            .insert("alice".to_string());

        assert_eq!(
            session_with("CONNECT alice\n", &registry),
            format!("{GREETING}ERR 201 NAME_IN_USE\n")
        );
    }

    #[test]
    fn a_free_name_is_accepted_while_another_is_held() {
        let registry = new_registry();
        registry
            .lock()
            .expect("no test poisons the lock")
            .insert("alice".to_string());

        assert_eq!(
            session_with("CONNECT bob\n", &registry),
            format!("{GREETING}OK connected\n")
        );
    }

    #[test]
    fn the_name_is_released_when_the_session_ends() {
        let registry = new_registry();

        session_with("CONNECT alice\nQUIT\n", &registry);

        assert_eq!(
            session_with("CONNECT alice\nQUIT\n", &registry),
            format!("{GREETING}OK connected\nOK bye\n")
        );
    }
}
