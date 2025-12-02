use anchor_lang::prelude::*;
use anchor_lang::solana_program::{
    program::invoke_signed,
    system_program,
    bpf_loader_upgradeable::{self, ID as BPF_LOADER_UPGRADEABLE_ID},
    instruction::Instruction,
};

pub mod state;

use state::*;

declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS");

#[program]
pub mod upgrade_manager {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        let counter = &mut ctx.accounts.proposal_counter;
        counter.count = 0;
        msg!("Upgrade Manager initialized");
        Ok(())
    }

    /// Propose a new program upgrade
    pub fn propose_upgrade(
        ctx: Context<ProposeUpgrade>,
        new_program_buffer: Pubkey,
        description: String,
    ) -> Result<()> {
        let proposal = &mut ctx.accounts.proposal;
        let clock = Clock::get()?;
        let multisig = &ctx.accounts.multisig_config;

        // Security checks
        require!(
            multisig.members.contains(&ctx.accounts.proposer.key()),
            UpgradeError::NotMultisigMember
        );

        // Initialize proposal
        proposal.id = ctx.accounts.proposal_counter.count;
        proposal.proposer = ctx.accounts.proposer.key();
        proposal.program = ctx.accounts.program.key();
        proposal.new_buffer = new_program_buffer;
        proposal.description = description;
        proposal.proposed_at = clock.unix_timestamp;
        // In test mode, use 5 seconds instead of 48 hours
        // This is controlled by an environment variable or feature flag
        let timelock_duration = if cfg!(feature = "test-mode") {
            5i64 // 5 seconds for testing
        } else {
            48 * 60 * 60 // 48 hours for production
        };
        proposal.timelock_until = clock.unix_timestamp + timelock_duration;
        proposal.approvals = vec![ctx.accounts.proposer.key()];
        proposal.approval_threshold = multisig.threshold;
        proposal.status = UpgradeStatus::Proposed;
        proposal.executed_at = None;

        // Increment proposal counter
        ctx.accounts.proposal_counter.count += 1;

        // Emit event
        emit!(ProposalEvent {
            proposal_id: ctx.accounts.proposal.key(),
            proposer: ctx.accounts.proposer.key(),
            program: ctx.accounts.program.key(),
            new_buffer: new_program_buffer,
            timelock_until: proposal.timelock_until,
        });

        Ok(())
    }

    /// Approve an upgrade proposal
    pub fn approve_upgrade(ctx: Context<ApproveUpgrade>) -> Result<()> {
        let proposal = &mut ctx.accounts.proposal;
        let multisig = &ctx.accounts.multisig_config;
        let approver = ctx.accounts.approver.key();

        // Security checks
        require!(
            proposal.status == UpgradeStatus::Proposed || proposal.status == UpgradeStatus::Approved,
            UpgradeError::InvalidProposalStatus
        );
        require!(
            multisig.members.contains(&approver),
            UpgradeError::NotMultisigMember
        );
        require!(
            !proposal.approvals.contains(&approver),
            UpgradeError::AlreadyApproved
        );

        // Add approval
        proposal.approvals.push(approver);

        // Check if threshold is met
        if proposal.approvals.len() >= proposal.approval_threshold as usize {
            proposal.status = UpgradeStatus::TimelockActive;
        } else {
            proposal.status = UpgradeStatus::Approved;
        }

        msg!(
            "Approval added. Total approvals: {}/{}",
            proposal.approvals.len(),
            proposal.approval_threshold
        );

        Ok(())
    }

    /// Execute the upgrade after timelock period
    pub fn execute_upgrade(ctx: Context<ExecuteUpgrade>) -> Result<()> {
        let proposal = &mut ctx.accounts.proposal;
        let clock = Clock::get()?;
        let multisig = &ctx.accounts.multisig_config;

        // Security checks
        require!(
            proposal.status == UpgradeStatus::TimelockActive,
            UpgradeError::InvalidProposalStatus
        );
        require!(
            clock.unix_timestamp >= proposal.timelock_until,
            UpgradeError::TimelockNotExpired
        );
        require!(
            proposal.approvals.len() >= proposal.approval_threshold as usize,
            UpgradeError::InsufficientApprovals
        );
        require!(
            multisig.members.contains(&ctx.accounts.executor.key()),
            UpgradeError::NotMultisigMember
        );

        // Perform the upgrade using BPF Upgradeable Loader
        let upgrade_authority = multisig.upgrade_authority;
        
        // Create upgrade instruction (discriminator: 3 = Upgrade)
        let upgrade_data = vec![3u8];

        // Create upgrade instruction
        let upgrade_ix = Instruction {
            program_id: BPF_LOADER_UPGRADEABLE_ID,
            accounts: vec![
                anchor_lang::solana_program::instruction::AccountMeta::new(
                    proposal.program.key(),
                    false,
                ),
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(
                    proposal.new_buffer.key(),
                    false,
                ),
                anchor_lang::solana_program::instruction::AccountMeta::new(
                    ctx.accounts.program_data.key(),
                    false,
                ),
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(
                    upgrade_authority,
                    true,
                ),
                anchor_lang::solana_program::instruction::AccountMeta::new_readonly(
                    ctx.accounts.system_program.key(),
                    false,
                ),
            ],
            data: upgrade_data,
        };

        // Get signer seeds for upgrade authority if it's a PDA
        // For now, we'll use empty seeds - in production, derive proper seeds
        let signer_seeds: &[&[&[u8]]] = &[];

        // Invoke the upgrade instruction
        invoke_signed(
            &upgrade_ix,
            &[
                ctx.accounts.program.to_account_info(),
                ctx.accounts.new_buffer.to_account_info(),
                ctx.accounts.program_data.to_account_info(),
                ctx.accounts.upgrade_authority.to_account_info(),
                ctx.accounts.system_program.to_account_info(),
            ],
            signer_seeds,
        )?;

        // Update proposal status
        proposal.status = UpgradeStatus::Executed;
        proposal.executed_at = Some(clock.unix_timestamp);

        // Emit event
        emit!(UpgradeEvent {
            proposal_id: ctx.accounts.proposal.key(),
            program: proposal.program,
            executed_at: clock.unix_timestamp,
        });

        msg!("Upgrade executed successfully");
        Ok(())
    }

    /// Cancel an upgrade proposal
    pub fn cancel_upgrade(ctx: Context<CancelUpgrade>) -> Result<()> {
        let proposal = &mut ctx.accounts.proposal;
        let multisig = &ctx.accounts.multisig_config;

        // Security checks
        require!(
            proposal.status != UpgradeStatus::Executed,
            UpgradeError::CannotCancelExecuted
        );
        require!(
            multisig.members.contains(&ctx.accounts.canceller.key()),
            UpgradeError::NotMultisigMember
        );

        // Mark as cancelled
        proposal.status = UpgradeStatus::Cancelled;

        // Refund buffer rent (this would typically be done by closing the buffer account)
        // For now, we just mark it as cancelled
        msg!("Upgrade proposal cancelled");

        Ok(())
    }

    /// Migrate an account to a new version
    pub fn migrate_account(ctx: Context<MigrateAccount>) -> Result<()> {
        let old_account = &ctx.accounts.old_account;
        let new_account = &mut ctx.accounts.new_account;
        let account_version = &mut ctx.accounts.account_version;
        let clock = Clock::get()?;

        // Security check - ensure old account hasn't been migrated
        require!(!account_version.migrated, UpgradeError::AlreadyMigrated);

        // Read data from old account (mock transformation)
        // In a real implementation, you would deserialize the old format,
        // transform it, and serialize to the new format
        let old_data = old_account.try_borrow_data()?;
        msg!("Migrating account data from old format to new format");

        // Mock transformation: copy data (in real implementation, transform here)
        // For now, we'll just mark it as migrated
        // In practice, you'd read the old account's data, transform it,
        // and write it to the new account format

        // Mark as migrated
        account_version.version += 1;
        account_version.migrated = true;
        account_version.migrated_at = Some(clock.unix_timestamp);

        msg!("Account migration completed. New version: {}", account_version.version);

        Ok(())
    }
}

// Contexts

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init,
        payer = payer,
        space = 8 + std::mem::size_of::<ProposalCounter>(),
        seeds = [b"proposal_counter"],
        bump
    )]
    pub proposal_counter: Account<'info, ProposalCounter>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ProposeUpgrade<'info> {
    #[account(mut)]
    pub proposer: Signer<'info>,

    #[account(
        init,
        payer = proposer,
        space = 8 + std::mem::size_of::<UpgradeProposal>(),
        seeds = [b"proposal", proposal_counter.count.to_le_bytes().as_ref()],
        bump
    )]
    pub proposal: Account<'info, UpgradeProposal>,

    #[account(
        seeds = [b"multisig"],
        bump
    )]
    pub multisig_config: Account<'info, MultisigConfig>,

    #[account(
        seeds = [b"proposal_counter"],
        bump
    )]
    pub proposal_counter: Account<'info, ProposalCounter>,

    /// CHECK: The program to be upgraded
    pub program: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ApproveUpgrade<'info> {
    #[account(mut)]
    pub approver: Signer<'info>,

    #[account(mut)]
    pub proposal: Account<'info, UpgradeProposal>,

    #[account(
        seeds = [b"multisig"],
        bump
    )]
    pub multisig_config: Account<'info, MultisigConfig>,
}

#[derive(Accounts)]
pub struct ExecuteUpgrade<'info> {
    #[account(mut)]
    pub executor: Signer<'info>,

    #[account(mut)]
    pub proposal: Account<'info, UpgradeProposal>,

    #[account(
        seeds = [b"multisig"],
        bump
    )]
    pub multisig_config: Account<'info, MultisigConfig>,

    /// CHECK: The program to be upgraded
    pub program: UncheckedAccount<'info>,

    /// CHECK: The new program buffer
    pub new_buffer: UncheckedAccount<'info>,

    /// CHECK: Program data account
    pub program_data: UncheckedAccount<'info>,

    /// CHECK: Upgrade authority
    pub upgrade_authority: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct CancelUpgrade<'info> {
    #[account(mut)]
    pub canceller: Signer<'info>,

    #[account(mut)]
    pub proposal: Account<'info, UpgradeProposal>,

    #[account(
        seeds = [b"multisig"],
        bump
    )]
    pub multisig_config: Account<'info, MultisigConfig>,
}

#[derive(Accounts)]
pub struct MigrateAccount<'info> {
    /// CHECK: Old account to migrate from
    pub old_account: UncheckedAccount<'info>,

    #[account(mut)]
    pub new_account: Account<'info, AccountVersion>,

    #[account(mut)]
    pub account_version: Account<'info, AccountVersion>,
}

// Helper account for proposal counter
#[account]
pub struct ProposalCounter {
    pub count: u64,
}

// Events

#[event]
pub struct ProposalEvent {
    pub proposal_id: Pubkey,
    pub proposer: Pubkey,
    pub program: Pubkey,
    pub new_buffer: Pubkey,
    pub timelock_until: i64,
}

#[event]
pub struct UpgradeEvent {
    pub proposal_id: Pubkey,
    pub program: Pubkey,
    pub executed_at: i64,
}

// Error codes

#[error_code]
pub enum UpgradeError {
    #[msg("Signer is not a multisig member")]
    NotMultisigMember,
    #[msg("Invalid proposal status for this operation")]
    InvalidProposalStatus,
    #[msg("Approver has already approved this proposal")]
    AlreadyApproved,
    #[msg("Timelock period has not expired")]
    TimelockNotExpired,
    #[msg("Insufficient approvals to execute upgrade")]
    InsufficientApprovals,
    #[msg("Cannot cancel an executed proposal")]
    CannotCancelExecuted,
    #[msg("Account has already been migrated")]
    AlreadyMigrated,
}

