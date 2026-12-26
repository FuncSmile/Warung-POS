use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ErrorDetail {
    pub field: Option<String>,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ErrorBody {
    pub code: String,
    pub details: Vec<ErrorDetail>,
}

#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct ErrorResponse {
    pub success: bool,
    pub message: String,
    pub error: ErrorBody,
}

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{message}")]
    BadRequest {
        code: String,
        message: String,
        details: Vec<ErrorDetail>,
    },

    #[error("{0}")]
    Unauthorized(String),

    #[error("{0}")]
    Forbidden(String),

    #[error("{0}")]
    NotFound(String),

    #[error("{code}: {message}")]
    Conflict { code: String, message: String },

    #[error("{message}")]
    Unprocessable {
        code: String,
        message: String,
        details: Vec<ErrorDetail>,
    },

    #[error("{0}")]
    TooManyRequests(String),

    #[error("Terjadi kesalahan internal server")]
    Internal(#[source] Option<anyhow_like::BoxError>),
}

mod anyhow_like {
    pub type BoxError = Box<dyn std::error::Error + Send + Sync>;
}

impl AppError {
    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::BadRequest {
            code: "BAD_REQUEST".to_string(),
            message: message.into(),
            details: vec![],
        }
    }

    pub fn validation(message: impl Into<String>, details: Vec<ErrorDetail>) -> Self {
        Self::Unprocessable {
            code: "VALIDATION_ERROR".to_string(),
            message: message.into(),
            details,
        }
    }

    pub fn unprocessable(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Unprocessable {
            code: code.into(),
            message: message.into(),
            details: vec![],
        }
    }

    pub fn conflict(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::Conflict {
            code: code.into(),
            message: message.into(),
        }
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::Unauthorized(message.into())
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::Forbidden(message.into())
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound(message.into())
    }

    pub fn too_many_requests(message: impl Into<String>) -> Self {
        Self::TooManyRequests(message.into())
    }

    pub fn internal_msg(msg: impl Into<String>) -> Self {
        tracing::error!("internal error: {}", msg.into());
        Self::Internal(None)
    }

    pub fn status_code(&self) -> StatusCode {
        match self {
            AppError::BadRequest { .. } => StatusCode::BAD_REQUEST,
            AppError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            AppError::Forbidden(_) => StatusCode::FORBIDDEN,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::Conflict { .. } => StatusCode::CONFLICT,
            AppError::Unprocessable { .. } => StatusCode::UNPROCESSABLE_ENTITY,
            AppError::TooManyRequests(_) => StatusCode::TOO_MANY_REQUESTS,
            AppError::Internal(_) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status = self.status_code();
        let (code, message, details) = match self {
            AppError::BadRequest {
                code,
                message,
                details,
            } => (code, message, details),
            AppError::Unauthorized(msg) => ("UNAUTHORIZED".to_string(), msg, vec![]),
            AppError::Forbidden(msg) => ("FORBIDDEN".to_string(), msg, vec![]),
            AppError::NotFound(msg) => ("NOT_FOUND".to_string(), msg, vec![]),
            AppError::Conflict { code, message } => (code, message, vec![]),
            AppError::Unprocessable {
                code,
                message,
                details,
            } => (code, message, details),
            AppError::TooManyRequests(msg) => ("RATE_LIMITED".to_string(), msg, vec![]),
            AppError::Internal(err) => {
                if let Some(e) = err {
                    tracing::error!(error = %e, "internal server error");
                }
                (
                    "INTERNAL_ERROR".to_string(),
                    "Terjadi kesalahan internal server".to_string(),
                    vec![],
                )
            }
        };

        let body = ErrorResponse {
            success: false,
            message,
            error: ErrorBody { code, details },
        };
        (status, Json(body)).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match err {
            sqlx::Error::RowNotFound => AppError::NotFound("Data tidak ditemukan".to_string()),
            sqlx::Error::Database(db_err) => {
                if db_err.code().as_deref() == Some("23505") {
                    AppError::conflict("DUPLICATE_RESOURCE", "Data sudah ada")
                } else if db_err.code().as_deref() == Some("23503") {
                    AppError::unprocessable("FOREIGN_KEY_VIOLATION", "Referensi data tidak valid")
                } else if db_err.code().as_deref() == Some("23514") {
                    AppError::unprocessable("CHECK_VIOLATION", "Nilai data tidak memenuhi aturan")
                } else {
                    tracing::error!(db_code = ?db_err.code(), "database error occurred");
                    AppError::Internal(None)
                }
            }
            other => {
                tracing::error!(error = %other, "sqlx error occurred");
                AppError::Internal(None)
            }
        }
    }
}

impl From<validator::ValidationErrors> for AppError {
    fn from(errors: validator::ValidationErrors) -> Self {
        let details = errors
            .field_errors()
            .into_iter()
            .flat_map(|(field, errs)| {
                errs.iter().map(move |e| ErrorDetail {
                    field: Some(field.to_string()),
                    message: e
                        .message
                        .as_ref()
                        .map(|m| m.to_string())
                        .unwrap_or_else(|| format!("Field {} tidak valid", field)),
                })
            })
            .collect();

        AppError::validation("Validasi input gagal", details)
    }
}

pub type AppResult<T> = Result<T, AppError>;
