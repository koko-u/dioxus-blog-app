use axum::routing;

use crate::features::categories::handlers;
use crate::state;

pub fn router() -> axum::Router<state::AppState> {
    axum::Router::new().route(
        "/",
        routing::MethodRouter::new()
            .get(handlers::get_categories)
            .post(handlers::create_category),
    )
}
