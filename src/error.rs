use std::{fmt, io};

use crate::{cli, config, todos};

#[derive(Debug)]
pub enum Error {
    Io(io::Error),
    Cli(cli::Error),
    Todo(todos::Error),
    Config(config::Error),
}

impl From<io::Error> for Error {
    fn from(err: io::Error) -> Self {
        Error::Io(err)
    }
}

impl From<cli::Error> for Error {
    fn from(err: cli::Error) -> Self {
        Error::Cli(err)
    }
}

impl From<todos::Error> for Error {
    fn from(err: todos::Error) -> Self {
        Error::Todo(err)
    }
}

impl From<config::Error> for Error {
    fn from(err: config::Error) -> Self {
        Error::Config(err)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(err) => write!(f, "Failed to initialize root dir: {}", err),
            Error::Cli(err) => fmt::Display::fmt(&err, f),
            Error::Todo(err) => fmt::Display::fmt(&err, f),
            Error::Config(err) => fmt::Display::fmt(&err, f),
        }
    }
}
