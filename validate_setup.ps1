# PowerShell script to validate project setup
# This checks if all files are in place and structure is correct

Write-Host "🔍 Validating GoQuant Upgrade System Setup..." -ForegroundColor Cyan
Write-Host "============================================`n" -ForegroundColor Cyan

$errors = @()
$warnings = @()

# Check required files
Write-Host "📁 Checking project structure..." -ForegroundColor Yellow

$requiredFiles = @(
    "setup_env.sh",
    "run_system.sh",
    "Anchor.toml",
    "Cargo.toml",
    "package.json",
    "tsconfig.json",
    "README.md",
    "QUICKSTART.md",
    "RUNNING.md",
    "programs/upgrade-manager/src/lib.rs",
    "programs/upgrade-manager/src/state.rs",
    "backend/src/main.rs",
    "backend/src/api.rs",
    "backend/schema.sql",
    "tests/full_flow_simulation.ts"
)

foreach ($file in $requiredFiles) {
    if (Test-Path $file) {
        Write-Host "  ✅ $file" -ForegroundColor Green
    } else {
        Write-Host "  ❌ $file - MISSING" -ForegroundColor Red
        $errors += $file
    }
}

# Check directory structure
Write-Host "`n📂 Checking directories..." -ForegroundColor Yellow

$requiredDirs = @(
    "programs/upgrade-manager/src",
    "backend/src",
    "tests"
)

foreach ($dir in $requiredDirs) {
    if (Test-Path $dir) {
        Write-Host "  ✅ $dir/" -ForegroundColor Green
    } else {
        Write-Host "  ❌ $dir/ - MISSING" -ForegroundColor Red
        $errors += $dir
    }
}

# Check for key code patterns
Write-Host "`n🔍 Checking code structure..." -ForegroundColor Yellow

# Check Anchor program has test-mode feature
$libRs = Get-Content "programs/upgrade-manager/src/lib.rs" -Raw -ErrorAction SilentlyContinue
if ($libRs -match "test-mode") {
    Write-Host "  ✅ Test-mode feature found in lib.rs" -ForegroundColor Green
} else {
    Write-Host "  ⚠️  Test-mode feature not found in lib.rs" -ForegroundColor Yellow
    $warnings += "Test-mode feature"
}

# Check Cargo.toml has test-mode feature
$cargoToml = Get-Content "programs/upgrade-manager/Cargo.toml" -Raw -ErrorAction SilentlyContinue
if ($cargoToml -match "test-mode") {
    Write-Host "  ✅ Test-mode feature in Cargo.toml" -ForegroundColor Green
} else {
    Write-Host "  ⚠️  Test-mode feature not in Cargo.toml" -ForegroundColor Yellow
    $warnings += "Cargo.toml test-mode"
}

# Check test file exists and has all steps
$testFile = Get-Content "tests/full_flow_simulation.ts" -Raw -ErrorAction SilentlyContinue
if ($testFile) {
    $steps = @("Step 1", "Step 2", "Step 3", "Step 4", "Step 5", "Step 6", "Step 7")
    $foundSteps = 0
    foreach ($step in $steps) {
        if ($testFile -match $step) {
            $foundSteps++
        }
    }
    if ($foundSteps -eq 7) {
        Write-Host "  ✅ All 7 simulation steps found in test file" -ForegroundColor Green
    } else {
        Write-Host "  ⚠️  Only $foundSteps/7 steps found in test file" -ForegroundColor Yellow
        $warnings += "Test steps incomplete"
    }
} else {
    Write-Host "  ❌ Test file not readable" -ForegroundColor Red
    $errors += "tests/full_flow_simulation.ts"
}

# Check API endpoints
$apiRs = Get-Content "backend/src/api.rs" -Raw -ErrorAction SilentlyContinue
$endpoints = @(
    "propose_upgrade",
    "approve_upgrade",
    "execute_upgrade",
    "cancel_upgrade",
    "get_proposals",
    "get_proposal_status",
    "start_migration",
    "get_migration_progress",
    "websocket_handler"
)
$foundEndpoints = 0
foreach ($endpoint in $endpoints) {
    if ($apiRs -match $endpoint) {
        $foundEndpoints++
    }
}
if ($foundEndpoints -eq 9) {
    Write-Host "  ✅ All 9 API endpoints found" -ForegroundColor Green
} else {
    Write-Host "  ⚠️  Only $foundEndpoints/9 endpoints found" -ForegroundColor Yellow
    $warnings += "API endpoints"
}

# Check database schema
$schema = Get-Content "backend/schema.sql" -Raw -ErrorAction SilentlyContinue
$tables = @("upgrade_proposals", "approval_history", "timelock_tracking", "migration_progress", "upgrade_history", "rollback_events")
$foundTables = 0
foreach ($table in $tables) {
    if ($schema -match $table) {
        $foundTables++
    }
}
if ($foundTables -eq 6) {
    Write-Host "  ✅ All 6 database tables found in schema" -ForegroundColor Green
} else {
    Write-Host "  ⚠️  Only $foundTables/6 tables found" -ForegroundColor Yellow
    $warnings += "Database tables"
}

# Summary
Write-Host "`n============================================" -ForegroundColor Cyan
if ($errors.Count -eq 0 -and $warnings.Count -eq 0) {
    Write-Host "✅ Project structure is VALID!" -ForegroundColor Green
    Write-Host "`nNext steps:" -ForegroundColor Cyan
    Write-Host "1. Install prerequisites (Rust, Solana, Anchor, Docker)" -ForegroundColor White
    Write-Host "2. Run: bash setup_env.sh" -ForegroundColor White
    Write-Host "3. Run: bash run_system.sh" -ForegroundColor White
    Write-Host "4. Run: npm run demo" -ForegroundColor White
} elseif ($errors.Count -eq 0) {
    Write-Host "⚠️  Project structure is mostly valid with $($warnings.Count) warning(s)" -ForegroundColor Yellow
    foreach ($warning in $warnings) {
        Write-Host "  - $warning" -ForegroundColor Yellow
    }
} else {
    Write-Host "❌ Project structure has $($errors.Count) error(s)" -ForegroundColor Red
    foreach ($error in $errors) {
        Write-Host "  - $error" -ForegroundColor Red
    }
    if ($warnings.Count -gt 0) {
        Write-Host "`nAnd $($warnings.Count) warning(s):" -ForegroundColor Yellow
        foreach ($warning in $warnings) {
            Write-Host "  - $warning" -ForegroundColor Yellow
        }
    }
}

Write-Host "`n"

