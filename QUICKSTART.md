# Quick Start Guide - GoQuant Upgrade System

Follow these steps to run the complete upgrade and migration system.

## Prerequisites Check

Before starting, ensure you have:

1. **Rust** (1.75+)
   ```bash
   rustc --version
   ```

2. **Solana CLI**
   ```bash
   solana --version
   ```
   If not installed: `sh -c "$(curl -sSfL https://release.solana.com/stable/install)"`

3. **Anchor Framework** (0.29+)
   ```bash
   anchor --version
   ```
   If not installed:
   ```bash
   cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
   avm install latest
   avm use latest
   ```

4. **Docker** (for PostgreSQL)
   ```bash
   docker --version
   ```
   Ensure Docker Desktop/Engine is running.

5. **Node.js** (18+)
   ```bash
   node --version
   ```

---

## Step-by-Step Execution

### Step 1: Initial Setup (First Time Only)

Run the setup script to configure everything:

**Linux/macOS:**
```bash
chmod +x setup_env.sh
./setup_env.sh
```

**Windows (Git Bash or WSL):**
```bash
bash setup_env.sh
```

This will:
- ✅ Check all prerequisites
- ✅ Start PostgreSQL database container
- ✅ Apply database schema
- ✅ Build the Anchor program
- ✅ Extract and update Program ID

**Expected output:** "✅ Environment setup complete!"

---

### Step 2: Start the System

Open **Terminal 1** and run:

**Linux/macOS:**
```bash
chmod +x run_system.sh
./run_system.sh
```

**Windows (Git Bash or WSL):**
```bash
bash run_system.sh
```

This will:
- 🚀 Start Solana test validator
- 📦 Deploy the Anchor program
- 🔧 Start the Rust backend server
- 📊 Show live logs

**Keep this terminal open!** You'll see real-time logs.

**Expected output:**
```
🚀 Starting GoQuant Program Upgrade & Migration System
Starting Solana test validator...
Deploying Anchor program...
✅ Program deployed
Starting backend server...
✅ Backend server started
Tailing backend logs...
```

---

### Step 3: Install Node Dependencies (First Time Only)

Open **Terminal 2** (new terminal) and run:

```bash
npm install
```

This installs TypeScript test dependencies.

---

### Step 4: Run the Full Simulation

In **Terminal 2**, run the complete workflow simulation:

```bash
npm run demo
```

Or directly:
```bash
anchor test --skip-local-validator tests/full_flow_simulation.ts --features test-mode
```

**What happens:**
1. ✅ Sets up multisig with 5 members
2. ✅ Initializes the upgrade manager
3. ✅ Proposes an upgrade
4. ✅ Gets 3 approvals
5. ✅ Tests timelock enforcement (fails before expiry)
6. ✅ Waits 5 seconds (test mode)
7. ✅ Executes the upgrade
8. ✅ Migrates 5 mock accounts

**Expected output:**
```
🚀 Starting Full Upgrade Flow Simulation
==========================================

📝 Step 0: Setting up Multisig with 5 members...
✅ Multisig setup complete

📦 Step 1: Initializing Upgrade Manager...
✅ Initialization transaction: ...

📝 Step 3: Proposing Upgrade...
✅ Proposal created: ...
✅ Proposal status: Proposed

✅ Step 4: Multisig Approval Process...
✅ Threshold reached! Status: TimelockActive

⏰ Step 5: Testing Timelock Enforcement...
✅ Correctly rejected execution before timelock expiry
✅ Timelock expired

🚀 Step 6: Executing Upgrade...
✅ Upgrade executed!
✅ Proposal status: Executed

🔄 Step 7: Migrating Accounts...
✅ Migration process complete

✅ Full Upgrade Flow Simulation Complete!
```

---

## Verify Everything Works

### Check Backend Health

In a new terminal:
```bash
curl http://localhost:3000/health
```
Should return: `OK`

### Check Database

Connect to PostgreSQL:
```bash
docker exec -it goquant_db psql -U goquant -d goquant_upgrade
```

Then run:
```sql
SELECT * FROM upgrade_proposals;
SELECT * FROM approval_history;
SELECT * FROM migration_progress;
```

### Check API Endpoints

```bash
# Get all proposals
curl http://localhost:3000/api/upgrade/proposals

# Get migration progress
curl http://localhost:3000/api/migration/progress
```

---

## Troubleshooting

### Issue: "solana-test-validator not found"
```bash
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
# Then restart terminal
```

### Issue: "Docker daemon not running"
- Start Docker Desktop (Windows/Mac)
- Or: `sudo systemctl start docker` (Linux)

### Issue: "Port 5432 already in use"
```bash
# Stop existing PostgreSQL
docker stop goquant_db
# Or change port in setup_env.sh
```

### Issue: "Anchor build fails"
```bash
anchor clean
anchor build --features test-mode
```

### Issue: "Program ID mismatch"
```bash
# Re-run setup to regenerate
bash setup_env.sh
```

### Issue: "Backend won't start"
Check logs:
```bash
cat backend.log
```

Common fixes:
- Ensure database is running: `docker ps | grep goquant_db`
- Check port 3000 is free: `lsof -i :3000` (Mac/Linux)

---

## Stopping the System

To stop everything:

1. **In Terminal 1** (where system is running):
   - Press `Ctrl+C` to stop the log tailing
   - The script will automatically clean up

2. **Or manually:**
   ```bash
   pkill -f solana-test-validator
   pkill -f "cargo run"
   ```

3. **Stop database (optional):**
   ```bash
   docker stop goquant_db
   ```

---

## Next Steps

After successful run:

1. ✅ Review test output - all steps should pass
2. ✅ Check `backend.log` for WebSocket notifications
3. ✅ Inspect database tables for recorded data
4. ✅ Try the REST API endpoints
5. ✅ Connect to WebSocket: `ws://localhost:3000/api/ws`

---

## Quick Reference

| Command | Purpose |
|--------|---------|
| `bash setup_env.sh` | Initial setup (first time) |
| `bash run_system.sh` | Start system (Terminal 1) |
| `npm run demo` | Run simulation (Terminal 2) |
| `curl http://localhost:3000/health` | Check backend |
| `docker exec -it goquant_db psql -U goquant -d goquant_upgrade` | Access database |

---

**That's it! You should now have a fully running upgrade system.** 🎉

For more details, see [RUNNING.md](./RUNNING.md)

