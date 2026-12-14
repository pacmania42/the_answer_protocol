//! TAP server. Owner: A. The game rules live in the `tap-engine` crate.
mod logging;
use std::env;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};

use crate::logging::{Event, RejectReason, log};

const MAX_LINE_BYTES: usize = 1024;

fn handle_client(mut stream: TcpStream, client_addr: &str) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut message = String::new();

    loop {
        message.clear();
        let bytes_read = (&mut reader)
            .take(MAX_LINE_BYTES as u64)
            .read_line(&mut message)?;

        if bytes_read == 0 {
            break; // client disconnected
        }

        if !message.ends_with('\n') {
            if bytes_read == MAX_LINE_BYTES {
                log(Event::LineRejected {
                    addr: client_addr,
                    reason: RejectReason::TooLong,
                    bytes: bytes_read,
                });
            } else {
                log(Event::LineRejected {
                    addr: client_addr,
                    reason: RejectReason::NoNewline,
                    bytes: bytes_read,
                });
            }
            break;
        }

        log(Event::LineReceived {
            addr: client_addr,
            line: message.trim(),
        });
        stream.write_all(b"Message received!\n")?;
    }

    Ok(())
}

fn main() -> std::io::Result<()> {
    let host = env::var("TAP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());

    let port: u16 = env::var("TAP_PORT")
        .unwrap_or_else(|_| "4242".to_string())
        .parse()
        .expect("TAP_PORT must be a valid number between 0 and 65535");

    let listener = TcpListener::bind((host.as_str(), port))?;
    let addr = listener.local_addr()?;
    log(Event::ServerStart {
        listen_addr: &addr.to_string(),
    });

    // TODO for stream, set_nodelay ?
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let client_addr = stream
                    .peer_addr()
                    .map_or_else(|_| String::from("unknown"), |a| a.to_string());
                log(Event::ConnOpen { addr: &client_addr });
                if let Err(e) = handle_client(stream, &client_addr) {
                    let error = format!("Error handling client {e}");
                    log(Event::ClientError {
                        addr: &client_addr,
                        error: &error,
                    });
                }
                log(Event::ConnClose { addr: &client_addr });
            }
            Err(e) => {
                let error = format!("Error accepting stream {e}");
                log(Event::AcceptFailed { error: &error });
            }
        }
    }

    Ok(())
}
