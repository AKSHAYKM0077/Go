use crate::error::UpgradeError;
use solana_sdk::pubkey::Pubkey;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio::time::{Duration, Instant};

// Callback type for rollback execution
pub type RollbackCallback = Arc<
    dyn Fn(Pubkey, Pubkey, String) -> std::pin::Pin<
            Box<dyn std::future::Future<Output = Result<(), UpgradeError>> + Send>,
        > + Send
        + Sync,
>;

/// Failure detection criteria
#[derive(Debug, Clone)]
pub struct FailureCriteria {
    pub max_failed_transactions: usize,
    pub max_error_rate: f64, // 0.0 to 1.0
    pub monitoring_window_seconds: u64,
}

impl Default for FailureCriteria {
    fn default() -> Self {
        Self {
            max_failed_transactions: 10,
            max_error_rate: 0.1, // 10% error rate
            monitoring_window_seconds: 300, // 5 minutes
        }
    }
}

/// Transaction result
#[derive(Debug, Clone)]
enum TransactionResult {
    Success,
    Failure(String),
}

/// Failure tracking entry
#[derive(Debug, Clone)]
struct FailureEntry {
    timestamp: Instant,
    result: TransactionResult,
}

/// Handler for detecting upgrade failures and triggering rollbacks
pub struct RollbackHandler {
    rollback_callback: RollbackCallback,
    failure_history: Arc<Mutex<Vec<FailureEntry>>>,
    criteria: FailureCriteria,
    is_monitoring: Arc<Mutex<bool>>,
}

impl RollbackHandler {
    pub fn new(rollback_callback: RollbackCallback) -> Self {
        Self {
            rollback_callback,
            failure_history: Arc::new(Mutex::new(Vec::new())),
            criteria: FailureCriteria::default(),
            is_monitoring: Arc::new(Mutex::new(false)),
        }
    }

    pub fn with_criteria(mut self, criteria: FailureCriteria) -> Self {
        self.criteria = criteria;
        self
    }

    /// Start monitoring for failures
    pub async fn start_monitoring(&self) -> Result<(), UpgradeError> {
        let mut is_monitoring = self.is_monitoring.lock().await;
        if *is_monitoring {
            return Ok(());
        }

        *is_monitoring = true;
        drop(is_monitoring);

        tracing::info!("Starting failure monitoring");

        // Spawn monitoring task
        let rollback_callback = self.rollback_callback.clone();
        let failure_history = Arc::clone(&self.failure_history);
        let criteria = self.criteria.clone();
        let is_monitoring = Arc::clone(&self.is_monitoring);
        
        tokio::spawn(async move {
            let handler = Self {
                rollback_callback,
                failure_history,
                criteria,
                is_monitoring,
            };
            handler.monitor_loop().await;
        });

        Ok(())
    }

    /// Stop monitoring
    pub async fn stop_monitoring(&self) {
        let mut is_monitoring = self.is_monitoring.lock().await;
        *is_monitoring = false;
        tracing::info!("Stopped failure monitoring");
    }

    /// Record a transaction result
    pub async fn record_transaction_result(
        &self,
        success: bool,
        error: Option<String>,
    ) -> Result<(), UpgradeError> {
        let mut history = self.failure_history.lock().await;

        let result = if success {
            TransactionResult::Success
        } else {
            TransactionResult::Failure(error.unwrap_or_else(|| "Unknown error".to_string()))
        };

        history.push(FailureEntry {
            timestamp: Instant::now(),
            result,
        });

        // Clean old entries
        let cutoff = Instant::now()
            - Duration::from_secs(self.criteria.monitoring_window_seconds);
        history.retain(|entry| entry.timestamp > cutoff);

        // Check if rollback is needed
        if self.should_trigger_rollback(&history).await {
            drop(history);
            tracing::error!("Failure threshold exceeded. Triggering rollback check...");
            // Note: Actual rollback would be triggered by monitor_loop
        }

        Ok(())
    }

    /// Check if rollback should be triggered
    async fn should_trigger_rollback(
        &self,
        history: &[FailureEntry],
    ) -> bool {
        if history.is_empty() {
            return false;
        }

        let failures: Vec<_> = history
            .iter()
            .filter(|e| matches!(e.result, TransactionResult::Failure(_)))
            .collect();

        // Check failure count
        if failures.len() > self.criteria.max_failed_transactions {
            tracing::warn!(
                "Failure count exceeded: {} > {}",
                failures.len(),
                self.criteria.max_failed_transactions
            );
            return true;
        }

        // Check error rate
        let error_rate = failures.len() as f64 / history.len() as f64;
        if error_rate > self.criteria.max_error_rate {
            tracing::warn!(
                "Error rate exceeded: {:.2}% > {:.2}%",
                error_rate * 100.0,
                self.criteria.max_error_rate * 100.0
            );
            return true;
        }

        false
    }

    /// Monitor loop (runs in background)
    async fn monitor_loop(self) {
        let mut interval = tokio::time::interval(Duration::from_secs(30));

        loop {
            interval.tick().await;

            let is_monitoring = self.is_monitoring.lock().await;
            if !*is_monitoring {
                break;
            }
            drop(is_monitoring);

            let history = self.failure_history.lock().await;
            let should_rollback = self.should_trigger_rollback(&history).await;
            drop(history);

            if should_rollback {
                tracing::error!("Detected critical failures. Rollback should be triggered.");
                // Note: Actual rollback would be triggered via trigger_rollback method
                // which requires program_id and old_program_id to be known
            }
        }
    }

    /// Trigger rollback for a program
    pub async fn trigger_rollback(
        &self,
        program_id: Pubkey,
        old_program_id: Pubkey,
        reason: String,
    ) -> Result<(), UpgradeError> {
        tracing::error!(
            "Triggering rollback for program {} to {}",
            program_id,
            old_program_id
        );
        tracing::error!("Reason: {}", reason);

        // Call the rollback callback
        (self.rollback_callback)(program_id, old_program_id, reason).await?;

        // Clear failure history after rollback
        let mut history = self.failure_history.lock().await;
        history.clear();

        tracing::info!("Rollback completed. Failure history cleared.");

        Ok(())
    }

    /// Detect upgrade failure based on program behavior
    pub async fn detect_upgrade_failure(
        &self,
        program_id: Pubkey,
    ) -> Result<bool, UpgradeError> {
        // In production, this would:
        // 1. Monitor program metrics (TPS, error rates, etc.)
        // 2. Check for critical errors in logs
        // 3. Verify program functionality
        // 4. Check user reports/alerts

        // Mock implementation
        let history = self.failure_history.lock().await;
        let has_failures = history
            .iter()
            .any(|e| matches!(e.result, TransactionResult::Failure(_)));
        drop(history);

        Ok(has_failures)
    }

}

