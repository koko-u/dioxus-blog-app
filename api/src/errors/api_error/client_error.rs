use axum::http;
use axum::response;

use crate::shared;

#[derive(Debug, Clone, derive_more::Display, derive_more::Error)]
pub enum ClientError {
    #[display("Validation error: {}", _0)]
    Validation(#[error(source)] garde::Report),
    #[display("Unauthorized error")]
    Unauthorized,
    #[display("Forbidden error")]
    Forbidden,
    #[display("Not found: {}", message)]
    NotFound { message: String },
    #[display("Conflict: {}", message)]
    Conflict { message: String },
}

impl ClientError {
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound {
            message: message.into(),
        }
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::Conflict {
            message: message.into(),
        }
    }
}

impl From<garde::Report> for ClientError {
    fn from(report: garde::Report) -> Self {
        Self::Validation(report)
    }
}

impl response::IntoResponse for ClientError {
    fn into_response(self) -> response::Response {
        match self {
            Self::Validation(report) => {
                tracing::warn!(report = ?report, "Validation error");
                let problem_details = shared::responses::ProblemDetails::from(report);
                (problem_details.status, axum::Json(problem_details)).into_response()
            }
            Self::Unauthorized => {
                tracing::warn!("Unauthorized error");
                let problem_details =
                    shared::responses::ProblemDetails::simple("Unauthorized", http::StatusCode::UNAUTHORIZED);
                (http::StatusCode::UNAUTHORIZED, axum::Json(problem_details)).into_response()
            }
            Self::Forbidden => {
                tracing::warn!("Forbidden error");
                let problem_details = shared::responses::ProblemDetails::simple(
                    "Permission Denied",
                    http::StatusCode::FORBIDDEN,
                );
                (http::StatusCode::FORBIDDEN, axum::Json(problem_details)).into_response()
            }
            Self::NotFound { message } => {
                tracing::info!(not_found = %message);
                let problem_details =
                    shared::responses::ProblemDetails::simple(message, http::StatusCode::NOT_FOUND);

                (http::StatusCode::NOT_FOUND, axum::Json(problem_details)).into_response()
            }
            Self::Conflict { message } => {
                tracing::info!(conflict = %message);
                let problem_details =
                    shared::responses::ProblemDetails::simple(message, http::StatusCode::CONFLICT);

                (http::StatusCode::CONFLICT, axum::Json(problem_details)).into_response()
            }
        }
    }
}
