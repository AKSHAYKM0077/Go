#!/bin/bash
# For Windows (Git Bash/WSL), run with: bash setup_env.sh

set -e

echo "🚀 Setting up GoQuant Program Upgrade & Migration System Environment"
echo "======================================================================"

# Colors for output
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Check if solana-test-validator is installed
echo -e "\n${YELLOW}Checking Solana CLI installation...${NC}"
if ! command -v solana-test-validator &> /dev/null; then
    echo -e "${RED}❌ solana-test-validator not found. Please install Solana CLI:${NC}"
    echo "   sh -c \"\$(curl -sSfL https://release.solana.com/stable/install)\""
    exit 1
fi
echo -e "${GREEN}✅ Solana CLI found${NC}"

# Check if anchor is installed
echo -e "\n${YELLOW}Checking Anchor installation...${NC}"
if ! command -v anchor &> /dev/null; then
    echo -e "${RED}❌ Anchor not found. Please install Anchor:${NC}"
    echo "   cargo install --git https://github.com/coral-xyz/anchor avm --locked --force"
    echo "   avm install latest"
    echo "   avm use latest"
    exit 1
fi
echo -e "${GREEN}✅ Anchor found${NC}"

# Check if Docker is installed and running
echo -e "\n${YELLOW}Checking Docker installation...${NC}"
if ! command -v docker &> /dev/null; then
    echo -e "${RED}❌ Docker not found. Please install Docker${NC}"
    exit 1
fi

if ! docker info &> /dev/null; then
    echo -e "${RED}❌ Docker daemon is not running. Please start Docker${NC}"
    exit 1
fi
echo -e "${GREEN}✅ Docker is running${NC}"

# Start PostgreSQL container
echo -e "\n${YELLOW}Setting up PostgreSQL database...${NC}"
if docker ps -a --format '{{.Names}}' | grep -q "^goquant_db$"; then
    echo "   Container 'goquant_db' already exists"
    if docker ps --format '{{.Names}}' | grep -q "^goquant_db$"; then
        echo -e "${GREEN}✅ PostgreSQL container is already running${NC}"
    else
        echo "   Starting existing container..."
        docker start goquant_db
        sleep 2
        echo -e "${GREEN}✅ PostgreSQL container started${NC}"
    fi
else
    echo "   Creating new PostgreSQL container..."
    docker run -d \
        --name goquant_db \
        -e POSTGRES_USER=goquant \
        -e POSTGRES_PASSWORD=goquant123 \
        -e POSTGRES_DB=goquant_upgrade \
        -p 5432:5432 \
        postgres:15-alpine
    
    echo "   Waiting for PostgreSQL to be ready..."
    sleep 5
    
    # Wait for PostgreSQL to be ready
    for i in {1..30}; do
        if docker exec goquant_db pg_isready -U goquant &> /dev/null; then
            break
        fi
        sleep 1
    done
    
    echo -e "${GREEN}✅ PostgreSQL container created and running${NC}"
fi

# Set database URL for sqlx
export DATABASE_URL="postgresql://goquant:goquant123@localhost:5432/goquant_upgrade"

# Run database migrations
echo -e "\n${YELLOW}Running database migrations...${NC}"
cd backend
if [ ! -f "schema.sql" ]; then
    echo -e "${RED}❌ schema.sql not found in backend directory${NC}"
    exit 1
fi

# Create migrations directory if it doesn't exist
mkdir -p migrations

# Check if migrations have been run
if ! docker exec goquant_db psql -U goquant -d goquant_upgrade -c "\dt" | grep -q "upgrade_proposals"; then
    echo "   Applying schema..."
    docker exec -i goquant_db psql -U goquant -d goquant_upgrade < schema.sql
    echo -e "${GREEN}✅ Database schema applied${NC}"
else
    echo -e "${GREEN}✅ Database schema already exists${NC}"
fi
cd ..

# Build Anchor program (with test-mode feature for shorter timelocks)
echo -e "\n${YELLOW}Building Anchor program (test-mode enabled)...${NC}"
if [ ! -f "Anchor.toml" ]; then
    echo -e "${RED}❌ Anchor.toml not found${NC}"
    exit 1
fi

anchor build --features test-mode

if [ $? -ne 0 ]; then
    echo -e "${RED}❌ Anchor build failed${NC}"
    exit 1
fi

echo -e "${GREEN}✅ Anchor program built successfully${NC}"

# Extract Program ID from build
echo -e "\n${YELLOW}Extracting Program ID...${NC}"
PROGRAM_ID=$(solana address -k target/deploy/upgrade_manager-keypair.json 2>/dev/null || echo "")

if [ -z "$PROGRAM_ID" ]; then
    # Try alternative method
    if [ -f "target/deploy/upgrade_manager-keypair.json" ]; then
        PROGRAM_ID=$(solana address -k target/deploy/upgrade_manager-keypair.json)
    else
        echo -e "${YELLOW}⚠️  Could not automatically extract Program ID${NC}"
        echo "   Please manually update Anchor.toml and programs/upgrade-manager/src/lib.rs"
        echo "   with the Program ID from: solana address -k target/deploy/upgrade_manager-keypair.json"
        exit 0
    fi
fi

echo "   Program ID: $PROGRAM_ID"

# Update Anchor.toml
echo -e "\n${YELLOW}Updating Anchor.toml...${NC}"
if grep -q "upgrade_manager = " Anchor.toml; then
    # Update existing program ID
    if [[ "$OSTYPE" == "darwin"* ]]; then
        # macOS
        sed -i '' "s|upgrade_manager = \".*\"|upgrade_manager = \"$PROGRAM_ID\"|" Anchor.toml
    else
        # Linux
        sed -i "s|upgrade_manager = \".*\"|upgrade_manager = \"$PROGRAM_ID\"|" Anchor.toml
    fi
    echo -e "${GREEN}✅ Anchor.toml updated${NC}"
else
    echo -e "${YELLOW}⚠️  Could not find upgrade_manager in Anchor.toml${NC}"
fi

# Update lib.rs
echo -e "\n${YELLOW}Updating lib.rs...${NC}"
if grep -q "declare_id!" programs/upgrade-manager/src/lib.rs; then
    if [[ "$OSTYPE" == "darwin"* ]]; then
        # macOS
        sed -i '' "s|declare_id!(\".*\")|declare_id!(\"$PROGRAM_ID\")|" programs/upgrade-manager/src/lib.rs
    else
        # Linux
        sed -i "s|declare_id!(\".*\")|declare_id!(\"$PROGRAM_ID\")|" programs/upgrade-manager/src/lib.rs
    fi
    echo -e "${GREEN}✅ lib.rs updated${NC}"
else
    echo -e "${YELLOW}⚠️  Could not find declare_id! in lib.rs${NC}"
fi

echo -e "\n${GREEN}✅ Environment setup complete!${NC}"
echo ""
echo "Next steps:"
echo "1. Run: ./run_system.sh"
echo "2. In another terminal, run: npm run demo"
echo ""

