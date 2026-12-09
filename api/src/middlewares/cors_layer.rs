use axum::http;
use tower_http::cors;

use crate::config;
use crate::errors;

pub fn create_cors_layer(config: &config::AppConfig) -> Result<cors::CorsLayer, errors::ServerError> {
    let allow_origin = config.allow_origins()?;
    let layer = cors::CorsLayer::new()
        .allow_credentials(true)
        .allow_headers([
            http::header::AUTHORIZATION,
            http::header::CONTENT_TYPE,
            http::header::ACCEPT,
        ])
        .allow_methods([
            http::Method::GET,
            http::Method::POST,
            http::Method::PUT,
            http::Method::DELETE,
        ])
        .allow_origin(allow_origin);

    Ok(layer)
}
