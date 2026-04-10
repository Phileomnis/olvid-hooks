use hmac::{Hmac, Mac, digest::MacError};
use sha2::Sha256;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AuthError {
    #[error("Signature verification failed")]
    SignatureFailed(#[from] MacError),
}

type HmacSha256 = Hmac<Sha256>;

pub struct HmacSecretKey(pub Vec<u8>);
pub struct WebhookSignature(pub Vec<u8>);

pub async fn verify_incoming_webhook(
    hmac_secret_key: HmacSecretKey,
    signature: WebhookSignature,
    message: &[u8],
) -> Result<(), AuthError> {
    let mut mac = HmacSha256::new_from_slice(&hmac_secret_key.0).unwrap();

    let mut message_to_verify = Vec::<u8>::new();
    message_to_verify.extend_from_slice(message);

    mac.update(&message_to_verify);
    mac.verify_slice(&signature.0)?;

    Ok(())
}
