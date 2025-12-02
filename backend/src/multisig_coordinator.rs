use crate::error::UpgradeError;
use solana_sdk::{
    pubkey::Pubkey,
    signature::Signature,
    transaction::Transaction,
};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Status of a multisig proposal
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProposalStatus {
    Pending,
    Approved,
    Rejected,
    Executed,
}

/// Multisig proposal tracking
#[derive(Debug, Clone)]
struct Proposal {
    proposal_id: Signature,
    multisig_address: Pubkey,
    transaction: Transaction,
    status: ProposalStatus,
    approvals: Vec<Pubkey>,
    rejections: Vec<Pubkey>,
    threshold: u8,
    created_at: chrono::DateTime<chrono::Utc>,
}

/// Mock coordinator for Squads Protocol integration
pub struct MultisigCoordinator {
    proposals: Arc<Mutex<HashMap<Signature, Proposal>>>,
    multisig_members: Arc<Mutex<HashMap<Pubkey, Vec<Pubkey>>>>, // multisig -> members
}

impl MultisigCoordinator {
    pub fn new() -> Self {
        Self {
            proposals: Arc::new(Mutex::new(HashMap::new())),
            multisig_members: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Register a multisig with its members
    pub async fn register_multisig(
        &self,
        multisig_address: Pubkey,
        members: Vec<Pubkey>,
        threshold: u8,
    ) -> Result<(), UpgradeError> {
        let mut multisig_members = self.multisig_members.lock().await;
        multisig_members.insert(multisig_address, members);
        
        tracing::info!(
            "Registered multisig {} with {} members (threshold: {})",
            multisig_address,
            multisig_members.get(&multisig_address).unwrap().len(),
            threshold
        );
        
        Ok(())
    }

    /// Request approval for a transaction from the multisig
    pub async fn request_approval(
        &self,
        multisig_address: Pubkey,
        transaction: Transaction,
        description: String,
    ) -> Result<Signature, UpgradeError> {
        tracing::info!(
            "Requesting approval from multisig {}: {}",
            multisig_address,
            description
        );

        // Get multisig members
        let multisig_members = self.multisig_members.lock().await;
        let members = multisig_members
            .get(&multisig_address)
            .ok_or_else(|| UpgradeError::MultisigError("Multisig not registered".to_string()))?
            .clone();
        drop(multisig_members);

        // Create proposal
        let proposal_id = Signature::new_unique();
        let proposal = Proposal {
            proposal_id,
            multisig_address,
            transaction,
            status: ProposalStatus::Pending,
            approvals: Vec::new(),
            rejections: Vec::new(),
            threshold: (members.len() / 2 + 1) as u8, // Simple majority threshold
            created_at: chrono::Utc::now(),
        };

        // Store proposal
        let mut proposals = self.proposals.lock().await;
        proposals.insert(proposal_id, proposal);
        drop(proposals);

        tracing::info!(
            "Proposal created. ID: {}, Threshold: {}",
            proposal_id,
            (members.len() / 2 + 1)
        );

        Ok(proposal_id)
    }

    /// Approve a proposal (mock - simulates a member approving)
    pub async fn approve_proposal(
        &self,
        proposal_id: Signature,
        approver: Pubkey,
    ) -> Result<bool, UpgradeError> {
        let mut proposals = self.proposals.lock().await;
        let proposal = proposals
            .get_mut(&proposal_id)
            .ok_or_else(|| UpgradeError::MultisigError("Proposal not found".to_string()))?;

        // Check if already approved or rejected
        if proposal.status == ProposalStatus::Approved
            || proposal.status == ProposalStatus::Rejected
        {
            return Ok(false);
        }

        // Check if already approved by this member
        if proposal.approvals.contains(&approver) {
            return Ok(false);
        }

        // Add approval
        proposal.approvals.push(approver);
        tracing::info!(
            "Proposal {} approved by {}. Approvals: {}/{}",
            proposal_id,
            approver,
            proposal.approvals.len(),
            proposal.threshold
        );

        // Check if threshold met
        if proposal.approvals.len() >= proposal.threshold as usize {
            proposal.status = ProposalStatus::Approved;
            tracing::info!("Proposal {} has reached approval threshold", proposal_id);
            drop(proposals);
            return Ok(true);
        }

        Ok(false)
    }

    /// Reject a proposal
    pub async fn reject_proposal(
        &self,
        proposal_id: Signature,
        rejector: Pubkey,
    ) -> Result<(), UpgradeError> {
        let mut proposals = self.proposals.lock().await;
        let proposal = proposals
            .get_mut(&proposal_id)
            .ok_or_else(|| UpgradeError::MultisigError("Proposal not found".to_string()))?;

        if proposal.status == ProposalStatus::Rejected
            || proposal.status == ProposalStatus::Executed
        {
            return Ok(());
        }

        proposal.rejections.push(rejector);
        proposal.status = ProposalStatus::Rejected;

        tracing::warn!(
            "Proposal {} rejected by {}",
            proposal_id,
            rejector
        );

        Ok(())
    }

    /// Track the status of a proposal
    pub async fn track_status(
        &self,
        proposal_id: Signature,
    ) -> Result<ProposalStatus, UpgradeError> {
        let proposals = self.proposals.lock().await;
        let proposal = proposals
            .get(&proposal_id)
            .ok_or_else(|| UpgradeError::MultisigError("Proposal not found".to_string()))?;

        Ok(proposal.status.clone())
    }

    /// Get proposal details
    pub async fn get_proposal_details(
        &self,
        proposal_id: Signature,
    ) -> Result<(ProposalStatus, Vec<Pubkey>, Vec<Pubkey>), UpgradeError> {
        let proposals = self.proposals.lock().await;
        let proposal = proposals
            .get(&proposal_id)
            .ok_or_else(|| UpgradeError::MultisigError("Proposal not found".to_string()))?;

        Ok((
            proposal.status.clone(),
            proposal.approvals.clone(),
            proposal.rejections.clone(),
        ))
    }

    /// Mark proposal as executed
    pub async fn mark_executed(&self, proposal_id: Signature) -> Result<(), UpgradeError> {
        let mut proposals = self.proposals.lock().await;
        let proposal = proposals
            .get_mut(&proposal_id)
            .ok_or_else(|| UpgradeError::MultisigError("Proposal not found".to_string()))?;

        proposal.status = ProposalStatus::Executed;
        tracing::info!("Proposal {} marked as executed", proposal_id);

        Ok(())
    }
}

impl Default for MultisigCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

