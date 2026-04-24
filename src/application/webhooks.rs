use chrono::Utc;
use thiserror::Error;
use tracing::{info, warn};
use uuid::Uuid;

use crate::{
    domain::entities::webhook::WebhookEntity,
    infrastructure::{
        InfrastructureError, olvid_daemon::OlvidDaemonClient, postgres::webhooks::Webhook,
    },
};

#[derive(Error, Debug)]
pub enum WebhookError {
    #[error("Webhook not found")]
    NotFound,
    #[error("Provided identity does not exist")]
    IdentityNotExists,
    #[error("Provided discussion does not exist")]
    DiscussionNotExists,
    #[error("Something went wrong when joining external dependencies")]
    Technical(#[from] InfrastructureError),
}

pub async fn get_webhooks(pool: &sqlx::PgPool) -> Result<Vec<WebhookEntity>, WebhookError> {
    let mut transaction = pool.begin().await.map_err(InfrastructureError::Database)?;

    let webhooks = Webhook::find_all(&mut transaction).await?;

    

    transaction
        .commit()
        .await
        .map_err(InfrastructureError::Database)?;

    Ok(webhooks)
}

pub async fn create_webhook(
    pool: &sqlx::PgPool,
    olvid_daemon_client: &mut OlvidDaemonClient,
    name: String,
    description: Option<String>,
    discussion_id: u64,
    olvid_identity_key: Uuid,
) -> Result<WebhookEntity, WebhookError> {
    info!("Creating webhook {:}", name);

    // Verify that provided olvid identity exists in daemon before persisting webhook
    if !olvid_daemon_client
        .identity_exists(olvid_identity_key)
        .await
        .unwrap_or(false)
    {
        warn!("Could not create webhook: provided Olvid identity does not exist");

        return Err(WebhookError::IdentityNotExists);
    }

    // Verify that provided olvid discussion exists before persisting webhook
    if !olvid_daemon_client
        .discussion_exists(olvid_identity_key, discussion_id)
        .await
        .unwrap_or(false)
    {
        warn!(
            "Could not create webhook: provided olvid discussion ({}) does not exist",
            discussion_id
        );

        return Err(WebhookError::DiscussionNotExists);
    }

    let mut transaction = pool.begin().await.map_err(InfrastructureError::Database)?;

    let generated_webhook_key = Uuid::new_v4();

    let webhook_to_persist = Webhook::builder()
        .name(name)
        .maybe_description(description)
        .olvid_identity_key(olvid_identity_key)
        .secret_key(generated_webhook_key)
        .created_at(Utc::now())
        .olvid_discussion_id(discussion_id)
        .build();

    let persisted_webhook = webhook_to_persist.save(&mut transaction).await?;

    transaction
        .commit()
        .await
        .map_err(InfrastructureError::Database)?;

    Ok(persisted_webhook)
}

pub async fn trigger_webhook(
    pool: &sqlx::PgPool,
    olvid_daemon_client: &mut OlvidDaemonClient,
    webhook_secret_key: Uuid,
    content: String,
) -> Result<(), WebhookError> {
    let mut transaction = pool.begin().await.map_err(InfrastructureError::Database)?;

    let maybe_webhook_to_trigger =
        Webhook::find_by_secret_key(&mut transaction, webhook_secret_key).await?;

    if maybe_webhook_to_trigger.is_none() {
        return Err(WebhookError::NotFound);
    }

    let webhook_to_trigger = maybe_webhook_to_trigger.unwrap();

    info!(
        "Triggering webhook to discussion {}",
        webhook_to_trigger.discussion_id
    );

    olvid_daemon_client
        .send_message(
            webhook_to_trigger.olvid_identity_key,
            webhook_to_trigger.discussion_id,
            content,
        )
        .await?;

    transaction
        .commit()
        .await
        .map_err(InfrastructureError::Database)?;

    Ok(())
}
