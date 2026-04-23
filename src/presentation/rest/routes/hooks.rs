use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use hyper::HeaderMap;
use serde::{Deserialize, Serialize};
use serde_json::json;
use thiserror::Error;
use tracing::debug;
use utoipa::{OpenApi, ToSchema};
use utoipa_axum::{router::OpenApiRouter, routes};
use uuid::Uuid;

use crate::{AppState, application, config::AppConfig, domain::entities::webhook::WebhookEntity};

const HOOKS_TAG: &str = "hooks";

pub fn hooks_v1_router() -> OpenApiRouter<Arc<AppState>> {
    #[derive(OpenApi)]
    #[openapi(
        tags(
            (name = HOOKS_TAG, description = "Webhooks management API")
        )
    )]
    struct ApiDoc;

    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(post_webhook, get_webhooks))
        .routes(routes!(post_webhook_key))
}

#[derive(Error, Debug, ToSchema)]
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

#[derive(Debug, Serialize, ToSchema)]
struct Webhook {
    id: u64,
    name: String,
    description: Option<String>,
    olvid_discussion_id: u64,
}

impl From<WebhookEntity> for Webhook {
    fn from(val: WebhookEntity) -> Self {
        Webhook {
            id: val.id,
            name: val.name,
            description: val.description,
            olvid_discussion_id: val.discussion_id,
        }
    }
}

#[utoipa::path(
        get,
        path = "",
        tag = HOOKS_TAG,
        responses(
            (status = OK, description = "List all webhooks successfully", body = [Vec<Webhook>])
        ),
        description = "Get all webhooks"
    )]
async fn get_webhooks(
    State(state): State<Arc<AppState>>,
) -> Result<impl IntoResponse, WebhookError> {
    let webhook_entities = application::webhooks::get_webhooks(&state.pg_pool).await?;

    Ok((
        StatusCode::OK,
        Json::<Vec<Webhook>>(
            webhook_entities
                .into_iter()
                .map(|webhook_entity| webhook_entity.into())
                .collect(),
        ),
    ))
}

#[derive(Debug, Serialize, ToSchema)]
struct CreatedWebhook {
    name: String,
    description: Option<String>,
    discussion_id: u64,
    endpoint_path: String,
}

impl From<WebhookEntity> for CreatedWebhook {
    fn from(val: WebhookEntity) -> Self {
        CreatedWebhook {
            name: val.name,
            discussion_id: val.discussion_id,
            description: val.description,
            endpoint_path: format!("/hooks/v1/{}", val.secret_key),
        }
    }
}

#[derive(Debug, Deserialize, ToSchema)]
struct CreateWebhookInput {
    name: String,
    description: Option<String>,
    olvid_discussion_id: u64,
    olvid_identity_key: Uuid,
}

#[utoipa::path(
    post,
    path = "",
    tag = HOOKS_TAG,
    request_body(content = CreateWebhookInput, description = "Webhook to create", content_type = "application/json"),
    responses(
        (status = CREATED, description = "Webhook created successfully", body = CreatedWebhook),
        (status = NOT_FOUND, description = "Olvid Identity associated to provided olvid_identity_key or Olvid discussion associated to provided olvid_discussion_id not found", body = WebhookError),
    ),
    description = "Create new webhook"
)]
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

    Ok((
        StatusCode::CREATED,
        Json::<CreatedWebhook>(webhook_entity.into()),
    ))
}

#[utoipa::path(
    post,
    path = "/{key}",
    tag = HOOKS_TAG,
    responses(
        (status = CREATED, description = "Olvid message successfully sent"),
        (status = NOT_FOUND, description = "Webhook associated to the provided key not found", body = WebhookError),
        (status = FORBIDDEN, description = "Could not validate request, check provided headers", body = WebhookError),
    ),
    params(
        ("key" = Uuid, Path, description = "Webhook key obtained after webhook creation"),
    ),
    description = "Trigger webhook - Will send an Olvid message with the bot identity to the webhook discussion"
)]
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

        let message_to_verify = body.clone();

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
            application::auth::WebhookSignature(hex::decode(signature.to_str().unwrap()).unwrap()),
            message_to_verify.as_bytes(),
        )
        .await
        .map_err(|_| WebhookError::Auth)?
    }

    Ok(())
}
