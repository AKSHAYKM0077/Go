use thiserror::Error;

#[derive(Error, Debug)]
pub enum UpgradeError {
    #[error("Multisig error: {0}")]
    MultisigError(String),

    #[error("Program client error: {0}")]
    ProgramClientError(String),

    #[error("Notification error: {0}")]
    NotificationError(String),

    #[error("Timelock not expired: timelock ends at {0:?}")]
    TimelockNotExpired(chrono::DateTime<chrono::Utc>),

    #[error("Upgrade verification failed: {0}")]
    VerificationFailed(String),

    #[error("Rollback error: {0}")]
    RollbackError(String),

    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),

    #[error("Solana client error: {0}")]
    SolanaError(String),

    #[error("Invalid state: {0}")]
    InvalidState(String),
}

