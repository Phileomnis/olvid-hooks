use thiserror::Error;

pub mod olvid_daemon;
pub mod postgres;

#[derive(Error, Debug)]
pub enum InfrastructureError {
    #[error("Failed to query underlying database")]
    Database(#[from] sqlx::Error),
    #[error("Failed to reach Olvid Daemon through grpc")]
    OlvidDaemon(#[from] tonic::Status),
}
