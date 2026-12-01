use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("resource not found: {0}")]
    NotFound(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("installation invalid: {0}")]
    InstallationInvalid(String),

    #[error("failed to launch game: {0}")]
    LaunchFailed(String),

    #[error("protected library access denied")]
    ProtectedAccessDenied,

    #[error("storage error: {0}")]
    Storage(String),

    #[error("os adapter error: {0}")]
    OsAdapter(String),
}

pub type CoreResult<T> = Result<T, CoreError>;
