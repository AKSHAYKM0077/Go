mod api;
mod error;
mod migration_manager;
mod multisig;
mod multisig_coordinator;
mod notification;
mod program_builder;
mod program_client;
mod rollback_handler;
mod timelock_manager;
mod upgrade_manager;

use api::{create_router, AppState};
use axum::{
    routing::get,
    Router,
};
use std::net::SocketAddr;
use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Create notification channel for WebSocket
    let (notification_tx, _) = broadcast::channel::<api::NotificationMessage>(100);

    // Create application state
    let app_state = AppState { notification_tx };

    // Spawn background task to send timelock countdown notifications
    let countdown_tx = app_state.notification_tx.clone();
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(60));
        loop {
            interval.tick().await;
            // Mock timelock countdown - in production, this would check actual timelocks
            let _ = countdown_tx.send(api::NotificationMessage::TimelockCountdown {
                proposal_id: "mock_proposal".to_string(),
                seconds_remaining: 3600, // 1 hour
            });
        }
    });

    // Build the application router
    let api_router = create_router(app_state);
    let app = Router::new()
        .route("/health", get(health_check))
        .nest("/api", api_router);

    // Run the server
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    tracing::info!("Backend server listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> &'static str {
    "OK"
}

