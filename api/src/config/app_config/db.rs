use crate::config::parser;
use crate::config::ssl_mode;
use crate::shared;

#[derive(Debug, Clone, clap::Args)]
pub struct DbConfig {
    #[arg(long, env = "DATABASE_HOST", default_value = "localhost", value_parser = parser::parse_host)]
    database_host: url::Host,
    #[arg(long, env = "DATABASE_PORT", default_value_t = 5432)]
    database_port: u16,
    #[arg(long, env = "DATABASE_USER", default_value = "postgres")]
    database_user: String,
    #[arg(long, env = "DATABASE_PASSWORD", default_value = "password")]
    database_password: secrecy::SecretString,
    #[arg(long, env = "DATABASE_NAME", default_value = "mydb")]
    database_name: String,
    #[arg(long, env = "DATABASE_SSLMODE", default_value_t = ssl_mode::SslMode::Prefer)]
    database_sslmode: ssl_mode::SslMode,
    #[arg(long, env = "MAX_CONNECTIONS", default_value = "10")]
    max_connections: shared::models::MaxConnections,
}

impl DbConfig {
    pub fn database_url(&self) -> String {
        use secrecy::ExposeSecret as _;
        format!(
            "postgresql://{user}:{password}@{host}:{port}/{dbname}?sslmode={sslmode}",
            user = self.database_user,
            password = self.database_password.expose_secret(),
            host = self.database_host,
            port = self.database_port,
            dbname = self.database_name,
            sslmode = self.database_sslmode
        )
    }

    pub fn max_connections(&self) -> shared::models::MaxConnections {
        self.max_connections
    }
}
