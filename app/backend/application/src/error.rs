use thiserror::Error;

/// Every way a use case or a port can fail.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AppError {
    #[error("the invoice does not exist")]
    NotFound,
    #[error("the invoice status does not allow this")]
    WrongStatus,
    /// Load the supplier history again and repeat the fraud check.
    #[error("the supplier history changed since it was read")]
    Conflict,
    #[error("the file cannot be read as an invoice")]
    Unreadable,
    /// Worth trying again later. The text is for the logs, never for users.
    #[error("a service is unavailable: {0}")]
    Unavailable(String),
}
