use thiserror::Error;

/// Every way a use case or a port can fail.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AppError {
    #[error("the invoice does not exist")]
    NotFound,
    #[error("the invoice status does not allow this")]
    WrongStatus,
    /// Someone else saved a change first. Load everything again before trying
    /// again.
    #[error("the data changed since it was read")]
    Conflict,
    #[error("the file cannot be read as an invoice")]
    Unreadable,
    /// Worth trying again later. The text is for the logs, never for users.
    #[error("a service is unavailable: {0}")]
    Unavailable(String),
}
