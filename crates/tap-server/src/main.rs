//! TAP server. Owner: A. The game rules live in the `tap-engine` crate.
mod logging;
mod registry;
mod session;
mod wire;

use crate::logging::{Event, log};
use crate::registry::{Registry, new_registry};
use crate::session::handle_client;
use std::net::{TcpListener, TcpStream};
use std::{env, thread};

fn serve_connection(stream: TcpStream, client_addr: &str, names_registry: &Registry) {
    log(Event::ConnOpen { addr: client_addr });
    if let Err(e) = handle_client(stream, client_addr, names_registry) {
        let error = format!("Error handling client {e}");
        log(Event::ClientError {
            addr: client_addr,
            error: &error,
        });
    }
    log(Event::ConnClose { addr: client_addr });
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

    let names_registry = new_registry();

    // TODO for stream, set_nodelay ?
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let client_addr = stream
                    .peer_addr()
                    .map_or_else(|_| String::from("unknown"), |a| a.to_string());
                let client_addr_thread = client_addr.clone();
                let names_registry_thread = names_registry.clone();

                let spawn_result =
                    thread::Builder::new()
                        .name(client_addr.clone())
                        .spawn(move || {
                            serve_connection(stream, &client_addr_thread, &names_registry_thread)
                        });

                if let Err(e) = spawn_result {
                    log(Event::SpawnFailed {
                        addr: &client_addr,
                        error: &e.to_string(),
                    });
                }
            }
            Err(e) => {
                let error = format!("Error accepting stream {e}");
                log(Event::AcceptFailed { error: &error });
            }
        }
    }

    Ok(())
}
