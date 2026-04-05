use tonic::{metadata::MetadataValue, transport::Channel};
use tracing::debug;
use uuid::Uuid;

use crate::infrastructure::{
    InfrastructureError,
    olvid_daemon::olvid::daemon::{
        command::v1::{DiscussionGetRequest, IdentityGetRequest, MessageSendRequest},
        services::v1::{
            discussion_command_service_client::DiscussionCommandServiceClient,
            identity_command_service_client::IdentityCommandServiceClient,
            message_command_service_client::MessageCommandServiceClient,
        },
    },
};

pub mod olvid {
    pub mod daemon {
        pub mod command {
            pub mod v1 {
                tonic::include_proto!("olvid.daemon.command.v1");
            }
        }
        pub mod datatypes {
            pub mod v1 {
                tonic::include_proto!("olvid.daemon.datatypes.v1");
            }
        }
        pub mod services {
            pub mod v1 {
                tonic::include_proto!("olvid.daemon.services.v1");
            }
        }
    }
}

#[derive(Clone)]
pub struct OlvidDaemonClient {
    gprc_message_client: MessageCommandServiceClient<Channel>,
    grpc_identity_client: IdentityCommandServiceClient<Channel>,
    grprc_discussion_client: DiscussionCommandServiceClient<Channel>,
}

impl OlvidDaemonClient {
    const GRPC_DAEMON_KEY_HEADER: &str = "daemon-client-key";

    pub async fn init(daemon_url: &str) -> Result<Self, tonic::transport::Error> {
        let message_client: MessageCommandServiceClient<Channel> =
            MessageCommandServiceClient::connect(daemon_url.to_string()).await?;
        let identity_client = IdentityCommandServiceClient::connect(daemon_url.to_string()).await?;
        let discussion_client =
            DiscussionCommandServiceClient::connect(daemon_url.to_string()).await?;

        Ok(Self {
            gprc_message_client: message_client,
            grpc_identity_client: identity_client,
            grprc_discussion_client: discussion_client,
        })
    }

    pub async fn send_message(
        &mut self,
        client_key: Uuid,
        discussion_id: u64,
        content: String,
    ) -> Result<(), InfrastructureError> {
        debug!("Sending message to olvid daemon...");

        let mut request = tonic::Request::new(MessageSendRequest {
            discussion_id,
            body: content,
            reply_id: None,
            ephemerality: None,
            disable_link_preview: None,
        });

        request = Self::append_client_key_to_request(request, client_key);

        let _ = self.gprc_message_client.message_send(request).await?;

        debug!("Sent message to olvid daemon");

        Ok(())
    }

    pub async fn identity_exists(&mut self, client_key: Uuid) -> Result<bool, InfrastructureError> {
        let mut request = tonic::Request::new(IdentityGetRequest {});
        request = Self::append_client_key_to_request(request, client_key);

        let response = self.grpc_identity_client.identity_get(request).await?;
        let identity = response.into_inner().identity;

        Ok(identity.is_some_and(|id| id.id != 0))
    }

    pub async fn discussion_exists(
        &mut self,
        client_key: Uuid,
        discussion_id: u64,
    ) -> Result<bool, InfrastructureError> {
        let mut request = tonic::Request::new(DiscussionGetRequest { discussion_id });
        request = Self::append_client_key_to_request(request, client_key);

        let response = self.grprc_discussion_client.discussion_get(request).await?;
        let discussion = response.into_inner().discussion;

        Ok(discussion.is_some_and(|discussion| discussion.id != 0))
    }

    fn append_client_key_to_request<T>(
        mut request: tonic::Request<T>,
        client_key: Uuid,
    ) -> tonic::Request<T> {
        let header_value: MetadataValue<_> = client_key.to_string().parse().unwrap();

        request
            .metadata_mut()
            .insert(Self::GRPC_DAEMON_KEY_HEADER, header_value.clone());

        request
    }
}
