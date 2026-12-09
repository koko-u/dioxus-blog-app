use axum::response;

#[derive(Debug, derive_more::Display, derive_more::Error, derive_more::From)]
pub enum ApiError {
    #[display("{}", _0)]
    Client(client_error::ClientError),
    #[display("{}", _0)]
    Server(server_error::ServerError),
}

impl response::IntoResponse for ApiError {
    fn into_response(self) -> response::Response {
        match self {
            Self::Client(client_error) => client_error.into_response(),
            Self::Server(server_error) => server_error.into_response(),
        }
    }
}

pub mod client_error;
pub mod server_error;
