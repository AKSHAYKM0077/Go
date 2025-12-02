# PowerShell setup script for GoQuant Upgrade System
# This script checks prerequisites and sets up the environment

$ErrorActionPreference = "Stop"

Write-Host "🚀 Setting up GoQuant Program Upgrade & Migration System Environment" -ForegroundColor Cyan
Write-Host "======================================================================" -ForegroundColor Cyan

$missingTools = @()

# Check Rust
Write-Host "`nChecking Rust installation..." -ForegroundColor Yellow
try {
    $rustVersion = rustc --version 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✅ Rust found: $rustVersion" -ForegroundColor Green
    } else {
        throw "Rust not found"
    }
} catch {
    Write-Host "❌ Rust not found" -ForegroundColor Red
    $missingTools += "Rust"
    Write-Host "   Install with: winget install Rustlang.Rustup" -ForegroundColor Yellow
    Write-Host "   Or download from: https://rustup.rs/" -ForegroundColor Yellow
}

# Check Solana CLI
Write-Host "`nChecking Solana CLI installation..." -ForegroundColor Yellow
try {
    $solanaVersion = solana --version 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✅ Solana CLI found: $solanaVersion" -ForegroundColor Green
    } else {
        throw "Solana not found"
    }
} catch {
    Write-Host "❌ Solana CLI not found" -ForegroundColor Red
    $missingTools += "Solana CLI"
    Write-Host "   Install with PowerShell (as Admin):" -ForegroundColor Yellow
    Write-Host "   cmd /c `"curl https://release.solana.com/stable/install -o install-solana.ps1`"" -ForegroundColor Yellow
    Write-Host "   cmd /c `"powershell -ExecutionPolicy Bypass -File install-solana.ps1`"" -ForegroundColor Yellow
}

# Check Anchor
Write-Host "`nChecking Anchor installation..." -ForegroundColor Yellow
try {
    $anchorVersion = anchor --version 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✅ Anchor found: $anchorVersion" -ForegroundColor Green
    } else {
        throw "Anchor not found"
    }
} catch {
    Write-Host "❌ Anchor not found" -ForegroundColor Red
    $missingTools += "Anchor"
    Write-Host "   Install with (after Rust is installed):" -ForegroundColor Yellow
    Write-Host "   cargo install --git https://github.com/coral-xyz/anchor avm --locked --force" -ForegroundColor Yellow
    Write-Host "   avm install latest" -ForegroundColor Yellow
    Write-Host "   avm use latest" -ForegroundColor Yellow
}

# Check Docker
Write-Host "`nChecking Docker installation..." -ForegroundColor Yellow
try {
    $dockerVersion = docker --version 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✅ Docker found: $dockerVersion" -ForegroundColor Green
        
        # Check if Docker daemon is running
        try {
            docker info | Out-Null
            if ($LASTEXITCODE -eq 0) {
                Write-Host "✅ Docker daemon is running" -ForegroundColor Green
            } else {
                throw "Docker daemon not running"
            }
        } catch {
            Write-Host "❌ Docker daemon is not running" -ForegroundColor Red
            Write-Host "   Please start Docker Desktop" -ForegroundColor Yellow
            $missingTools += "Docker (running)"
        }
    } else {
        throw "Docker not found"
    }
} catch {
    Write-Host "❌ Docker not found" -ForegroundColor Red
    $missingTools += "Docker"
    Write-Host "   Download from: https://www.docker.com/products/docker-desktop/" -ForegroundColor Yellow
}

# Check Node.js
Write-Host "`nChecking Node.js installation..." -ForegroundColor Yellow
try {
    $nodeVersion = node --version 2>&1
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✅ Node.js found: $nodeVersion" -ForegroundColor Green
    } else {
        throw "Node.js not found"
    }
} catch {
    Write-Host "❌ Node.js not found" -ForegroundColor Red
    $missingTools += "Node.js"
}

# If missing tools, exit
if ($missingTools.Count -gt 0) {
    Write-Host "`n❌ Missing prerequisites: $($missingTools -join ', ')" -ForegroundColor Red
    Write-Host "`nPlease install the missing tools and run this script again." -ForegroundColor Yellow
    Write-Host "See INSTALL_PREREQUISITES.md for detailed installation instructions." -ForegroundColor Yellow
    exit 1
}

# Setup PostgreSQL container
Write-Host "`nSetting up PostgreSQL database..." -ForegroundColor Yellow
$containerName = "goquant_db"

# Check if container exists
$existingContainer = docker ps -a --filter "name=$containerName" --format "{{.Names}}" 2>&1

if ($existingContainer -eq $containerName) {
    # Container exists, check if running
    $runningContainer = docker ps --filter "name=$containerName" --format "{{.Names}}" 2>&1
    if ($runningContainer -eq $containerName) {
        Write-Host "✅ PostgreSQL container is already running" -ForegroundColor Green
    } else {
        Write-Host "Starting existing container..." -ForegroundColor Yellow
        docker start $containerName
        Start-Sleep -Seconds 3
        Write-Host "✅ PostgreSQL container started" -ForegroundColor Green
    }
} else {
    Write-Host "Creating new PostgreSQL container..." -ForegroundColor Yellow
    docker run -d `
        --name $containerName `
        -e POSTGRES_USER=goquant `
        -e POSTGRES_PASSWORD=goquant123 `
        -e POSTGRES_DB=goquant_upgrade `
        -p 5432:5432 `
        postgres:15-alpine
    
    Write-Host "Waiting for PostgreSQL to be ready..." -ForegroundColor Yellow
    Start-Sleep -Seconds 5
    
    # Wait for PostgreSQL to be ready
    $maxAttempts = 30
    $attempt = 0
    $ready = $false
    
    while ($attempt -lt $maxAttempts -and -not $ready) {
        try {
            $result = docker exec $containerName pg_isready -U goquant 2>&1
            if ($LASTEXITCODE -eq 0) {
                $ready = $true
            }
        } catch {
            # Continue waiting
        }
        if (-not $ready) {
            Start-Sleep -Seconds 1
            $attempt++
        }
    }
    
    if ($ready) {
        Write-Host "✅ PostgreSQL container created and running" -ForegroundColor Green
    } else {
        Write-Host "⚠️  PostgreSQL container created but may not be ready yet" -ForegroundColor Yellow
    }
}

# Apply database schema
Write-Host "`nRunning database migrations..." -ForegroundColor Yellow
$schemaFile = "backend\schema.sql"

if (Test-Path $schemaFile) {
    # Check if tables already exist
    $tablesExist = docker exec $containerName psql -U goquant -d goquant_upgrade -t -c "SELECT EXISTS (SELECT FROM information_schema.tables WHERE table_name = 'upgrade_proposals');" 2>&1
    
    if ($tablesExist -match "t") {
        Write-Host "✅ Database schema already exists" -ForegroundColor Green
    } else {
        Write-Host "Applying schema..." -ForegroundColor Yellow
        Get-Content $schemaFile | docker exec -i $containerName psql -U goquant -d goquant_upgrade
        Write-Host "✅ Database schema applied" -ForegroundColor Green
    }
} else {
    Write-Host "❌ schema.sql not found in backend directory" -ForegroundColor Red
    exit 1
}

# Build Anchor program
Write-Host "`nBuilding Anchor program (test-mode enabled)..." -ForegroundColor Yellow
if (-not (Test-Path "Anchor.toml")) {
    Write-Host "❌ Anchor.toml not found" -ForegroundColor Red
    exit 1
}

try {
    anchor build --features test-mode
    if ($LASTEXITCODE -eq 0) {
        Write-Host "✅ Anchor program built successfully" -ForegroundColor Green
    } else {
        Write-Host "❌ Anchor build failed" -ForegroundColor Red
        exit 1
    }
} catch {
    Write-Host "❌ Anchor build failed: $_" -ForegroundColor Red
    exit 1
}

# Extract Program ID
Write-Host "`nExtracting Program ID..." -ForegroundColor Yellow
$keypairFile = "target\deploy\upgrade_manager-keypair.json"

if (Test-Path $keypairFile) {
    try {
        $programId = solana address -k $keypairFile 2>&1
        if ($LASTEXITCODE -eq 0) {
            Write-Host "   Program ID: $programId" -ForegroundColor Cyan
            
            # Update Anchor.toml
            Write-Host "`nUpdating Anchor.toml..." -ForegroundColor Yellow
            $anchorToml = Get-Content "Anchor.toml" -Raw
            if ($anchorToml -match 'upgrade_manager = "([^"]+)"') {
                $anchorToml = $anchorToml -replace 'upgrade_manager = "[^"]+"', "upgrade_manager = `"$programId`""
                Set-Content "Anchor.toml" -Value $anchorToml -NoNewline
                Write-Host "✅ Anchor.toml updated" -ForegroundColor Green
            } else {
                Write-Host "⚠️  Could not find upgrade_manager in Anchor.toml" -ForegroundColor Yellow
            }
            
            # Update lib.rs
            Write-Host "`nUpdating lib.rs..." -ForegroundColor Yellow
            $libRs = Get-Content "programs\upgrade-manager\src\lib.rs" -Raw
            if ($libRs -match 'declare_id!\("([^"]+)"\)') {
                $libRs = $libRs -replace 'declare_id!\("[^"]+"\)', "declare_id!(`"$programId`")"
                Set-Content "programs\upgrade-manager\src\lib.rs" -Value $libRs -NoNewline
                Write-Host "✅ lib.rs updated" -ForegroundColor Green
            } else {
                Write-Host "⚠️  Could not find declare_id! in lib.rs" -ForegroundColor Yellow
            }
        } else {
            Write-Host "⚠️  Could not extract Program ID" -ForegroundColor Yellow
        }
    } catch {
        Write-Host "⚠️  Could not extract Program ID: $_" -ForegroundColor Yellow
    }
} else {
    Write-Host "⚠️  Keypair file not found: $keypairFile" -ForegroundColor Yellow
}

Write-Host "`n✅ Environment setup complete!" -ForegroundColor Green
Write-Host "`nNext steps:" -ForegroundColor Cyan
Write-Host "1. Run: .\run_system.ps1" -ForegroundColor White
Write-Host "2. In another terminal, run: npm run demo" -ForegroundColor White
Write-Host ""

