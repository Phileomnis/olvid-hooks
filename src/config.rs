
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

pub struct SignatureVerificationConfig {
    hmac_secret_key: String,
    signature_http_header: String,
    timestamp_http_header: String
}

// impl AppConfig {
//     pub fn get_signature_verification_config(&self) -> Option<SignatureVerificationConfig> {
//         if self.hmac_secret_key.is_some() && self.signature_http_header.is_some() && self.timestamp_http_header.is_some() {
//             return Some(SignatureVerificationConfig { hmac_secret_key: self.hmac_secret_key.clone().unwrap(), signature_http_header: self.signature_http_header.unwrap(), timestamp_http_header: self.timestamp_http_header.unwrap() })
//         }

//         None
//     }
// }