use std::sync;

use api::config;
use api::middlewares;
use api::state;
use axum::middleware;
use tower_http::trace;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> eyre::Result<()> {
    color_eyre::install()?;

    let env_filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(true)
        .init();

    let config = config::AppConfig::new()?;

    let state = state::AppState::new(sync::Arc::clone(&config)).await?;
    let auth_layer = middlewares::create_auth_layer::<api::AppRole>(config.id_provider());
    let cors_layer = middlewares::create_cors_layer(&config)?;

    // routing
    let public_routes = api::public_routes();
    let protected_routes = api::protected_routes()
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            middlewares::resolve_current_user,
        ))
        .route_layer(auth_layer);

    let app = axum::Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .layer(cors_layer)
        .layer(trace::TraceLayer::new_for_http())
        .with_state(state);

    #[cfg(feature = "api-doc")]
    let app = {
        use api::openapi;
        use axum::routing;

        app.merge(axum::Router::new().route("/scalar", routing::get(openapi::scalar)))
    };

    let listener = tokio::net::TcpListener::bind(config.addrs()).await?;
    tracing::info!("Listening on {}", listener.local_addr()?);
    axum::serve(listener, app).await?;

    Ok(())
}
