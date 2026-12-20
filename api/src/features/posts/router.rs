use axum::routing;

use crate::features::posts::handlers;
use crate::state;

pub fn router() -> axum::Router<state::AppState> {
    axum::Router::new()
        .route(
            "/",
            routing::MethodRouter::new()
                .get(handlers::get_posts)
                .post(handlers::create_post),
        )
        .route(
            "/{slug}",
            routing::MethodRouter::new()
                .get(handlers::get_post_by_slug)
                .put(handlers::update_post)
                .delete(handlers::delete_post),
        )
}
