# PowerShell script to start the GoQuant Upgrade System
# This starts Solana validator, deploys the program, and starts the backend

$ErrorActionPreference = "Stop"

Write-Host "🚀 Starting GoQuant Program Upgrade & Migration System" -ForegroundColor Cyan
Write-Host "========================================================" -ForegroundColor Cyan

# Check if setup has been run
Write-Host "`nChecking database container..." -ForegroundColor Yellow
$containerRunning = docker ps --filter "name=goquant_db" --format "{{.Names}}" 2>&1

if ($containerRunning -ne "goquant_db") {
    Write-Host "❌ Database container not running. Please run .\setup_env.ps1 first" -ForegroundColor Red
    exit 1
}
Write-Host "✅ Database container is running" -ForegroundColor Green

# Kill existing validators/processes
Write-Host "`nCleaning up existing processes..." -ForegroundColor Yellow
Get-Process | Where-Object { $_.ProcessName -like "*solana*" -or $_.CommandLine -like "*solana-test-validator*" } | Stop-Process -Force -ErrorAction SilentlyContinue
Get-Process | Where-Object { $_.ProcessName -eq "cargo" } | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2

# Start Solana test validator
Write-Host "`nStarting Solana test validator..." -ForegroundColor Yellow
$validatorJob = Start-Job -ScriptBlock {
    Set-Location $using:PWD
    solana-test-validator --reset --quiet *> validator.log
}

$validatorPID = (Get-Job -Id $validatorJob.Id).Id
Write-Host "   Validator Job ID: $validatorPID" -ForegroundColor Cyan
Write-Host "   Logs: validator.log" -ForegroundColor Cyan

# Wait for validator to be ready
Write-Host "   Waiting for validator to be ready..." -ForegroundColor Yellow
Start-Sleep -Seconds 5

# Set cluster to localnet
Write-Host "`nConfiguring Solana cluster..." -ForegroundColor Yellow
solana config set --url localhost 2>&1 | Out-Null

# Airdrop SOL to default keypair
Write-Host "`nAirdropping SOL..." -ForegroundColor Yellow
$defaultAddress = solana address 2>&1
if ($LASTEXITCODE -eq 0) {
    solana airdrop 10 $defaultAddress 2>&1 | Out-Null
    Write-Host "   Airdropped 10 SOL to $defaultAddress" -ForegroundColor Green
} else {
    Write-Host "   ⚠️  Could not get default address" -ForegroundColor Yellow
}
Start-Sleep -Seconds 2

# Deploy Anchor program (with test-mode feature)
Write-Host "`nDeploying Anchor program (test-mode enabled)..." -ForegroundColor Yellow
try {
    anchor build --features test-mode
    if ($LASTEXITCODE -ne 0) {
        throw "Build failed"
    }
    
    anchor deploy
    if ($LASTEXITCODE -ne 0) {
        throw "Deployment failed"
    }
    
    Write-Host "✅ Program deployed" -ForegroundColor Green
} catch {
    Write-Host "❌ Deployment failed: $_" -ForegroundColor Red
    Stop-Job -Id $validatorJob.Id -ErrorAction SilentlyContinue
    Remove-Job -Id $validatorJob.Id -ErrorAction SilentlyContinue
    exit 1
}

# Set environment variables
$env:DATABASE_URL = "postgresql://goquant:goquant123@localhost:5432/goquant_upgrade"
$env:RUST_LOG = "info"
$env:TEST_MODE = "true"

# Start backend server
Write-Host "`nStarting backend server..." -ForegroundColor Yellow
Push-Location backend
$backendJob = Start-Job -ScriptBlock {
    Set-Location $using:PWD
    $env:DATABASE_URL = $using:env:DATABASE_URL
    $env:RUST_LOG = $using:env:RUST_LOG
    $env:TEST_MODE = $using:env:TEST_MODE
    cargo run *> ..\backend.log
}
Pop-Location

$backendPID = (Get-Job -Id $backendJob.Id).Id
Write-Host "   Backend Job ID: $backendPID" -ForegroundColor Cyan
Write-Host "   Logs: backend.log" -ForegroundColor Cyan

# Wait for backend to start
Write-Host "   Waiting for backend to start..." -ForegroundColor Yellow
Start-Sleep -Seconds 3

# Check if backend is running
$backendStatus = Get-Job -Id $backendJob.Id -ErrorAction SilentlyContinue
if (-not $backendStatus -or $backendStatus.State -eq "Failed") {
    Write-Host "❌ Backend failed to start. Check backend.log" -ForegroundColor Red
    Stop-Job -Id $validatorJob.Id -ErrorAction SilentlyContinue
    Remove-Job -Id $validatorJob.Id -ErrorAction SilentlyContinue
    exit 1
}

Write-Host "✅ Backend server started" -ForegroundColor Green

# Function to cleanup on exit
function Cleanup {
    Write-Host "`nShutting down..." -ForegroundColor Yellow
    Stop-Job -Id $validatorJob.Id -ErrorAction SilentlyContinue
    Stop-Job -Id $backendJob.Id -ErrorAction SilentlyContinue
    Remove-Job -Id $validatorJob.Id -ErrorAction SilentlyContinue
    Remove-Job -Id $backendJob.Id -ErrorAction SilentlyContinue
    Write-Host "✅ Cleanup complete" -ForegroundColor Green
}

# Register cleanup on exit
Register-EngineEvent PowerShell.Exiting -Action { Cleanup } | Out-Null

# Display status
Write-Host "`n✅ System is running!" -ForegroundColor Green
Write-Host ""
Write-Host "Validator logs: validator.log" -ForegroundColor Cyan
Write-Host "Backend logs: backend.log" -ForegroundColor Cyan
Write-Host ""
Write-Host "Tailing backend logs (Ctrl+C to stop)..." -ForegroundColor Yellow
Write-Host "==========================================" -ForegroundColor Cyan
Write-Host ""

# Tail logs
try {
    Get-Content backend.log -Wait -Tail 20
} catch {
    Write-Host "Press Ctrl+C to stop the system" -ForegroundColor Yellow
    while ($true) {
        Start-Sleep -Seconds 1
    }
}

