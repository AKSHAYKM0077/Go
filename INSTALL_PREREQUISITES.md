# Installation Guide - Prerequisites for Windows

You need to install the following software before running the GoQuant system:

## ✅ Already Installed
- **Node.js** v20.18.0 ✓

## ❌ Need to Install

### 1. Rust (Required for Anchor and backend)

**Option A: Using rustup (Recommended)**
1. Download rustup-init.exe from: https://rustup.rs/
2. Run the installer
3. Follow the prompts (default options are fine)
4. **Restart your terminal/PowerShell** after installation
5. Verify installation:
   ```powershell
   rustc --version
   cargo --version
   ```

**Option B: Using winget (Windows Package Manager)**
```powershell
winget install Rustlang.Rustup
```
Then restart your terminal and verify.

---

### 2. Docker Desktop (Required for PostgreSQL database)

1. Download Docker Desktop for Windows:
   - Go to: https://www.docker.com/products/docker-desktop/
   - Click "Download for Windows"
   - Or direct link: https://desktop.docker.com/win/main/amd64/Docker%20Desktop%20Installer.exe

2. Run the installer:
   - Follow the installation wizard
   - **Enable WSL 2** if prompted (recommended)
   - Restart your computer if required

3. Start Docker Desktop:
   - Launch Docker Desktop from Start Menu
   - Wait for it to fully start (whale icon in system tray should be steady)

4. Verify installation:
   ```powershell
   docker --version
   docker ps
   ```

**Note:** Docker Desktop must be running before you run the setup scripts.

---

### 3. Solana CLI (Required for blockchain operations)

**For Windows (PowerShell):**

1. Open PowerShell as Administrator (right-click → Run as Administrator)

2. Run the installation command:
   ```powershell
   cmd /c "curl https://release.solana.com/stable/install -o install-solana.ps1"
   cmd /c "powershell -ExecutionPolicy Bypass -File install-solana.ps1"
   ```

3. **Add Solana to PATH:**
   - The installer will show you a path like: `C:\Users\YourName\.local\share\solana\install\active_release\bin`
   - Add this to your PATH environment variable:
     - Press `Win + X` → System → Advanced system settings
     - Click "Environment Variables"
     - Under "User variables", find "Path" and click "Edit"
     - Click "New" and add the Solana bin path
     - Click OK on all dialogs

4. **Restart your terminal/PowerShell**

5. Verify installation:
   ```powershell
   solana --version
   solana-test-validator --version
   ```

**Alternative: Manual Installation**
1. Download from: https://github.com/solana-labs/solana/releases
2. Extract to a folder (e.g., `C:\solana`)
3. Add `C:\solana\bin` to your PATH

---

### 4. Anchor Framework (Required for Solana program development)

**Prerequisites:** Rust must be installed first (Step 1)

1. Open PowerShell or Command Prompt

2. Install AVM (Anchor Version Manager):
   ```powershell
   cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
   ```
   This may take 5-10 minutes.

3. Install the latest Anchor version:
   ```powershell
   avm install latest
   ```

4. Use the latest version:
   ```powershell
   avm use latest
   ```

5. Verify installation:
   ```powershell
   anchor --version
   ```

**Note:** If `avm` command is not found after installation, you may need to:
- Add `C:\Users\YourName\.cargo\bin` to your PATH
- Restart your terminal

---

## Quick Verification Checklist

After installing everything, run these commands to verify:

```powershell
# Check Rust
rustc --version
cargo --version

# Check Node.js
node --version
npm --version

# Check Docker
docker --version
docker ps

# Check Solana
solana --version
solana-test-validator --version

# Check Anchor
anchor --version
```

All commands should return version numbers without errors.

---

## Installation Order (Recommended)

1. **Rust** (first, as it's needed for Anchor)
2. **Docker Desktop** (can be installed in parallel)
3. **Solana CLI** (after Rust)
4. **Anchor Framework** (after Rust and Solana)

---

## Troubleshooting

### Rust installation issues:
- Make sure you have Visual Studio C++ Build Tools installed
- Download from: https://visualstudio.microsoft.com/downloads/
- Install "Desktop development with C++" workload

### Docker won't start:
- Make sure WSL 2 is enabled: `wsl --status`
- Update WSL: `wsl --update`
- Restart Docker Desktop

### Solana not found after installation:
- Check PATH environment variable includes Solana bin directory
- Restart terminal/PowerShell after adding to PATH
- Try: `refreshenv` (if using Chocolatey) or restart computer

### Anchor installation fails:
- Make sure Rust is properly installed: `cargo --version`
- Try: `cargo clean` then reinstall
- Check internet connection (downloads Rust crates)

---

## After Installation

Once all prerequisites are installed:

1. **Restart your terminal/PowerShell** (important!)

2. Navigate to the project:
   ```powershell
   cd A:\QUANT
   ```

3. Run the setup script:
   ```powershell
   bash setup_env.sh
   ```
   (If bash is not available, you may need Git Bash or WSL)

4. If bash is not available, install Git for Windows:
   - Download: https://git-scm.com/download/win
   - During installation, select "Git Bash Here" option
   - Then use Git Bash to run the scripts

---

## Need Help?

If you encounter issues:
1. Check that all tools are in your PATH
2. Restart your terminal after each installation
3. Make sure Docker Desktop is running before setup
4. Check the QUICKSTART.md troubleshooting section

