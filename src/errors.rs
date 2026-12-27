//! Custom error types used by this crate
use crate::collections::{error_message, ErrorMessage};
use core::fmt;

/// Custom `Result` to prepopulate `Error` type
pub type Result<T> = core::result::Result<T, Error>;

/// A general error in parsing an AIS message
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum Error {
    /// The NMEA sentence or its payload is invalid
    Nmea { msg: ErrorMessage },
    /// The NMEA checksum does not match the sentence
    Checksum { expected: u8, found: u8 },
    /// The message ended before all of its required fields were read
    UnexpectedEndOfData,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nmea { msg } => write!(f, "Error parsing NMEA content: {msg}"),
            Self::Checksum { expected, found } => write!(
                f,
                "Checksum error; expected 0x{expected:x}, found 0x{found:x}"
            ),
            Self::UnexpectedEndOfData => f.write_str("Unexpected end of message data"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for Error {}

impl From<ErrorMessage> for Error {
    fn from(msg: ErrorMessage) -> Self {
        Self::Nmea { msg }
    }
}

#[cfg(feature = "alloc")]
impl From<&str> for Error {
    fn from(msg: &str) -> Self {
        Self::Nmea { msg: msg.into() }
    }
}

impl<E: fmt::Debug> From<nom::Err<E>> for Error {
    fn from(err: nom::Err<E>) -> Self {
        let summary = match err {
            nom::Err::Incomplete(_) => "Incomplete data",
            nom::Err::Error(_) => "Parser error",
            nom::Err::Failure(_) => "Parser unrecoverable failure",
        };
        error_message(summary, format_args!("{err:?}")).into()
    }
}
