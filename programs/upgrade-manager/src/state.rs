use anchor_lang::prelude::*;

#[account]
#[derive(Default)]
pub struct UpgradeProposal {
    pub id: u64,
    pub proposer: Pubkey,
    pub program: Pubkey,
    pub new_buffer: Pubkey,
    pub description: String,
    pub proposed_at: i64,
    pub timelock_until: i64,
    pub approvals: Vec<Pubkey>,
    pub approval_threshold: u8,
    pub status: UpgradeStatus,
    pub executed_at: Option<i64>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum UpgradeStatus {
    Proposed,
    Approved,
    TimelockActive,
    Executed,
    Cancelled,
}

impl Default for UpgradeStatus {
    fn default() -> Self {
        UpgradeStatus::Proposed
    }
}

#[account]
#[derive(Default)]
pub struct MultisigConfig {
    pub members: Vec<Pubkey>,
    pub threshold: u8,
    pub upgrade_authority: Pubkey,
}

#[account]
#[derive(Default)]
pub struct ProgramUpgradeState {
    pub authority: Pubkey,
    pub upgrade_buffer: Pubkey,
    pub timelock_duration: i64,
    pub pending_upgrade: Option<PendingUpgrade>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Default)]
pub struct PendingUpgrade {
    pub new_program_hash: [u8; 32],
    pub scheduled_time: i64,
    pub proposal_time: i64,
    pub approved_by: Vec<Pubkey>,
}

#[account]
#[derive(Default)]
pub struct AccountVersion {
    pub version: u32,
    pub migrated: bool,
    pub migrated_at: Option<i64>,
}

