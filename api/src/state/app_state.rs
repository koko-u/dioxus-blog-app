use std::sync;

use axum::extract;
use sqlx::postgres;

use crate::config;
use crate::repository;
use crate::shared;

#[derive(Debug, Clone, extract::FromRef)]
pub struct AppState {
    pub config: sync::Arc<config::AppConfig>,
    pub pool: sqlx::PgPool,
    pub slug_creator: shared::services::SlugCreator,
    pub repository: repository::AppRepository,
}

impl AppState {
    pub async fn new(config: sync::Arc<config::AppConfig>) -> Result<Self, sqlx::Error> {
        let max_connections = config.db().max_connections();
        let database_url = config.db().database_url();

        let pool = postgres::PgPoolOptions::new()
            .max_connections(max_connections.into_inner())
            .after_connect(|conn, _meta| {
                Box::pin(async move {
                    // When directly invoking `Executor` methods,
                    // it is possible to execute multiple statements with one call.
                    let v = sqlx::query_scalar!("SELECT version()").fetch_one(conn).await?;
                    tracing::info!("{v:?}");
                    Ok(())
                })
            })
            .connect(&database_url)
            .await?;

        let slug_creator = shared::services::SlugCreator::default();

        let repository = repository::AppRepository::new(pool.clone());

        Ok(Self {
            config,
            pool,
            slug_creator,
            repository,
        })
    }
}
