use gaming_core::error::CoreError;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IpcError {
    pub code: String,
    pub message: String,
}

impl From<CoreError> for IpcError {
    fn from(error: CoreError) -> Self {
        let code = match error {
            CoreError::NotFound(_) => "NOT_FOUND",
            CoreError::Validation(_) => "VALIDATION_ERROR",
            CoreError::InstallationInvalid(_) => "INSTALLATION_INVALID",
            CoreError::LaunchFailed(_) => "LAUNCH_FAILED",
            CoreError::ProtectedAccessDenied => "PROTECTED_ACCESS_DENIED",
            CoreError::Storage(_) => "STORAGE_ERROR",
            CoreError::OsAdapter(_) => "OS_ADAPTER_ERROR",
        };

        Self {
            code: code.to_string(),
            message: error.to_string(),
        }
    }
}

pub type IpcResult<T> = Result<T, IpcError>;
