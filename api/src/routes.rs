use crate::features::health_check;
use crate::state;

pub fn protected_routes() -> axum::Router<state::AppState> {
    axum::Router::new().route("/health-check", axum::routing::get(health_check::handlers::ok))
}

pub fn public_routes() -> axum::Router<state::AppState> {
    axum::Router::new()
}
