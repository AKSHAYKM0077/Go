use crate::error::UpgradeError;
use axum::{
    extract::{Path, State, WebSocketUpgrade},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
use std::sync::Arc;
use tokio::sync::broadcast;

/// Application state shared across routes
#[derive(Clone)]
pub struct AppState {
    // In production, these would be the actual managers
    // For now, we'll use mock implementations
    pub notification_tx: broadcast::Sender<NotificationMessage>,
}

/// Notification message types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum NotificationMessage {
    #[serde(rename = "proposal_created")]
    ProposalCreated {
        proposal_id: String,
        proposer: String,
        program: String,
        timelock_until: i64,
    },
    #[serde(rename = "approval_received")]
    ApprovalReceived {
        proposal_id: String,
        approver: String,
        total_approvals: usize,
        threshold: u8,
    },
    #[serde(rename = "timelock_countdown")]
    TimelockCountdown {
        proposal_id: String,
        seconds_remaining: i64,
    },
    #[serde(rename = "upgrade_executed")]
    UpgradeExecuted {
        proposal_id: String,
        program: String,
        transaction_signature: String,
    },
}

/// Request/Response types

#[derive(Debug, Deserialize)]
pub struct ProposeUpgradeRequest {
    pub program_id: String,
    pub new_buffer: String,
    pub description: String,
}

#[derive(Debug, Serialize)]
pub struct ProposeUpgradeResponse {
    pub proposal_id: String,
    pub timelock_until: i64,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ApproveUpgradeResponse {
    pub proposal_id: String,
    pub approved: bool,
    pub total_approvals: usize,
    pub threshold: u8,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ExecuteUpgradeResponse {
    pub proposal_id: String,
    pub transaction_signature: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct CancelUpgradeResponse {
    pub proposal_id: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct ProposalStatus {
    pub proposal_id: String,
    pub proposer: String,
    pub program: String,
    pub new_buffer: String,
    pub description: String,
    pub status: String,
    pub proposed_at: i64,
    pub timelock_until: i64,
    pub approvals: Vec<String>,
    pub approval_threshold: u8,
    pub executed_at: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct ProposalListResponse {
    pub proposals: Vec<ProposalStatus>,
}

#[derive(Debug, Deserialize)]
pub struct StartMigrationRequest {
    pub accounts: Vec<String>,
    pub old_version: u32,
    pub new_version: u32,
}

#[derive(Debug, Serialize)]
pub struct StartMigrationResponse {
    pub batch_id: String,
    pub total_accounts: usize,
    pub batches_created: usize,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct MigrationProgressResponse {
    pub completion_percentage: f64,
    pub total_accounts: usize,
    pub completed: usize,
    pub pending: usize,
    pub failed: usize,
}

/// API Error response
#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
    message: String,
}

impl IntoResponse for UpgradeError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            UpgradeError::TimelockNotExpired(_) => {
                (StatusCode::BAD_REQUEST, "Timelock has not expired".to_string())
            }
            UpgradeError::InvalidState(msg) => (StatusCode::BAD_REQUEST, msg),
            UpgradeError::MultisigError(msg) => (StatusCode::BAD_REQUEST, msg),
            UpgradeError::VerificationFailed(msg) => (StatusCode::BAD_REQUEST, msg),
            _ => (
                StatusCode::INTERNAL_SERVER_ERROR,
                format!("Internal server error: {}", self),
            ),
        };

        let body = Json(ErrorResponse {
            error: status.to_string(),
            message: error_message,
        });

        (status, body).into_response()
    }
}

/// POST /upgrade/propose
async fn propose_upgrade(
    State(_state): State<AppState>,
    Json(request): Json<ProposeUpgradeRequest>,
) -> Result<Json<ProposeUpgradeResponse>, UpgradeError> {
    tracing::info!("Propose upgrade request: {:?}", request);

    // Parse pubkeys
    let program_id = Pubkey::from_str(&request.program_id)
        .map_err(|e| UpgradeError::InvalidState(format!("Invalid program_id: {}", e)))?;
    let new_buffer = Pubkey::from_str(&request.new_buffer)
        .map_err(|e| UpgradeError::InvalidState(format!("Invalid new_buffer: {}", e)))?;

    // Mock proposal creation
    let proposal_id = solana_sdk::signature::Signature::new_unique();
    let timelock_until = chrono::Utc::now() + chrono::Duration::hours(48);

    // Send notification
    let _ = _state.notification_tx.send(NotificationMessage::ProposalCreated {
        proposal_id: proposal_id.to_string(),
        proposer: "mock_proposer".to_string(),
        program: program_id.to_string(),
        timelock_until: timelock_until.timestamp(),
    });

    Ok(Json(ProposeUpgradeResponse {
        proposal_id: proposal_id.to_string(),
        timelock_until: timelock_until.timestamp(),
        message: "Upgrade proposal created successfully".to_string(),
    }))
}

/// POST /upgrade/:id/approve
async fn approve_upgrade(
    State(_state): State<AppState>,
    Path(proposal_id): Path<String>,
) -> Result<Json<ApproveUpgradeResponse>, UpgradeError> {
    tracing::info!("Approve upgrade request for proposal: {}", proposal_id);

    // Mock approval
    let total_approvals = 3;
    let threshold = 5;

    // Send notification
    let _ = _state.notification_tx.send(NotificationMessage::ApprovalReceived {
        proposal_id: proposal_id.clone(),
        approver: "mock_approver".to_string(),
        total_approvals,
        threshold,
    });

    Ok(Json(ApproveUpgradeResponse {
        proposal_id,
        approved: true,
        total_approvals,
        threshold,
        message: "Upgrade approved successfully".to_string(),
    }))
}

/// POST /upgrade/:id/execute
async fn execute_upgrade(
    State(_state): State<AppState>,
    Path(proposal_id): Path<String>,
) -> Result<Json<ExecuteUpgradeResponse>, UpgradeError> {
    tracing::info!("Execute upgrade request for proposal: {}", proposal_id);

    // Mock execution
    let transaction_signature = solana_sdk::signature::Signature::new_unique();

    // Send notification
    let _ = _state.notification_tx.send(NotificationMessage::UpgradeExecuted {
        proposal_id: proposal_id.clone(),
        program: "mock_program".to_string(),
        transaction_signature: transaction_signature.to_string(),
    });

    Ok(Json(ExecuteUpgradeResponse {
        proposal_id,
        transaction_signature: transaction_signature.to_string(),
        message: "Upgrade executed successfully".to_string(),
    }))
}

/// POST /upgrade/:id/cancel
async fn cancel_upgrade(
    State(_state): State<AppState>,
    Path(proposal_id): Path<String>,
) -> Result<Json<CancelUpgradeResponse>, UpgradeError> {
    tracing::info!("Cancel upgrade request for proposal: {}", proposal_id);

    Ok(Json(CancelUpgradeResponse {
        proposal_id,
        message: "Upgrade proposal cancelled successfully".to_string(),
    }))
}

/// GET /upgrade/proposals
async fn get_proposals(
    State(_state): State<AppState>,
) -> Result<Json<ProposalListResponse>, UpgradeError> {
    tracing::info!("Get proposals request");

    // Mock proposals list
    let proposals = vec![
        ProposalStatus {
            proposal_id: "mock_proposal_1".to_string(),
            proposer: "mock_proposer_1".to_string(),
            program: "mock_program_1".to_string(),
            new_buffer: "mock_buffer_1".to_string(),
            description: "Test upgrade proposal 1".to_string(),
            status: "Proposed".to_string(),
            proposed_at: chrono::Utc::now().timestamp(),
            timelock_until: (chrono::Utc::now() + chrono::Duration::hours(48)).timestamp(),
            approvals: vec!["approver1".to_string(), "approver2".to_string()],
            approval_threshold: 5,
            executed_at: None,
        },
        ProposalStatus {
            proposal_id: "mock_proposal_2".to_string(),
            proposer: "mock_proposer_2".to_string(),
            program: "mock_program_2".to_string(),
            new_buffer: "mock_buffer_2".to_string(),
            description: "Test upgrade proposal 2".to_string(),
            status: "TimelockActive".to_string(),
            proposed_at: chrono::Utc::now().timestamp() - 3600,
            timelock_until: (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp(),
            approvals: vec![
                "approver1".to_string(),
                "approver2".to_string(),
                "approver3".to_string(),
                "approver4".to_string(),
                "approver5".to_string(),
            ],
            approval_threshold: 5,
            executed_at: None,
        },
    ];

    Ok(Json(ProposalListResponse { proposals }))
}

/// GET /upgrade/:id/status
async fn get_proposal_status(
    State(_state): State<AppState>,
    Path(proposal_id): Path<String>,
) -> Result<Json<ProposalStatus>, UpgradeError> {
    tracing::info!("Get proposal status for: {}", proposal_id);

    // Mock proposal status
    let proposal = ProposalStatus {
        proposal_id: proposal_id.clone(),
        proposer: "mock_proposer".to_string(),
        program: "mock_program".to_string(),
        new_buffer: "mock_buffer".to_string(),
        description: "Test upgrade proposal".to_string(),
        status: "TimelockActive".to_string(),
        proposed_at: chrono::Utc::now().timestamp() - 3600,
        timelock_until: (chrono::Utc::now() + chrono::Duration::hours(1)).timestamp(),
        approvals: vec![
            "approver1".to_string(),
            "approver2".to_string(),
            "approver3".to_string(),
        ],
        approval_threshold: 5,
        executed_at: None,
    };

    Ok(Json(proposal))
}

/// POST /migration/start
async fn start_migration(
    State(_state): State<AppState>,
    Json(request): Json<StartMigrationRequest>,
) -> Result<Json<StartMigrationResponse>, UpgradeError> {
    tracing::info!("Start migration request: {} accounts", request.accounts.len());

    // Parse account addresses
    let accounts: Result<Vec<Pubkey>, _> = request
        .accounts
        .iter()
        .map(|addr| Pubkey::from_str(addr))
        .collect();

    let accounts = accounts
        .map_err(|e| UpgradeError::InvalidState(format!("Invalid account address: {}", e)))?;

    // Mock batch creation
    let batch_size = 10;
    let batches_created = (accounts.len() + batch_size - 1) / batch_size;
    let batch_id = format!("batch-{}", chrono::Utc::now().timestamp());

    Ok(Json(StartMigrationResponse {
        batch_id,
        total_accounts: accounts.len(),
        batches_created,
        message: format!(
            "Migration started for {} accounts in {} batches",
            accounts.len(),
            batches_created
        ),
    }))
}

/// GET /migration/progress
async fn get_migration_progress(
    State(_state): State<AppState>,
) -> Result<Json<MigrationProgressResponse>, UpgradeError> {
    tracing::info!("Get migration progress request");

    // Mock progress
    Ok(Json(MigrationProgressResponse {
        completion_percentage: 65.5,
        total_accounts: 1000,
        completed: 655,
        pending: 300,
        failed: 45,
    }))
}

/// WebSocket handler for notifications
async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<AppState>,
) -> Response {
    ws.on_upgrade(|socket| handle_socket(socket, state))
}

/// Handle WebSocket connection
async fn handle_socket(socket: axum::extract::ws::WebSocket, state: AppState) {
    use axum::extract::ws::Message;

    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.notification_tx.subscribe();

    // Spawn task to send notifications to client
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            let json = serde_json::to_string(&msg).unwrap();
            if sender.send(Message::Text(json)).await.is_err() {
                break;
            }
        }
    });

    // Spawn task to receive messages from client (ping/pong, close, etc.)
    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(msg)) = receiver.next().await {
            if let Message::Close(_) = msg {
                break;
            }
        }
    });

    // Wait for either task to complete
    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(),
        _ = (&mut recv_task) => send_task.abort(),
    };

    tracing::info!("WebSocket connection closed");
}

/// Create the API router
pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/upgrade/propose", post(propose_upgrade))
        .route("/upgrade/:id/approve", post(approve_upgrade))
        .route("/upgrade/:id/execute", post(execute_upgrade))
        .route("/upgrade/:id/cancel", post(cancel_upgrade))
        .route("/upgrade/proposals", get(get_proposals))
        .route("/upgrade/:id/status", get(get_proposal_status))
        .route("/migration/start", post(start_migration))
        .route("/migration/progress", get(get_migration_progress))
        .route("/ws", get(websocket_handler))
        .with_state(state)
}

