//! Structured logging: one JSON object per line on stdout

use jiff::Timestamp;
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum Level {
    Info,
    Warn,
    Error,
}

#[derive(Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub(crate) enum Event<'a> {
    ServerStart {
        listen_addr: &'a str,
    },
    AcceptFailed {
        error: &'a str,
    },
    ClientError {
        addr: &'a str,
        error: &'a str,
    },
    ConnOpen {
        addr: &'a str,
    },
    ConnClose {
        addr: &'a str,
    },
    LineReceived {
        addr: &'a str,
        player: Option<&'a str>,
        line: &'a str,
    },
    LineRejected {
        addr: &'a str,
        player: Option<&'a str>,
        reason: RejectReason,
        bytes: usize,
    },
    ResponseSent {
        addr: &'a str,
        player: Option<&'a str>,
        response: &'a str,
        code: Option<u16>,
    },
    SpawnFailed {
        addr: &'a str,
        error: &'a str,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum RejectReason {
    TooLong,
    NoNewline,
}

#[derive(Serialize)]
struct LogEntry<'a> {
    ts: String,
    level: Level,
    #[serde(flatten)]
    event: Event<'a>,
}

fn write_log_line(ts: String, level: Level, event: Event) -> String {
    let line = LogEntry { ts, level, event };
    serde_json::to_string(&line)
        .expect("LogEntry holds only strings and integers, so serialization cannot fail")
}

impl Event<'_> {
    /// Return the right log level of that specific event
    pub(crate) fn level(&self) -> Level {
        match self {
            Event::ServerStart { .. }
            | Event::ConnOpen { .. }
            | Event::ConnClose { .. }
            | Event::LineReceived { .. } => Level::Info,

            Event::ResponseSent { code: Some(c), .. } if *c >= 900 => Level::Error,
            Event::ResponseSent { code: Some(_), .. } => Level::Warn,
            Event::ResponseSent { code: None, .. } => Level::Info,

            Event::LineRejected { .. } => Level::Warn,

            Event::AcceptFailed { .. } | Event::ClientError { .. } | Event::SpawnFailed { .. } => {
                Level::Error
            }
        }
    }
}

pub(crate) fn log(event: Event) {
    let now = Timestamp::now();
    let log_line = write_log_line(now.to_string(), event.level(), event);
    println!("{log_line}");
}
