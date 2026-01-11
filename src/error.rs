use std::error::Error;
use std::fmt;
use std::fmt::Display;
use polars::prelude::PolarsError;

/// Custom error type for the casino bridge module
#[derive(Debug)]
pub enum CasinoBridgeError {
    /// Represents errors originating from the Polars library.
    PolarsError(PolarsError),
    /// Indicates an invalid operation was attempted.
    InvalidOperation(String),
    /// Represents other errors with a description.
    Other(String),
}

impl Display for CasinoBridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CasinoBridgeError::PolarsError(err) => 
                write!(f, "CasinoBridgeError: {}", err),
            CasinoBridgeError::InvalidOperation(details) => 
                write!(f, "CasinoBridgeError: {}", details),
            CasinoBridgeError::Other(details) => 
                write!(f, "CasinoBridgeError: {}", details),
        }
    }
}

impl Error for CasinoBridgeError {}

impl From<PolarsError> for CasinoBridgeError {
    fn from(err: PolarsError) -> Self {
        CasinoBridgeError::PolarsError(err)
    }
}

impl From<&str> for CasinoBridgeError {
    fn from(details: &str) -> Self {
        CasinoBridgeError::Other(details.to_string())
    }
}

impl CasinoBridgeError {
    /// Creates a new `CasinoBridgeError` with the given details.
    pub fn new(details: &str) -> Self {
        CasinoBridgeError::Other(details.to_string())
    }
}




/// Type alias for the CasinoBridgeError.
pub type CBError = CasinoBridgeError;

/// Type alias for a Result with CasinoBridgeError as the error type.
pub type CBResult<T> = Result<T, CasinoBridgeError>;




