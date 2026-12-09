use std::sync;

use axum::http;
use tower_http::cors;

use crate::config::parser;

#[derive(Debug, Clone, clap::Parser)]
pub struct AppConfig {
    #[arg(long, env = "SERVER_HOST", default_value = "localhost", value_parser = parser::parse_host)]
    host: url::Host,
    #[arg(long, env = "SERVER_PORT", default_value_t = 3000)]
    port: u16,

    #[arg(long, env = "CORS_ALLOW_ORIGINS", value_delimiter = ',', default_value = "*")]
    allow_origins: Vec<String>,

    #[command(flatten)]
    db_config: db::DbConfig,

    #[command(flatten)]
    s3_config: s3::S3Config,

    #[command(flatten)]
    id_provider_config: id_provider::IdProviderConfig,
}

impl AppConfig {
    pub fn new() -> Result<sync::Arc<Self>, clap::Error> {
        use clap::Parser;
        let config = Self::try_parse()?;
        Ok(sync::Arc::new(config))
    }

    pub fn allow_origins(&self) -> Result<cors::AllowOrigin, http::header::InvalidHeaderValue> {
        if self.allow_origins.contains(&"*".to_string()) {
            Ok(cors::Any.into())
        } else {
            let mut origins = Vec::<http::HeaderValue>::new();
            for origin in &self.allow_origins {
                let value = http::HeaderValue::from_str(origin)?;
                origins.push(value);
            }
            Ok(origins.into())
        }
    }

    pub fn addrs(&self) -> impl tokio::net::ToSocketAddrs {
        (self.host.to_string(), self.port)
    }

    pub fn db(&self) -> &db::DbConfig {
        &self.db_config
    }

    pub fn s3(&self) -> &s3::S3Config {
        &self.s3_config
    }

    pub fn id_provider(&self) -> &id_provider::IdProviderConfig {
        &self.id_provider_config
    }
}

pub mod db;
pub mod id_provider;
pub mod s3;
