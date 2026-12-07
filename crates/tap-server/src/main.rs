//! TAP server. Owner: A. The game rules live in the `tap-engine` crate.
use std::env;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};

const MAX_LINE_BYTES: usize = 1024;

fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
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
                eprintln!("Error: Message too big, max {MAX_LINE_BYTES}! Disconnecting client");
            } else {
                eprintln!("Error: No end of line found! Disconnecting client");
            }
            break;
        }

        eprintln!("Client said: {}", message.trim()); // TODO add to logging later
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
    println!("Server listening on {addr} ...");

    // TODO for stream, set_nodelay ?
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let client_addr = stream
                    .peer_addr()
                    .map_or_else(|_| String::from("unknown"), |a| a.to_string());
                eprintln!("Client connection open {client_addr}");
                if let Err(e) = handle_client(stream) {
                    eprintln!("Error handling client: {e}");
                }
                eprintln!("Client connection close {client_addr}");
            }
            Err(e) => {
                eprintln!("Error accepting stream: {e}");
            }
        }
    }

    Ok(())
}
