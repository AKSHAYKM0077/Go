# GoQuant Program Upgrade & Migration System

A comprehensive Solana program upgrade and migration system for perpetual futures exchanges, built with Anchor and Rust.

## Overview

This system provides:

- 🔐 **Multisig Governance**: Secure upgrade proposals with multi-signature approval
- ⏰ **Timelock Protection**: 48-hour timelock (5 seconds in test mode) before execution
- 🔄 **Account Migration**: Automated migration of user accounts to new program versions
- 📊 **State Tracking**: PostgreSQL database for tracking proposals, approvals, and migrations
- 🔔 **Real-time Notifications**: WebSocket support for live updates
- 🛡️ **Rollback Support**: Emergency rollback capabilities

## Quick Start

### 🚀 Fast Track (3 Steps)

1. **Setup Environment** (First time only)
   ```bash
   bash setup_env.sh
   ```

2. **Start System** (Terminal 1 - keep open)
   ```bash
   bash run_system.sh
   ```

3. **Run Simulation** (Terminal 2)
   ```bash
   npm install
   npm run demo
   ```

### 📖 Detailed Guides

- **[QUICKSTART.md](./QUICKSTART.md)** - Step-by-step execution guide
- **[RUNNING.md](./RUNNING.md)** - Complete documentation with troubleshooting

## Architecture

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

## Project Structure

```
QUANT/
├── programs/
│   └── upgrade-manager/     # Anchor smart contract
├── backend/                  # Rust backend service
│   ├── src/
│   │   ├── api.rs           # REST API & WebSocket
│   │   ├── upgrade_manager.rs
│   │   ├── multisig_coordinator.rs
│   │   ├── timelock_manager.rs
│   │   ├── migration_manager.rs
│   │   └── rollback_handler.rs
│   └── schema.sql           # PostgreSQL schema
├── tests/
│   └── full_flow_simulation.ts  # Complete workflow test
├── setup_env.sh             # Environment setup
├── run_system.sh            # System runner
└── RUNNING.md               # Detailed execution guide
```

## Features

### Upgrade Flow
1. **Propose**: Create upgrade proposal with new program buffer
2. **Approve**: Multisig members approve the proposal
3. **Timelock**: Wait for timelock period (48 hours / 5 seconds in test)
4. **Execute**: Execute the upgrade after timelock expires
5. **Migrate**: Migrate user accounts to new version

### Security
- ✅ Multisig approval required
- ✅ Timelock enforcement (prevents immediate execution)
- ✅ Proposal status tracking
- ✅ Approval threshold verification
- ✅ Rollback support for emergencies

### Monitoring
- 📊 Database tracking of all proposals
- 🔔 WebSocket notifications for real-time updates
- 📝 Comprehensive logging
- 📈 Migration progress tracking

## Requirements

- Rust 1.75+
- Solana CLI (latest)
- Anchor 0.29+
- Docker (for PostgreSQL)
- Node.js 18+ (for tests)

## Documentation

- [RUNNING.md](./RUNNING.md) - Complete execution guide
- [backend/schema.sql](./backend/schema.sql) - Database schema
- API documentation available at `http://localhost:3000/api` when running

## License

This project is part of the GoQuant perpetual futures exchange system.

