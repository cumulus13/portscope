//! Error type shared by every module of the crate.

use std::fmt;

/// Everything that can go wrong while collecting or rendering socket data.
#[derive(Debug)]
pub enum Error {
    /// The operating system refused to enumerate sockets.
    Sockets(String),
    /// Process or system information could not be read.
    System(String),
    /// Writing to stdout/stderr or reading stdin failed.
    Io(std::io::Error),
    /// The command line was syntactically fine but semantically invalid.
    Usage(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Sockets(m) => write!(f, "cannot enumerate sockets: {m}"),
            Error::System(m) => write!(f, "cannot read system information: {m}"),
            Error::Io(e) => write!(f, "I/O error: {e}"),
            Error::Usage(m) => write!(f, "invalid usage: {m}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}

/// Crate-wide result alias.
pub type Result<T> = std::result::Result<T, Error>;
