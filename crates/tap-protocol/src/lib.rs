//! RFC 42TAP wire protocol: all three binaries share the protocol
use std::str::FromStr;

/// A command sent by a client
#[derive(Debug, PartialEq)]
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

#[derive(Debug, PartialEq)]
pub enum Scope {
    Global,
    Room,
    Group,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    BadArguments,
    UnknownCommand,
    ControlCharacter,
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
        if line.chars().any(char::is_control) {
            return Err(ParseError::ControlCharacter);
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn look_takes_no_arguments() {
        assert_eq!("LOOK".parse::<Command>(), Ok(Command::Look));
    }

    #[test]
    fn unknown_verb_is_rejected() {
        assert_eq!("FOO".parse::<Command>(), Err(ParseError::UnknownCommand));
    }

    #[test]
    fn verb_is_case_insensitive() {
        assert_eq!("look".parse::<Command>(), Ok(Command::Look));
        assert_eq!("LoOk".parse::<Command>(), Ok(Command::Look));
    }

    #[test]
    fn take_keeps_multi_word_name() {
        assert_eq!(
            "TAKE Healing Potion".parse::<Command>(),
            Ok(Command::Take {
                item: "Healing Potion".to_string()
            })
        );
    }

    #[test]
    fn arguments_keep_their_case() {
        assert_eq!(
            "take Healing Potion".parse::<Command>(),
            Ok(Command::Take {
                item: "Healing Potion".to_string()
            })
        );
    }

    #[test]
    fn trailing_newline_is_tolerated() {
        assert_eq!("LOOK\n".parse::<Command>(), Ok(Command::Look));
        assert_eq!("LOOK\r".parse::<Command>(), Ok(Command::Look));
        assert_eq!("LOOK\r\n".parse::<Command>(), Ok(Command::Look));
    }

    #[test]
    fn extra_arguments_are_rejected() {
        assert_eq!(
            "LOOK extra".parse::<Command>(),
            Err(ParseError::BadArguments)
        );
    }

    #[test]
    fn missing_argument_is_rejected() {
        assert_eq!("TAKE".parse::<Command>(), Err(ParseError::BadArguments));
    }

    #[test]
    fn single_token_arguments_reject_a_second_token() {
        assert_eq!(
            "MOVE north extra".parse::<Command>(),
            Err(ParseError::BadArguments)
        );
        assert_eq!(
            "CONNECT alice bob".parse::<Command>(),
            Err(ParseError::BadArguments)
        );
    }

    #[test]
    fn chat_keeps_the_whole_message() {
        assert_eq!(
            "CHAT GLOBAL Hello everyone".parse::<Command>(),
            Ok(Command::Chat {
                scope: Scope::Global,
                message: "Hello everyone".to_string()
            })
        );
    }

    #[test]
    fn chat_rejects_an_unknown_scope() {
        assert_eq!(
            "CHAT NOPE hi".parse::<Command>(),
            Err(ParseError::BadArguments)
        );
    }

    #[test]
    fn group_subcommands_parse() {
        assert_eq!("GROUP CREATE".parse::<Command>(), Ok(Command::GroupCreate));
        assert_eq!("GROUP LEAVE".parse::<Command>(), Ok(Command::GroupLeave));
        assert_eq!(
            "GROUP INVITE bob".parse::<Command>(),
            Ok(Command::GroupInvite {
                username: "bob".to_string()
            })
        );
        assert_eq!(
            "GROUP JOIN guild".parse::<Command>(),
            Ok(Command::GroupJoin {
                group: "guild".to_string()
            })
        );
    }

    #[test]
    fn empty_line_is_unknown() {
        assert_eq!("".parse::<Command>(), Err(ParseError::UnknownCommand));
        assert_eq!("   ".parse::<Command>(), Err(ParseError::UnknownCommand));
    }

    #[test]
    fn multi_byte_input_does_not_panic() {
        assert_eq!(
            "TAKE é€🙂".parse::<Command>(),
            Ok(Command::Take {
                item: "é€🙂".to_string()
            })
        );
        assert_eq!("é".parse::<Command>(), Err(ParseError::UnknownCommand));
    }

    #[test]
    fn a_bell_in_a_username_is_refused() {
        assert_eq!(
            "CONNECT a\u{7}b".parse::<Command>(),
            Err(ParseError::ControlCharacter)
        );
    }

    #[test]
    fn an_escape_sequence_in_a_chat_message_is_refused() {
        assert_eq!(
            "CHAT GLOBAL \u{1b}[31mred".parse::<Command>(),
            Err(ParseError::ControlCharacter)
        );
    }

    #[test]
    fn the_delete_character_is_refused() {
        assert_eq!(
            "CONNECT ali\u{7f}ce".parse::<Command>(),
            Err(ParseError::ControlCharacter)
        );
    }

    #[test]
    fn a_c1_control_is_refused() {
        assert_eq!(
            "CONNECT a\u{85}b".parse::<Command>(),
            Err(ParseError::ControlCharacter)
        );
    }

    #[test]
    fn a_tab_is_refused_and_is_not_an_argument_separator() {
        assert_eq!(
            "MOVE\tnorth".parse::<Command>(),
            Err(ParseError::ControlCharacter)
        );
    }

    #[test]
    fn a_control_character_in_the_verb_is_not_an_unknown_command() {
        assert_eq!(
            "CON\u{1b}NECT alice".parse::<Command>(),
            Err(ParseError::ControlCharacter)
        );
    }

    #[test]
    fn the_line_terminator_is_not_a_control_character() {
        assert_eq!("LOOK\n".parse::<Command>(), Ok(Command::Look));
        assert_eq!("LOOK\r\n".parse::<Command>(), Ok(Command::Look));
        assert_eq!("LOOK\r".parse::<Command>(), Ok(Command::Look));
    }
}
