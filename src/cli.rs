use clap::Parser;
use crate::types::ConnectionConfig;

/// PostgreSQL TUI Client - a modern replacement for psql
#[derive(Parser, Debug)]
#[command(name = "pg_cli", version, about)]
pub struct Cli {
    /// Connection URI (e.g. postgresql://user:pass@host:5432/dbname)
    pub uri: Option<String>,

    /// Database host
    #[arg(short = 'H', long, default_value = "localhost")]
    pub host: String,

    /// Database port
    #[arg(short = 'p', long, default_value_t = 5432)]
    pub port: u16,

    /// Database user
    #[arg(short = 'U', long)]
    pub user: Option<String>,

    /// Database name
    #[arg(short = 'd', long)]
    pub dbname: Option<String>,

    /// Password (will prompt if not provided)
    #[arg(short = 'W', long)]
    pub password: Option<String>,
}

impl Cli {
    pub fn to_connection_config(&self) -> ConnectionConfig {
        if let Some(uri_str) = &self.uri {
            let parsed = url::Url::parse(uri_str).expect("Invalid connection URI");
            let host = parsed.host_str().unwrap_or("localhost").to_string();
            let port = parsed.port().unwrap_or(5432);
            let user = parsed.username().to_string();
            let password = parsed.password().map(|s| s.to_string());
            let dbname = parsed.path().trim_start_matches('/').to_string();

            ConnectionConfig {
                host,
                port,
                user: if user.is_empty() { whoami::username() } else { user },
                password,
                dbname: if dbname.is_empty() { whoami::username() } else { dbname },
            }
        } else {
            ConnectionConfig {
                host: self.host.clone(),
                port: self.port,
                user: self.user.clone().unwrap_or_else(whoami::username),
                password: self.password.clone(),
                dbname: self.dbname.clone().unwrap_or_else(whoami::username),
            }
        }
    }
}
