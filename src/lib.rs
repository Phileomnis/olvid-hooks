use sqlx::{Pool, Postgres};

use crate::{config::AppConfig, infrastructure::olvid_daemon};

pub mod application;
pub mod config;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

#[derive(Clone)]
pub struct AppState {
    pub pg_pool: Pool<Postgres>,
    pub olvid_daemon_client: olvid_daemon::OlvidDaemonClient,
    pub app_config: AppConfig,
}
