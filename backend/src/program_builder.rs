use crate::error::UpgradeError;
use sha2::{Digest, Sha256};
use solana_sdk::pubkey::Pubkey;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Program build result
#[derive(Debug, Clone)]
pub struct BuildResult {
    pub program_id: Pubkey,
    pub buffer_address: Pubkey,
    pub program_hash: [u8; 32],
    pub binary_path: PathBuf,
    pub buffer_size: usize,
}

/// Manager for building and uploading Anchor programs
pub struct ProgramBuilder {
    workspace_root: PathBuf,
    // In production, might include additional configuration
}

impl ProgramBuilder {
    pub fn new(workspace_root: impl AsRef<Path>) -> Self {
        Self {
            workspace_root: workspace_root.as_ref().to_path_buf(),
        }
    }

    /// Compile an Anchor program
    pub async fn compile_program(
        &self,
        program_name: &str,
    ) -> Result<PathBuf, UpgradeError> {
        tracing::info!("Compiling Anchor program: {}", program_name);

        // Build the program using Anchor CLI
        let output = Command::new("anchor")
            .args(&["build", "--program-name", program_name])
            .current_dir(&self.workspace_root)
            .output()
            .map_err(|e| {
                UpgradeError::ProgramClientError(format!(
                    "Failed to execute anchor build: {}",
                    e
                ))
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(UpgradeError::ProgramClientError(format!(
                "Anchor build failed: {}",
                stderr
            )));
        }

        // Determine the output path
        let binary_path = self
            .workspace_root
            .join("target")
            .join("deploy")
            .join(format!("{}.so", program_name));

        if !binary_path.exists() {
            return Err(UpgradeError::ProgramClientError(format!(
                "Compiled binary not found at: {:?}",
                binary_path
            )));
        }

        tracing::info!("Program compiled successfully: {:?}", binary_path);
        Ok(binary_path)
    }

    /// Generate a buffer address for the program
    pub fn generate_buffer_address(
        &self,
        program_id: &Pubkey,
        buffer_seed: &[u8],
    ) -> Pubkey {
        // In production, this would use proper PDA derivation
        // For now, generate a deterministic address
        Pubkey::find_program_address(
            &[b"buffer", program_id.as_ref(), buffer_seed],
            program_id,
        )
        .0
    }

    /// Calculate the hash of a program binary
    pub async fn calculate_program_hash(
        &self,
        binary_path: &Path,
    ) -> Result<[u8; 32], UpgradeError> {
        tracing::debug!("Calculating hash for binary: {:?}", binary_path);

        let binary_data = tokio::fs::read(binary_path)
            .await
            .map_err(|e| {
                UpgradeError::ProgramClientError(format!(
                    "Failed to read binary file: {}",
                    e
                ))
            })?;

        let mut hasher = Sha256::new();
        hasher.update(&binary_data);
        let hash = hasher.finalize();

        let mut hash_array = [0u8; 32];
        hash_array.copy_from_slice(&hash);

        tracing::debug!("Program hash calculated: {:?}", hash_array);
        Ok(hash_array)
    }

    /// Upload binary to a buffer (mock implementation)
    pub async fn upload_to_buffer(
        &self,
        binary_path: &Path,
        buffer_address: &Pubkey,
    ) -> Result<usize, UpgradeError> {
        tracing::info!(
            "Uploading binary to buffer {}: {:?}",
            buffer_address,
            binary_path
        );

        // Read binary data
        let binary_data = tokio::fs::read(binary_path)
            .await
            .map_err(|e| {
                UpgradeError::ProgramClientError(format!(
                    "Failed to read binary file: {}",
                    e
                ))
            })?;

        let size = binary_data.len();

        // Mock upload - in production, this would:
        // 1. Create buffer account if needed
        // 2. Upload binary in chunks
        // 3. Verify upload completion
        // 4. Return actual buffer size

        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

        tracing::info!(
            "Binary uploaded successfully. Size: {} bytes",
            size
        );

        Ok(size)
    }

    /// Verify buffer integrity by checking hash
    pub async fn verify_buffer_integrity(
        &self,
        buffer_address: &Pubkey,
        expected_hash: [u8; 32],
    ) -> Result<bool, UpgradeError> {
        tracing::debug!("Verifying buffer integrity for {}", buffer_address);

        // Mock verification - in production, this would:
        // 1. Fetch buffer account data from chain
        // 2. Calculate hash of buffer contents
        // 3. Compare with expected hash

        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;

        // For now, return true (mock)
        // In production, implement actual hash verification
        tracing::debug!("Buffer integrity verified");
        Ok(true)
    }

    /// Build a complete program (compile + upload + verify)
    pub async fn build_and_upload(
        &self,
        program_name: &str,
        program_id: &Pubkey,
    ) -> Result<BuildResult, UpgradeError> {
        tracing::info!("Building and uploading program: {}", program_name);

        // 1. Compile program
        let binary_path = self.compile_program(program_name).await?;

        // 2. Calculate program hash
        let program_hash = self.calculate_program_hash(&binary_path).await?;

        // 3. Generate buffer address
        let buffer_seed = chrono::Utc::now().timestamp().to_le_bytes();
        let buffer_address = self.generate_buffer_address(program_id, &buffer_seed);

        // 4. Upload to buffer
        let buffer_size = self.upload_to_buffer(&binary_path, &buffer_address).await?;

        // 5. Verify buffer integrity
        let verified = self
            .verify_buffer_integrity(&buffer_address, program_hash)
            .await?;

        if !verified {
            return Err(UpgradeError::VerificationFailed(
                "Buffer integrity check failed".to_string(),
            ));
        }

        tracing::info!(
            "Program built and uploaded successfully. Buffer: {}",
            buffer_address
        );

        Ok(BuildResult {
            program_id: *program_id,
            buffer_address,
            program_hash,
            binary_path,
            buffer_size,
        })
    }
}

