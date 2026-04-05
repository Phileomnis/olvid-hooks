use std::{sync::Arc};

use clap::Parser;
use olvid_webhooks::{
    AppState,
    config::AppConfig,
    infrastructure::{self, olvid_daemon},
    presentation,
};

#[tokio::main]
async fn main() -> Result<(), anyhow::Error> {
    tracing_subscriber::fmt::init();
    
    dotenv::dotenv().ok();

    // env_logger::init();

    let config = AppConfig::parse();

    // set up connection pool
    let pool = infrastructure::postgres::init_pool(&config.database_url)
        .await
        .expect("PostgreSQL database should be reachable");

    sqlx::migrate!().run(&pool).await.expect("SQL migrations should be able to run, please verify that PostgreSQL database is up and reachable");

    let olvid_daemon_client = olvid_daemon::OlvidDaemonClient::init(&config.olvid_daemon_url)
        .await
        .expect("Olvid Daemon should be up and reachable");

    let app_state = AppState {
        pg_pool: pool,
        olvid_daemon_client,
        app_config: config,
    };

    let app = presentation::rest::routes::router(Arc::new(app_state));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();

    let _ = axum::serve(listener, app).await;

    Ok(())
}
