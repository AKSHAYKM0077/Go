# GoQuant Program Upgrade & Migration System - Execution Guide

This guide explains how to run the complete upgrade and migration system locally, including the full workflow simulation.

## Prerequisites

Before running the system, ensure you have the following installed:

### Required Software

1. **Rust** (1.75+)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Solana CLI** (Latest stable)
   ```bash
   sh -c "$(curl -sSfL https://release.solana.com/stable/install)"
   ```

3. **Anchor Framework** (0.29+)
   ```bash
   cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
   avm install latest
   avm use latest
   ```

4. **Docker** (for PostgreSQL)
   - Install Docker Desktop or Docker Engine
   - Ensure Docker daemon is running

5. **Node.js** (18+)
   ```bash
   # Using nvm (recommended)
   curl -o- https://raw.githubusercontent.com/nvm-sh/nvm/v0.39.0/install.sh | bash
   nvm install 18
   nvm use 18
   ```

6. **PostgreSQL Client Tools** (optional, for database inspection)
   ```bash
   # macOS
   brew install postgresql
   
   # Ubuntu/Debian
   sudo apt-get install postgresql-client
   ```

## Quick Start

### 1. Initial Setup

Run the setup script to configure the environment:

**Linux/macOS:**
```bash
chmod +x setup_env.sh
./setup_env.sh
```

**Windows (Git Bash/WSL):**
```bash
bash setup_env.sh
```

This script will:
- ✅ Check all required tools are installed
- ✅ Start PostgreSQL Docker container (`goquant_db`)
- ✅ Apply database schema
- ✅ Build the Anchor program
- ✅ Extract and update Program ID automatically

### 2. Start the System

In one terminal, start the complete system:

**Linux/macOS:**
```bash
chmod +x run_system.sh
./run_system.sh
```

**Windows (Git Bash/WSL):**
```bash
bash run_system.sh
```

This will:
- 🚀 Start Solana test validator
- 📦 Deploy the Anchor program to localnet
- 🔧 Start the Rust backend server
- 📊 Tail backend logs in real-time

**Keep this terminal open** - it shows live logs of the system.

### 3. Run the Full Flow Simulation

In a **new terminal**, run the simulation:

```bash
# Install dependencies (first time only)
npm install

# Run the full simulation
npm run demo
```

Or using Anchor directly:

```bash
anchor test --skip-local-validator tests/full_flow_simulation.ts
```

## What the Simulation Does

The `full_flow_simulation.ts` test simulates the complete upgrade workflow:

### Step 0: Setup
- Creates 5 multisig members
- Funds all test accounts
- Derives PDAs (MultisigConfig, ProposalCounter)

### Step 1: Initialize
- Initializes the Upgrade Manager program
- Sets up proposal counter

### Step 2: Multisig Configuration
- Configures multisig with 5 members
- Sets approval threshold to 3

### Step 3: Propose Upgrade
- Uploads new program buffer
- Creates upgrade proposal
- Sets timelock (5 seconds in test mode, 48 hours in production)
- Verifies proposal status is "Proposed"

### Step 4: Multisig Approval
- 3 distinct keypairs approve the proposal
- Verifies status changes to "TimelockActive"
- Confirms threshold is met

### Step 5: Timelock Enforcement
- **Security Test**: Attempts execution before timelock expiry
- **Expected**: Execution is rejected
- Waits for timelock to expire (5 seconds)

### Step 6: Execute Upgrade
- Executes upgrade after timelock
- Verifies proposal status is "Executed"
- Confirms upgrade transaction succeeded

### Step 7: Account Migration
- Creates 5 mock user accounts with "Version 1" data
- Migrates each account to "Version 2"
- Verifies accounts are marked as `migrated: true`
- Confirms version numbers are updated

## Test Mode Configuration

The system includes a **TEST_MODE** feature that reduces the timelock from 48 hours to 5 seconds for testing purposes.

### Anchor Program (Test Mode)

The Anchor program uses a feature flag to enable test mode:

```rust
// In programs/upgrade-manager/src/lib.rs
let timelock_duration = if cfg!(feature = "test-mode") {
    5i64 // 5 seconds for testing
} else {
    48 * 60 * 60 // 48 hours for production
};
```

To build with test mode:
```bash
anchor build --features test-mode
```

### Backend (Test Mode)

The backend respects the `TEST_MODE` environment variable:

```bash
export TEST_MODE=true
cargo run
```

This is automatically set in `run_system.sh`.

## Verifying the System

### 1. Check Solana Validator

The validator should be running and showing logs:
```bash
# In another terminal
tail -f validator.log
```

### 2. Check Backend Server

The backend should be accessible:
```bash
curl http://localhost:3000/health
# Should return: OK
```

### 3. Check Database

Connect to PostgreSQL and verify data:

```bash
# Using Docker
docker exec -it goquant_db psql -U goquant -d goquant_upgrade

# Then run queries:
SELECT * FROM upgrade_proposals;
SELECT * FROM approval_history;
SELECT * FROM migration_progress;
```

Or using a GUI client:
- Host: `localhost`
- Port: `5432`
- Database: `goquant_upgrade`
- Username: `goquant`
- Password: `goquant123`

### 4. Check WebSocket Notifications

You can connect to the WebSocket endpoint to see real-time notifications:

```javascript
// Using Node.js
const WebSocket = require('ws');
const ws = new WebSocket('ws://localhost:3000/api/ws');

ws.on('message', (data) => {
  console.log('Notification:', JSON.parse(data.toString()));
});
```

## API Endpoints

While the system is running, you can interact with the REST API:

### Upgrade Endpoints

```bash
# Propose upgrade
curl -X POST http://localhost:3000/api/upgrade/propose \
  -H "Content-Type: application/json" \
  -d '{
    "program_id": "...",
    "new_buffer": "...",
    "description": "Test upgrade"
  }'

# Get proposals
curl http://localhost:3000/api/upgrade/proposals

# Get proposal status
curl http://localhost:3000/api/upgrade/:id/status

# Approve upgrade
curl -X POST http://localhost:3000/api/upgrade/:id/approve

# Execute upgrade
curl -X POST http://localhost:3000/api/upgrade/:id/execute
```

### Migration Endpoints

```bash
# Start migration
curl -X POST http://localhost:3000/api/migration/start \
  -H "Content-Type: application/json" \
  -d '{
    "accounts": ["...", "..."],
    "old_version": 1,
    "new_version": 2
  }'

# Get migration progress
curl http://localhost:3000/api/migration/progress
```

## Troubleshooting

### Issue: "solana-test-validator not found"
**Solution**: Install Solana CLI and ensure it's in your PATH:
```bash
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
```

### Issue: "Docker daemon not running"
**Solution**: Start Docker Desktop or Docker daemon

### Issue: "Anchor build fails"
**Solution**: 
- Ensure Anchor is installed: `anchor --version`
- Try: `anchor clean && anchor build`

### Issue: "Database connection failed"
**Solution**:
- Check Docker container is running: `docker ps | grep goquant_db`
- Verify credentials match in `setup_env.sh`

### Issue: "Program ID mismatch"
**Solution**: 
- Run `./setup_env.sh` again to regenerate Program ID
- Or manually update `Anchor.toml` and `programs/upgrade-manager/src/lib.rs`

### Issue: "Test fails with timelock error"
**Solution**:
- Ensure test mode is enabled (5 second timelock)
- Check that enough time has passed before execution

## Cleanup

To stop all services and clean up:

```bash
# Stop validator and backend
pkill -f solana-test-validator
pkill -f "cargo run"

# Stop and remove database container (optional)
docker stop goquant_db
docker rm goquant_db
```

## Production Deployment

For production deployment:

1. **Disable Test Mode**: Remove `--features test-mode` from build
2. **Update Timelock**: Ensure 48-hour timelock is used
3. **Configure Database**: Use production PostgreSQL instance
4. **Set Environment Variables**: Configure proper RPC endpoints, keys, etc.
5. **Security**: Review all security settings and access controls

## Architecture Overview

```
┌─────────────────┐
│  Anchor Program │  (On-chain upgrade logic)
│  upgrade-manager│
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  Rust Backend   │  (Off-chain coordination)
│  - Multisig      │
│  - Timelock      │
│  - Migration     │
└────────┬────────┘
         │
         ▼
┌─────────────────┐
│  PostgreSQL     │  (State tracking)
│  - Proposals     │
│  - Approvals     │
│  - Migrations    │
└─────────────────┘
```

## Next Steps

After running the simulation successfully:

1. ✅ Review the test output for all steps
2. ✅ Check database tables for recorded data
3. ✅ Inspect backend logs for WebSocket notifications
4. ✅ Verify on-chain program state using Solana Explorer (localnet)
5. ✅ Customize the system for your specific use case

## Support

For issues or questions:
- Check the logs: `validator.log` and `backend.log`
- Review error messages in the test output
- Verify all prerequisites are installed correctly

---

**Happy Upgrading! 🚀**

