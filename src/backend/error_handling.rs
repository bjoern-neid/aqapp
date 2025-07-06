use rust_i18n::t;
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

/// Error types related errors likely caused by the user.
#[derive(Debug, Clone)]
pub enum UserError {
    EspNotFoundError,
    RequestExecutionFailedError { what: String, why: String },
}

impl Display for UserError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            UserError::EspNotFoundError => {
                let error_message = t!("ErrorHandling_EspNotFound");
                write!(f, "'{error_message}'")
            }
            UserError::RequestExecutionFailedError { what, why } => {
                let execution_failed_text = t!("ErrorHandling_RequestExecutionFailed");
                write!(f, "'{execution_failed_text}' '{what}': {why}")
            }
        }
    }
}
