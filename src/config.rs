#[derive(clap::Parser, Clone)]
pub struct AppConfig {
    #[clap(long, env)]
    pub database_url: String,
    #[clap(long, env)]
    pub olvid_daemon_url: String,
    #[clap(long, env)]
    pub hmac_secret_key: Option<String>,
    #[clap(long, env)]
    pub signature_http_header: Option<String>,
    #[clap(long, env)]
    pub timestamp_http_header: Option<String>,
}
