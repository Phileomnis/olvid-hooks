use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{post},
};
use hyper::HeaderMap;
use serde::{Deserialize, Serialize};
use serde_json::json;
use thiserror::Error;
use tracing::debug;
use uuid::Uuid;

use crate::{AppState, application, config::AppConfig, domain::entities::webhook::WebhookEntity};

pub fn hooks_v1_router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", post(post_webhook))
        .route("/{key}", post(post_webhook_key))
}

#[derive(Error, Debug)]
enum WebhookError {
    #[error("{0}")]
    NotFound(String),
    #[error("Internal Server Error")]
    Technical,
    #[error("Auth failed")]
    Auth,
    #[error("Please provide: {0}")]
    DataMissing(String),
}

impl IntoResponse for WebhookError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            WebhookError::NotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            WebhookError::Technical => (StatusCode::INTERNAL_SERVER_ERROR, self.to_string()),
            WebhookError::Auth => (StatusCode::FORBIDDEN, self.to_string()),
            WebhookError::DataMissing(_) => (StatusCode::BAD_REQUEST, self.to_string()),
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}

impl From<application::webhooks::WebhookError> for WebhookError {
    fn from(value: application::webhooks::WebhookError) -> Self {
        match value {
            application::webhooks::WebhookError::NotFound
            | application::webhooks::WebhookError::IdentityNotExists
            | application::webhooks::WebhookError::DiscussionNotExists => {
                Self::NotFound(value.to_string())
            }
            application::webhooks::WebhookError::Technical(_) => Self::Technical,
        }
    }
}

#[derive(Debug, Serialize)]
struct Webhook {
    name: String,
    description: Option<String>,
    discussion_id: u64,
    endpoint_path: String,
}

impl From<WebhookEntity> for Webhook {
    fn from(val: WebhookEntity) -> Self {
        Webhook {
            name: val.name,
            discussion_id: val.discussion_id,
            description: val.description,
            endpoint_path: format!("/hooks/v1/{}", val.secret_key),
        }
    }
}

#[derive(Debug, Deserialize)]
struct CreateWebhookInput {
    name: String,
    description: Option<String>,
    olvid_discussion_id: u64,
    olvid_identity_key: Uuid,
}

async fn post_webhook(
    State(state): State<Arc<AppState>>,
    Json(input): Json<CreateWebhookInput>,
) -> Result<impl IntoResponse, WebhookError> {
    let webhook_entity = application::webhooks::create_webhook(
        &state.pg_pool,
        &mut state.olvid_daemon_client.clone(),
        input.name,
        input.description,
        input.olvid_discussion_id,
        input.olvid_identity_key,
    )
    .await?;

    Ok((StatusCode::CREATED, Json::<Webhook>(webhook_entity.into())))
}

async fn post_webhook_key(
    State(state): State<Arc<AppState>>,
    Path(key): Path<Uuid>,
    headers: HeaderMap,
    body: String,
) -> Result<impl IntoResponse, WebhookError> {
    verify_signature_if_needed(&state.app_config, headers, body.clone()).await?;

    application::webhooks::trigger_webhook(
        &state.pg_pool,
        &mut state.olvid_daemon_client.clone(),
        key,
        body,
    )
    .await?;

    Ok(StatusCode::CREATED)
}

async fn verify_signature_if_needed(
    app_config: &AppConfig,
    headers: HeaderMap,
    body: String,
) -> Result<(), WebhookError> {
    if let Some(signature_http_header) = &app_config.signature_http_header {
        debug!("Verifying signature of incoming webhook...");

        let mut message_to_verify = body.clone();

        let mut timestamp: Option<u64> = None;
        if let Some(timestamp_header) = &app_config.timestamp_http_header {
            unimplemented!("Timestamp check not implemented yed");
            
            timestamp = headers
                .get(timestamp_header)
                .map(|header| u64::from_be_bytes(header.as_bytes().try_into().unwrap()));

            message_to_verify = format!("{}:{}", timestamp.unwrap(), message_to_verify);
        }

        let signature = headers
            .get(signature_http_header)
            .ok_or(WebhookError::DataMissing("SIGNATURE HEADER".to_string()))?;

        application::auth::verify_incoming_webhook(
            application::auth::HmacSecretKey(
                app_config
                    .hmac_secret_key
                    .clone()
                    .ok_or(WebhookError::Auth)?
                    .as_bytes()
                    .to_vec(),
            ),
            timestamp,
            application::auth::WebhookSignature(hex::decode(signature.to_str().unwrap()).unwrap()),
            message_to_verify.as_bytes(),
        )
        .await
        .map_err(|_| WebhookError::Auth)?
    }

    Ok(())
}
