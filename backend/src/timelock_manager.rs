use crate::error::UpgradeError;
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Timelock entry
#[derive(Debug, Clone)]
struct TimelockEntry {
    proposal_id: String,
    timelock_until: DateTime<Utc>,
    is_active: bool,
    created_at: DateTime<Utc>,
}

/// Manager for monitoring and enforcing timelocks
pub struct TimelockManager {
    timelocks: Arc<Mutex<HashMap<String, TimelockEntry>>>,
}

impl TimelockManager {
    pub fn new() -> Self {
        Self {
            timelocks: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Register a new timelock
    pub async fn register_timelock(
        &self,
        proposal_id: String,
        timelock_duration_hours: i64,
    ) -> Result<DateTime<Utc>, UpgradeError> {
        let timelock_until = Utc::now() + chrono::Duration::hours(timelock_duration_hours);

        let entry = TimelockEntry {
            proposal_id: proposal_id.clone(),
            timelock_until,
            is_active: true,
            created_at: Utc::now(),
        };

        let mut timelocks = self.timelocks.lock().await;
        timelocks.insert(proposal_id.clone(), entry);
        drop(timelocks);

        tracing::info!(
            "Timelock registered for proposal {}. Expires at: {}",
            proposal_id,
            timelock_until
        );

        Ok(timelock_until)
    }

    /// Check if a timelock has expired
    pub async fn check_timelock(&self, proposal_id: &str) -> Result<bool, UpgradeError> {
        let timelocks = self.timelocks.lock().await;
        let entry = timelocks
            .get(proposal_id)
            .ok_or_else(|| UpgradeError::InvalidState(format!("Timelock not found for proposal {}", proposal_id)))?;

        let now = Utc::now();
        let expired = now >= entry.timelock_until && entry.is_active;

        Ok(expired)
    }

    /// Get timelock expiration time
    pub async fn get_timelock_until(
        &self,
        proposal_id: &str,
    ) -> Result<DateTime<Utc>, UpgradeError> {
        let timelocks = self.timelocks.lock().await;
        let entry = timelocks
            .get(proposal_id)
            .ok_or_else(|| UpgradeError::InvalidState(format!("Timelock not found for proposal {}", proposal_id)))?;

        Ok(entry.timelock_until)
    }

    /// Verify that execution is allowed (timelock has expired)
    pub async fn verify_execution_allowed(
        &self,
        proposal_id: &str,
    ) -> Result<(), UpgradeError> {
        let timelocks = self.timelocks.lock().await;
        let entry = timelocks
            .get(proposal_id)
            .ok_or_else(|| UpgradeError::InvalidState(format!("Timelock not found for proposal {}", proposal_id)))?;

        if !entry.is_active {
            return Err(UpgradeError::InvalidState(
                "Timelock is not active".to_string(),
            ));
        }

        let now = Utc::now();
        if now < entry.timelock_until {
            return Err(UpgradeError::TimelockNotExpired(entry.timelock_until));
        }

        Ok(())
    }

    /// Monitor active timelocks and return those that have expired
    pub async fn monitor_active_timelocks(&self) -> Result<Vec<String>, UpgradeError> {
        let mut timelocks = self.timelocks.lock().await;
        let now = Utc::now();
        let mut expired = Vec::new();

        for (proposal_id, entry) in timelocks.iter_mut() {
            if entry.is_active && now >= entry.timelock_until {
                expired.push(proposal_id.clone());
                entry.is_active = false; // Mark as processed
            }
        }

        if !expired.is_empty() {
            tracing::info!("Found {} expired timelocks", expired.len());
        }

        Ok(expired)
    }

    /// Deactivate a timelock (e.g., if proposal is cancelled)
    pub async fn deactivate_timelock(&self, proposal_id: &str) -> Result<(), UpgradeError> {
        let mut timelocks = self.timelocks.lock().await;
        if let Some(entry) = timelocks.get_mut(proposal_id) {
            entry.is_active = false;
            tracing::info!("Timelock deactivated for proposal {}", proposal_id);
        }

        Ok(())
    }

    /// Get all active timelocks
    pub async fn get_active_timelocks(&self) -> Vec<(String, DateTime<Utc>)> {
        let timelocks = self.timelocks.lock().await;
        timelocks
            .iter()
            .filter(|(_, entry)| entry.is_active)
            .map(|(proposal_id, entry)| (proposal_id.clone(), entry.timelock_until))
            .collect()
    }
}

impl Default for TimelockManager {
    fn default() -> Self {
        Self::new()
    }
}

