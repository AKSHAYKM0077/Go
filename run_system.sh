#!/bin/bash
# For Windows (Git Bash/WSL), run with: bash run_system.sh

set -e

echo "🚀 Starting GoQuant Program Upgrade & Migration System"
echo "========================================================"

# Colors
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

# Check if setup has been run
if ! docker ps --format '{{.Names}}' | grep -q "^goquant_db$"; then
    echo -e "${RED}❌ Database container not running. Please run ./setup_env.sh first${NC}"
    exit 1
fi

# Kill existing validators/processes
echo -e "\n${YELLOW}Cleaning up existing processes...${NC}"
pkill -f solana-test-validator || true
pkill -f "cargo run" || true
sleep 2

# Start Solana test validator
echo -e "\n${YELLOW}Starting Solana test validator...${NC}"
solana-test-validator \
    --reset \
    --quiet \
    > validator.log 2>&1 &

VALIDATOR_PID=$!
echo "   Validator PID: $VALIDATOR_PID"
echo "   Logs: validator.log"

# Wait for validator to be ready
echo "   Waiting for validator to be ready..."
sleep 5

# Set cluster to localnet
solana config set --url localhost

# Airdrop SOL to default keypair
echo -e "\n${YELLOW}Airdropping SOL...${NC}"
solana airdrop 10 $(solana address) || true
sleep 2

# Deploy Anchor program (with test-mode feature)
echo -e "\n${YELLOW}Deploying Anchor program (test-mode enabled)...${NC}"
anchor build --features test-mode
anchor deploy

if [ $? -ne 0 ]; then
    echo -e "${RED}❌ Deployment failed${NC}"
    kill $VALIDATOR_PID 2>/dev/null || true
    exit 1
fi

echo -e "${GREEN}✅ Program deployed${NC}"

# Set database URL
export DATABASE_URL="postgresql://goquant:goquant123@localhost:5432/goquant_upgrade"
export RUST_LOG=info
export TEST_MODE=true  # Enable test mode for shorter timelocks

# Start backend server
echo -e "\n${YELLOW}Starting backend server...${NC}"
cd backend
cargo run > ../backend.log 2>&1 &
BACKEND_PID=$!
cd ..

echo "   Backend PID: $BACKEND_PID"
echo "   Logs: backend.log"

# Wait for backend to start
echo "   Waiting for backend to start..."
sleep 3

# Check if backend is running
if ! kill -0 $BACKEND_PID 2>/dev/null; then
    echo -e "${RED}❌ Backend failed to start. Check backend.log${NC}"
    kill $VALIDATOR_PID 2>/dev/null || true
    exit 1
fi

echo -e "${GREEN}✅ Backend server started${NC}"

# Function to cleanup on exit
cleanup() {
    echo -e "\n${YELLOW}Shutting down...${NC}"
    kill $VALIDATOR_PID 2>/dev/null || true
    kill $BACKEND_PID 2>/dev/null || true
    echo -e "${GREEN}✅ Cleanup complete${NC}"
}

trap cleanup EXIT INT TERM

# Tail logs
echo -e "\n${GREEN}✅ System is running!${NC}"
echo ""
echo "Validator logs: validator.log"
echo "Backend logs: backend.log"
echo ""
echo "Tailing backend logs (Ctrl+C to stop)..."
echo "=========================================="
echo ""

tail -f backend.log

