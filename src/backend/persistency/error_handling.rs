use rust_i18n::t;
use std::fmt::{Display, Formatter};

/// Error types related to the persistent storage
#[derive(Debug, Clone)]
pub enum PersistencyError {
    GenericPersistencyError,
}

impl Display for PersistencyError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            PersistencyError::GenericPersistencyError => {
                let error_msg = t!("PersistencyError_GenericError").to_string();
                write!(f, "{}", error_msg)
            }
        }
    }
}

impl std::error::Error for PersistencyError {}
