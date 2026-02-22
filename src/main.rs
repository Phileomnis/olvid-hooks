use std::{sync::Arc, time::Duration};

use clap::Parser;
use sqlx::{Pool, Postgres, postgres::PgPoolOptions};

use crate::{config::AppConfig, infrastructure::olvid_daemon};

mod application;
mod domain;
mod infrastructure;
mod presentation;
mod config;

#[derive(Clone)]
pub struct AppState {
    pg_pool: Pool<Postgres>,
    olvid_daemon_client: olvid_daemon::OlvidDaemonClient,
    app_config: AppConfig
}

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    env_logger::init();

    let config = AppConfig::parse();

    // set up connection pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect(&config.database_url)
        .await
        .expect("PostgreSQL database should be reachable");

    sqlx::migrate!().run(&pool).await.expect("SQL migrations should be able to run, please verify that PostgreSQL database is up and reachable");

    let olvid_daemon_client = olvid_daemon::OlvidDaemonClient::init(&config.olvid_daemon_url)
        .await
        .expect("Olvid Daemon should be up and reachable");
    let app_state = AppState {
        pg_pool: pool,
        olvid_daemon_client,
        app_config: config
    };

    let app = presentation::rest::routes::router(Arc::new(app_state));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
