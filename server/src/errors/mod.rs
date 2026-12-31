use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use utoipa::ToSchema;

pub type AppResult<T> = Result<T, AgamottoError>;

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiErrorBody {
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiErrorResponse {
    pub success: bool,
    pub error: ApiErrorBody,
}

impl ApiErrorResponse {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            success: false,
            error: ApiErrorBody {
                code: code.into(),
                message: message.into(),
            },
        }
    }
}

#[derive(Debug, Error)]
pub enum AgamottoError {
    #[error("Configuration error: {0}")]
    Config(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Path violation: {0}")]
    PathViolation(String),

    #[error("Resource not found: {0}")]
    NotFound(String),

    #[error("Conflict: {0}")]
    Conflict(String),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Forbidden: {0}")]
    Forbidden(String),

    #[error("Rate limit exceeded: {0}")]
    RateLimited(String),

    #[error("Approval invalid or expired: {0}")]
    ApprovalState(String),

    #[error("Policy engine unavailable: {0}")]
    PolicyUnavailable(String),

    #[error("Local security ledger error: {0}")]
    Storage(String),

    #[error("Database error: {0}")]
    Database(String),

    #[error("Audit integrity error: {0}")]
    AuditIntegrity(String),

    #[error("Integration error: {0}")]
    Integration(String),

    #[error("Internal error: {0}")]
    Internal(String),
}

impl AgamottoError {
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::Config(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Validation(_) => StatusCode::BAD_REQUEST,
            Self::PathViolation(_) => StatusCode::BAD_REQUEST,
            Self::NotFound(_) => StatusCode::NOT_FOUND,
            Self::Conflict(_) => StatusCode::CONFLICT,
            Self::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            Self::Forbidden(_) => StatusCode::FORBIDDEN,
            Self::RateLimited(_) => StatusCode::TOO_MANY_REQUESTS,
            Self::ApprovalState(_) => StatusCode::CONFLICT,
            Self::PolicyUnavailable(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Storage(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::Database(_) => StatusCode::SERVICE_UNAVAILABLE,
            Self::AuditIntegrity(_) => StatusCode::INTERNAL_SERVER_ERROR,
            Self::Integration(_) => StatusCode::BAD_REQUEST,
            Self::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn error_code(&self) -> &'static str {
        match self {
            Self::Config(_) => "CONFIGURATION_ERROR",
            Self::Validation(_) => "VALIDATION_ERROR",
            Self::PathViolation(_) => "PATH_VIOLATION",
            Self::NotFound(_) => "NOT_FOUND",
            Self::Conflict(_) => "CONFLICT",
            Self::Unauthorized(_) => "UNAUTHORIZED",
            Self::Forbidden(_) => "FORBIDDEN",
            Self::RateLimited(_) => "RATE_LIMITED",
            Self::ApprovalState(_) => "INVALID_APPROVAL_STATE",
            Self::PolicyUnavailable(_) => "POLICY_UNAVAILABLE",
            Self::Storage(_) => "LEDGER_UNAVAILABLE",
            Self::Database(_) => "DATABASE_UNAVAILABLE",
            Self::AuditIntegrity(_) => "AUDIT_INTEGRITY_ERROR",
            Self::Integration(_) => "INTEGRATION_ERROR",
            Self::Internal(_) => "INTERNAL_ERROR",
        }
    }

    /// Public-safe message that avoids leaking internal paths, secrets, or stack details.
    pub fn public_message(&self) -> String {
        match self {
            Self::Internal(_) => "An internal security engine error occurred".to_string(),
            Self::Database(_) => "Cloud database backend is currently unavailable".to_string(),
            Self::Storage(_) => {
                "Authoritative local security ledger is unavailable; failing closed".to_string()
            }
            other => other.to_string(),
        }
    }
}

impl IntoResponse for AgamottoError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        let code = self.error_code();
        let msg = self.public_message();
        match &self {
            Self::Internal(detail)
            | Self::Database(detail)
            | Self::Storage(detail)
            | Self::AuditIntegrity(detail) => {
                tracing::error!(error_code = code, detail = %detail, "request failed");
            }
            _ => {
                tracing::warn!(error_code = code, status = %status.as_u16(), message = %msg, "request rejected");
            }
        }
        (status, Json(ApiErrorResponse::new(code, msg))).into_response()
    }
}
