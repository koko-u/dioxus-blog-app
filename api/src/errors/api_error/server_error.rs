use axum::http;
use axum::response;

use crate::errors;
use crate::shared;

#[derive(Debug, derive_more::Display, derive_more::Error, derive_more::From)]
#[display("Internal Server Error: {:?}", _0)]
#[from(
    http::header::InvalidHeaderValue,
    sqlx::Error,
    sea_orm::DbErr,
    std::io::Error,
    url::ParseError,
    uuid::Error,
    shared::SlugError,
    common::iter_ext::error::MoreThanOneError
)]
pub struct ServerError(Box<dyn std::error::Error + Send + Sync + 'static>);

impl<E> From<sea_orm::TransactionError<E>> for ServerError
where
    E: Into<ServerError>,
{
    fn from(error: sea_orm::TransactionError<E>) -> Self {
        match error {
            sea_orm::TransactionError::Connection(err) => err.into(),
            sea_orm::TransactionError::Transaction(e) => e.into(),
        }
    }
}

impl ServerError {
    pub fn is_unique_violation(&self) -> bool {
        match (
            self.0.downcast_ref::<sqlx::Error>(),
            self.0.downcast_ref::<sea_orm::DbErr>(),
        ) {
            (Some(sqlx::Error::Database(database_error)), _) => database_error.is_unique_violation(),
            (_, Some(error)) => matches!(
                error.sql_err(),
                Some(sea_orm::error::SqlErr::UniqueConstraintViolation(_))
            ),
            _ => false,
        }
    }

    pub fn not_yet_implemented() -> Self {
        ServerError(Box::new(errors::NotYetImplemented))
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
