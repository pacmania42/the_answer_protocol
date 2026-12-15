use crate::command::ParseError;
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum ErrorKind {
    UnknownCommand,
    BadArguments,
    NotAuthenticated,
    AlreadyAuthenticated,
    LineTooLong,
    InvalidEncoding,
    NameInUse,
    InvalidCharacter,
}

impl ErrorKind {
    fn parts(&self) -> (u16, &'static str) {
        match self {
            Self::UnknownCommand => (400, "UNKNOWN_COMMAND"),
            Self::BadArguments => (400, "BAD_ARGUMENTS"),
            Self::NotAuthenticated => (400, "NOT_AUTHENTICATED"),
            Self::AlreadyAuthenticated => (400, "ALREADY_AUTHENTICATED"),
            Self::LineTooLong => (400, "LINE_TOO_LONG"),
            Self::InvalidEncoding => (400, "INVALID_ENCODING"),
            Self::NameInUse => (201, "NAME_IN_USE"),
            Self::InvalidCharacter => (400, "INVALID_CHARACTER"),
        }
    }

    pub fn code(&self) -> u16 {
        self.parts().0
    }
    pub fn name(&self) -> &'static str {
        self.parts().1
    }
}

impl From<ParseError> for ErrorKind {
    fn from(error: ParseError) -> Self {
        match error {
            ParseError::UnknownCommand => ErrorKind::UnknownCommand,
            ParseError::BadArguments => ErrorKind::BadArguments,
            ParseError::ControlCharacter => ErrorKind::InvalidCharacter,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum Response {
    Hello,
    Connected,
    Bye,
    Error(ErrorKind),
}

impl Response {
    pub fn code(&self) -> Option<u16> {
        match self {
            Response::Error(kind) => Some(kind.code()),
            _ => None,
        }
    }
}

impl fmt::Display for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Response::Hello => write!(f, "OK hello proto=1"),
            Response::Connected => write!(f, "OK connected"),
            Response::Bye => write!(f, "OK bye"),
            Response::Error(kind) => {
                let code = kind.code();
                let name = kind.name();
                write!(f, "ERR {code} {name}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn successful_responses_match_the_rfc() {
        assert_eq!(Response::Hello.to_string(), "OK hello proto=1");
        assert_eq!(Response::Connected.to_string(), "OK connected");
        assert_eq!(Response::Bye.to_string(), "OK bye");
    }

    #[test]
    fn errors_render_code_then_name() {
        assert_eq!(
            Response::Error(ErrorKind::BadArguments).to_string(),
            "ERR 400 BAD_ARGUMENTS"
        );
    }

    #[test]
    fn name_in_use_keeps_the_code_from_the_rfc() {
        assert_eq!(ErrorKind::NameInUse.code(), 201);
        assert_eq!(ErrorKind::NameInUse.name(), "NAME_IN_USE");
        assert_eq!(
            Response::Error(ErrorKind::NameInUse).to_string(),
            "ERR 201 NAME_IN_USE"
        );
    }

    #[test]
    fn parse_errors_become_wire_errors() {
        assert_eq!(
            ErrorKind::from(ParseError::UnknownCommand),
            ErrorKind::UnknownCommand
        );
        assert_eq!(
            ErrorKind::from(ParseError::BadArguments),
            ErrorKind::BadArguments
        );
        assert_eq!(
            ErrorKind::from(ParseError::ControlCharacter),
            ErrorKind::InvalidCharacter
        );
    }

    #[test]
    fn a_control_character_renders_as_an_added_400() {
        assert_eq!(ErrorKind::InvalidCharacter.code(), 400);
        assert_eq!(ErrorKind::InvalidCharacter.name(), "INVALID_CHARACTER");
        assert_eq!(
            Response::Error(ErrorKind::InvalidCharacter).to_string(),
            "ERR 400 INVALID_CHARACTER"
        );
    }

    #[test]
    fn display_adds_no_line_terminator() {
        assert!(!Response::Hello.to_string().ends_with('\n'));
    }
}
