use bon::Builder;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::{domain::entities::webhook::WebhookEntity, infrastructure::InfrastructureError};

#[derive(Builder, sqlx::FromRow, Debug)]
pub struct Webhook {
    #[builder(skip)]
    #[sqlx(try_from = "i32")]
    id: u64,
    name: String,
    description: Option<String>,
    #[sqlx(try_from = "i32")]
    pub olvid_discussion_id: u64,
    pub secret_key: Uuid,
    pub olvid_identity_key: Uuid,
    created_at: DateTime<Utc>,
}

impl From<Webhook> for WebhookEntity {
    fn from(val: Webhook) -> Self {
        WebhookEntity {
            id: val.id,
            name: val.name,
            description: val.description,
            discussion_id: val.olvid_discussion_id,
            secret_key: val.secret_key,
            olvid_identity_key: val.olvid_identity_key,
            created_at: val.created_at,
        }
    }
}

impl Webhook {
    pub async fn save(
        self,
        transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    ) -> Result<WebhookEntity, InfrastructureError> {
        sqlx::query!(
            r#"INSERT INTO webhooks (name, description, secret_key, olvid_discussion_id, olvid_identity_key, created_at)
            VALUES ( $1, $2, $3, $4, $5, $6 )
            "#,
            self.name,
            self.description,
            self.secret_key,
            i32::try_from(self.olvid_discussion_id).map_err(|err| sqlx::Error::Encode(Box::new(err)))?,
            self.olvid_identity_key,
            self.created_at
        )
        .execute(&mut **transaction)
        .await?;

        Ok(self.into())
    }

    pub async fn find_by_secret_key(
        transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        secret_key: Uuid,
    ) -> Result<Option<WebhookEntity>, InfrastructureError> {
        let webhook: Option<Webhook> = sqlx::query_as(
            r#"
                SELECT id, name, description, olvid_discussion_id, secret_key, olvid_identity_key, created_at
                FROM webhooks
                WHERE secret_key = $1
            "#
        )
        .bind(secret_key)
        .fetch_optional(&mut **transaction)
        .await?;

        Ok(webhook.map(|w| w.into()))
    }

    pub async fn find_all(
        transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    ) -> Result<Vec<WebhookEntity>, InfrastructureError> {
        let webhooks: Vec<Webhook> = sqlx::query_as(
            r#"
            SELECT id, name, description, olvid_discussion_id, secret_key, olvid_identity_key, created_at
            FROM webhooks
            "#
        )
        .fetch_all(&mut **transaction)
        .await?;

        Ok(webhooks.into_iter().map(|webhook| webhook.into()).collect())
    }
}
