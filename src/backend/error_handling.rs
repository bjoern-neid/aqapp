use std::fmt::{Display, Formatter};

/// Error types related to internal errors of the application
#[derive(Debug, Clone)]
pub enum InternalError {
    ConversionError { what: String, why: String },
    MissingValueError { variable_name: String },
}

impl Display for InternalError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            InternalError::ConversionError { what, why } => {
                write!(f, "Unable to convert '{what}': {why}")
            }
            InternalError::MissingValueError { variable_name } => {
                write!(f, "'{variable_name}' must not be None")
            }
        }
    }
}

impl std::error::Error for InternalError {}
