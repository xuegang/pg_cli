use crate::types::*;
use crate::db;

pub struct App {
    pub state: AppState,
    pub db_client: Option<tokio_postgres::Client>,
}

impl App {
    pub fn new(config: &ConnectionConfig) -> Self {
        let status = StatusState {
            host: config.host.clone(),
            port: config.port,
            db_name: config.dbname.clone(),
            ..Default::default()
        };

        Self {
            state: AppState {
                status,
                ..Default::default()
            },
            db_client: None,
        }
    }

    pub async fn connect(&mut self, config: &ConnectionConfig) {
        match db::connect(config).await {
            Ok((client, version)) => {
                self.state.status.connected = true;
                self.state.status.version = version;
                self.state.status.error_message = None;
                self.db_client = Some(client);
            }
            Err(e) => {
                self.state.status.connected = false;
                self.state.status.error_message = Some(e);
            }
        }
    }

    pub fn has_db(&self) -> bool {
        self.db_client.is_some()
    }

    pub fn client(&self) -> &tokio_postgres::Client {
        self.db_client.as_ref().expect("DB not connected")
    }
}
