//! RFC 42TAP wire protocol: all three binaries share the protocol
use std::str::FromStr;

/// A command sent by a client
pub enum Command {
    Look,
    Quit,
    Who,
    Inventory,
    Status,
    Quests,
    Move { direction: String },
    Take { item: String },  // multi-word
    Drop { item: String },  // multi-word
    Talk { npc: String },   // multi-word
    Attack { npc: String }, // multi-word
    Quest { npc: String },  // multi-word
    Connect { username: String },
    Chat { scope: Scope, message: String },
    GroupCreate,
    GroupInvite { username: String },
    GroupJoin { group: String },
    GroupLeave,
}

pub enum Scope {
    Global,
    Room,
    Group,
}

pub enum ParseError {
    BadArguments,
    UnknownCommand,
}

fn no_args(args: &str, cmd: Command) -> Result<Command, ParseError> {
    if args.is_empty() {
        Ok(cmd)
    } else {
        Err(ParseError::BadArguments)
    }
}

fn required(args: &str) -> Result<&str, ParseError> {
    if args.is_empty() {
        Err(ParseError::BadArguments)
    } else {
        Ok(args)
    }
}

fn single(args: &str) -> Result<&str, ParseError> {
    if args.is_empty() || args.contains(' ') {
        Err(ParseError::BadArguments)
    } else {
        Ok(args)
    }
}

fn group_args(args: &str) -> Result<Command, ParseError> {
    let rest = required(args)?;
    let (sub, rest) = rest.split_once(' ').unwrap_or((rest, ""));
    let verb = sub.to_ascii_uppercase();
    match verb.as_str() {
        "CREATE" => no_args(rest, Command::GroupCreate),
        "LEAVE" => no_args(rest, Command::GroupLeave),
        "INVITE" => Ok(Command::GroupInvite {
            username: single(rest)?.to_string(),
        }),
        "JOIN" => Ok(Command::GroupJoin {
            group: single(rest)?.to_string(),
        }),
        _ => Err(ParseError::BadArguments),
    }
}

fn chat_args(args: &str) -> Result<Command, ParseError> {
    let rest = required(args)?;
    let (arg_scope, msg) = rest.split_once(' ').unwrap_or((rest, ""));
    let scope = arg_scope.to_ascii_uppercase();
    match scope.as_str() {
        "GLOBAL" => Ok(Command::Chat {
            scope: Scope::Global,
            message: required(msg)?.to_string(),
        }),
        "ROOM" => Ok(Command::Chat {
            scope: Scope::Room,
            message: required(msg)?.to_string(),
        }),
        "GROUP" => Ok(Command::Chat {
            scope: Scope::Group,
            message: required(msg)?.to_string(),
        }),
        _ => Err(ParseError::BadArguments),
    }
}

impl FromStr for Command {
    type Err = ParseError;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let line = line.strip_suffix('\n').unwrap_or(line);
        let line = line.strip_suffix('\r').unwrap_or(line);
        let (command, args) = line.split_once(' ').unwrap_or((line, ""));
        let verb = command.to_ascii_uppercase();
        match verb.as_str() {
            "LOOK" => no_args(args, Command::Look),
            "QUIT" => no_args(args, Command::Quit),
            "WHO" => no_args(args, Command::Who),
            "INVENTORY" => no_args(args, Command::Inventory),
            "STATUS" => no_args(args, Command::Status),
            "QUESTS" => no_args(args, Command::Quests),
            "MOVE" => Ok(Command::Move {
                direction: single(args)?.to_string(),
            }),
            "TAKE" => Ok(Command::Take {
                item: required(args)?.to_string(),
            }),
            "DROP" => Ok(Command::Drop {
                item: required(args)?.to_string(),
            }),
            "TALK" => Ok(Command::Talk {
                npc: required(args)?.to_string(),
            }),
            "ATTACK" => Ok(Command::Attack {
                npc: required(args)?.to_string(),
            }),
            "QUEST" => Ok(Command::Quest {
                npc: required(args)?.to_string(),
            }),
            "CONNECT" => Ok(Command::Connect {
                username: single(args)?.to_string(),
            }),
            "GROUP" => group_args(args),
            "CHAT" => chat_args(args),
            _ => Err(ParseError::UnknownCommand),
        }
    }
}
