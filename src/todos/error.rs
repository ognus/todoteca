use std::{fmt, io, num::ParseIntError};

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    TimeFormat(time::error::Format),
    TimeParse(time::error::Parse),
    TimeIndeterminateOffset(time::error::IndeterminateOffset),
    Unserialize(String),
    ParseInt(ParseIntError),
    NotFound(u16),
}

impl From<io::Error> for Error {
    fn from(err: io::Error) -> Self {
        Error::Io(err)
    }
}

impl From<ParseIntError> for Error {
    fn from(err: ParseIntError) -> Self {
        Error::ParseInt(err)
    }
}

impl From<time::error::Format> for Error {
    fn from(value: time::error::Format) -> Self {
        Error::TimeFormat(value)
    }
}

impl From<time::error::Parse> for Error {
    fn from(value: time::error::Parse) -> Self {
        Error::TimeParse(value)
    }
}

impl From<time::error::IndeterminateOffset> for Error {
    fn from(value: time::error::IndeterminateOffset) -> Self {
        Error::TimeIndeterminateOffset(value)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(err) => write!(f, "File reading/writing error: {}", err),
            Error::Unserialize(todo) => write!(f, "serialized todo item is malformed: {}", todo),
            Error::NotFound(id) => write!(f, "todo with id {} not found", id),
            Error::ParseInt(err) => write!(f, "error parsing todo id: {}", err),
            Error::TimeFormat(err) => write!(f, "error formatting date/time: {}", err),
            Error::TimeParse(err) => write!(f, "error parsing date/time: {}", err),
            Error::TimeIndeterminateOffset(err) => {
                write!(f, "couldn't get local time offset: {}", err)
            }
        }
    }
}
