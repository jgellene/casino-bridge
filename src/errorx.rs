use std::fmt;

/// Bridge-specific error types
#[derive(Debug, Clone)]
pub enum BridgeError {
    /// Configuration error
    ConfigError(String),
    /// Validation error
    ValidationError(String),
    /// Conversion error
    ConversionError(String),
    /// IO error
    IoError(String),
    /// Network error
    NetworkError(String),
    /// Database error
    DatabaseError(String),
    /// Generic error
    GenericError(String),
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BridgeError::ConfigError(msg) => write!(f, "Configuration error: {}", msg),
            BridgeError::ValidationError(msg) => write!(f, "Validation error: {}", msg),
            BridgeError::ConversionError(msg) => write!(f, "Conversion error: {}", msg),
            BridgeError::IoError(msg) => write!(f, "IO error: {}", msg),
            BridgeError::NetworkError(msg) => write!(f, "Network error: {}", msg),
            BridgeError::DatabaseError(msg) => write!(f, "Database error: {}", msg),
            BridgeError::GenericError(msg) => write!(f, "Error: {}", msg),
        }
    }
}

impl std::error::Error for BridgeError {}

impl From<PolarsError> for BridgeError {
    fn from(err: PolarsError) -> Self {
        BridgeError::ConversionError(format!("Polars error: {}", err))
    }
}

impl From<std::io::Error> for BridgeError {
    fn from(err: std::io::Error) -> Self {
        BridgeError::IoError(err.to_string())
    }
}

/// Result type for bridge operations
pub type BridgeResult<T> = Result<T, BridgeError>;