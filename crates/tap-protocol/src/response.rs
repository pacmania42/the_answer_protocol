use crate::command::ParseError;
use std::fmt;

#[derive(Debug, PartialEq)]
pub enum ErrorKind {
    UnknownCommand,
    BadArguments,
    NotAuthenticated,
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
