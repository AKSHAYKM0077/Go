-- PostgreSQL Schema for Upgrade & Migration System
-- This schema tracks all upgrade proposals, approvals, timelocks, migrations, and history

-- Enable UUID extension
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Enum type for upgrade status
CREATE TYPE upgrade_status AS ENUM (
    'Proposed',
    'Approved',
    'TimelockActive',
    'Executed',
    'Cancelled'
);

-- Table: upgrade_proposals
-- Tracks all upgrade proposals with their current status
CREATE TABLE upgrade_proposals (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    proposal_id VARCHAR(44) NOT NULL UNIQUE, -- Solana Pubkey (base58 encoded, 32 bytes = 44 chars)
    proposer VARCHAR(44) NOT NULL, -- Solana Pubkey
    program VARCHAR(44) NOT NULL, -- Solana Pubkey of program to upgrade
    new_buffer VARCHAR(44) NOT NULL, -- Solana Pubkey of new program buffer
    description TEXT,
    proposed_at TIMESTAMP WITH TIME ZONE NOT NULL,
    timelock_until TIMESTAMP WITH TIME ZONE NOT NULL,
    approval_threshold SMALLINT NOT NULL,
    status upgrade_status NOT NULL DEFAULT 'Proposed',
    executed_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Table: approval_history
-- Logs who approved what and when
CREATE TABLE approval_history (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    proposal_id VARCHAR(44) NOT NULL,
    approver VARCHAR(44) NOT NULL, -- Solana Pubkey
    approved_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT fk_approval_proposal 
        FOREIGN KEY (proposal_id) 
        REFERENCES upgrade_proposals(proposal_id) 
        ON DELETE CASCADE
);

-- Table: timelock_tracking
-- Tracks active timelocks and expiration times
CREATE TABLE timelock_tracking (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    proposal_id VARCHAR(44) NOT NULL UNIQUE,
    timelock_until TIMESTAMP WITH TIME ZONE NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT true,
    activated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT fk_timelock_proposal 
        FOREIGN KEY (proposal_id) 
        REFERENCES upgrade_proposals(proposal_id) 
        ON DELETE CASCADE
);

-- Table: migration_progress
-- Tracks which accounts have been migrated
CREATE TABLE migration_progress (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    account_address VARCHAR(44) NOT NULL UNIQUE, -- Solana Pubkey
    old_version INTEGER NOT NULL,
    new_version INTEGER NOT NULL,
    migrated BOOLEAN NOT NULL DEFAULT false,
    migrated_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Table: upgrade_history
-- Logs successful/failed upgrades
CREATE TABLE upgrade_history (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    proposal_id VARCHAR(44) NOT NULL,
    program VARCHAR(44) NOT NULL, -- Solana Pubkey
    executed_at TIMESTAMP WITH TIME ZONE NOT NULL,
    success BOOLEAN NOT NULL,
    error_message TEXT,
    transaction_signature VARCHAR(88), -- Solana transaction signature (base58 encoded)
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT fk_upgrade_history_proposal 
        FOREIGN KEY (proposal_id) 
        REFERENCES upgrade_proposals(proposal_id) 
        ON DELETE SET NULL
);

-- Table: rollback_events
-- Logs any rollback actions
CREATE TABLE rollback_events (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    proposal_id VARCHAR(44), -- Nullable, as rollback might not be tied to a specific proposal
    program VARCHAR(44) NOT NULL, -- Solana Pubkey
    rollback_reason TEXT NOT NULL,
    rolled_back_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    transaction_signature VARCHAR(88), -- Solana transaction signature
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT fk_rollback_proposal 
        FOREIGN KEY (proposal_id) 
        REFERENCES upgrade_proposals(proposal_id) 
        ON DELETE SET NULL
);

-- Indexes for efficient querying

-- upgrade_proposals indexes
CREATE INDEX idx_upgrade_proposals_proposal_id ON upgrade_proposals(proposal_id);
CREATE INDEX idx_upgrade_proposals_program ON upgrade_proposals(program);
CREATE INDEX idx_upgrade_proposals_status ON upgrade_proposals(status);
CREATE INDEX idx_upgrade_proposals_proposed_at ON upgrade_proposals(proposed_at);
CREATE INDEX idx_upgrade_proposals_timelock_until ON upgrade_proposals(timelock_until);

-- approval_history indexes
CREATE INDEX idx_approval_history_proposal_id ON approval_history(proposal_id);
CREATE INDEX idx_approval_history_approver ON approval_history(approver);
CREATE INDEX idx_approval_history_approved_at ON approval_history(approved_at);

-- timelock_tracking indexes
CREATE INDEX idx_timelock_tracking_proposal_id ON timelock_tracking(proposal_id);
CREATE INDEX idx_timelock_tracking_is_active ON timelock_tracking(is_active);
CREATE INDEX idx_timelock_tracking_timelock_until ON timelock_tracking(timelock_until);

-- migration_progress indexes
CREATE INDEX idx_migration_progress_account_address ON migration_progress(account_address);
CREATE INDEX idx_migration_progress_migrated ON migration_progress(migrated);
CREATE INDEX idx_migration_progress_new_version ON migration_progress(new_version);

-- upgrade_history indexes
CREATE INDEX idx_upgrade_history_proposal_id ON upgrade_history(proposal_id);
CREATE INDEX idx_upgrade_history_program ON upgrade_history(program);
CREATE INDEX idx_upgrade_history_executed_at ON upgrade_history(executed_at);
CREATE INDEX idx_upgrade_history_success ON upgrade_history(success);

-- rollback_events indexes
CREATE INDEX idx_rollback_events_proposal_id ON rollback_events(proposal_id);
CREATE INDEX idx_rollback_events_program ON rollback_events(program);
CREATE INDEX idx_rollback_events_rolled_back_at ON rollback_events(rolled_back_at);

-- Function to update updated_at timestamp
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = CURRENT_TIMESTAMP;
    RETURN NEW;
END;
$$ language 'plpgsql';

-- Triggers to automatically update updated_at
CREATE TRIGGER update_upgrade_proposals_updated_at 
    BEFORE UPDATE ON upgrade_proposals 
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_timelock_tracking_updated_at 
    BEFORE UPDATE ON timelock_tracking 
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_migration_progress_updated_at 
    BEFORE UPDATE ON migration_progress 
    FOR EACH ROW EXECUTE FUNCTION update_updated_at_column();

-- View: active_proposals
-- Convenience view for active upgrade proposals
CREATE OR REPLACE VIEW active_proposals AS
SELECT 
    up.*,
    COUNT(ah.id) as current_approvals,
    CASE 
        WHEN up.timelock_until <= CURRENT_TIMESTAMP THEN true 
        ELSE false 
    END as timelock_expired
FROM upgrade_proposals up
LEFT JOIN approval_history ah ON up.proposal_id = ah.proposal_id
WHERE up.status IN ('Proposed', 'Approved', 'TimelockActive')
GROUP BY up.id;

-- View: pending_migrations
-- Convenience view for accounts pending migration
CREATE OR REPLACE VIEW pending_migrations AS
SELECT 
    account_address,
    old_version,
    new_version,
    created_at,
    updated_at
FROM migration_progress
WHERE migrated = false;

