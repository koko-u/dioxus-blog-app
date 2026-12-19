use std::sync;

use axum::extract;

use crate::config;
use crate::shared;

#[derive(Debug, Clone, extract::FromRef)]
pub struct AppState {
    pub config: sync::Arc<config::AppConfig>,
    pub db: sea_orm::DatabaseConnection,
    pub slug_creator: shared::services::SlugCreator,
}

impl AppState {
    pub async fn new(config: sync::Arc<config::AppConfig>) -> Result<Self, sea_orm::DbErr> {
        let max_connections = config.db().max_connections();
        let database_url = config.db().database_url();

        let mut connect_option = sea_orm::ConnectOptions::new(database_url);
        connect_option
            .sqlx_logging(false)
            .max_connections(max_connections.into_inner())
            .after_connect(move |conn| {
                use futures_util::FutureExt as _;

                async move { print_version(conn).await }.boxed()
            });
        let db = sea_orm::Database::connect(connect_option).await?;

        let slug_creator = shared::services::SlugCreator::default();

        Ok(Self {
            config,
            db,
            slug_creator,
        })
    }
}

async fn print_version(db: impl sea_orm::ConnectionTrait) -> Result<(), sea_orm::DbErr> {
    let result = db
        .query_one_raw(sea_orm::Statement::from_string(
            sea_orm::DbBackend::Postgres,
            "SELECT version())",
        ))
        .await;
    match result {
        Ok(Some(row)) => {
            let version = row.try_get_by_index::<String>(0)?;
            tracing::info!("{version}");
        }
        Ok(None) => {
            tracing::error!("Failed to get database version");
        }
        Err(err) => {
            tracing::error!(error=?err, "Failed to get database connection");
        }
    }
    Ok(())
}
