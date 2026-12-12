use axum::http;
use axum::response;

use crate::shared;

#[derive(Debug, derive_more::Display, derive_more::Error, derive_more::From)]
#[display("Internal Server Error: {:?}", _0)]
#[from(
    http::header::InvalidHeaderValue,
    sqlx::Error,
    std::io::Error,
    url::ParseError,
    shared::SlugError
)]
pub struct ServerError(Box<dyn std::error::Error + Send + Sync + 'static>);

impl ServerError {
    pub fn is_unique_violation(&self) -> bool {
        match self.0.downcast_ref::<sqlx::Error>() {
            Some(sqlx::Error::Database(database_error)) => database_error.is_unique_violation(),
            _ => false,
        }
    }
}

impl response::IntoResponse for ServerError {
    fn into_response(self) -> response::Response {
        tracing::error!(error = %self);

        let problem_details = shared::responses::ProblemDetails::simple(
            "Internal Server Error",
            http::StatusCode::INTERNAL_SERVER_ERROR,
        );
        (
            http::StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(problem_details),
        )
            .into_response()
    }
}
