//! Secure secret management for UDS
//! 
//! This module handles capturing, encrypting, and managing sensitive information
//! including SSH keys, GPG keys, credentials, and other secrets using age encryption.

use crate::config::UdsConfig;
use crate::error::{UdsError, UdsResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tokio::fs;
use sha2::{Sha256, Digest};

// Age encryption imports
use age::{
    x25519::{Identity, Recipient},
    armor::{ArmoredReader, ArmoredWriter},
    Decryptor, Encryptor,
};

/// Secret type enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SecretType {
    SSH,
    GPG,
    AWS,
    GCloud,
    Docker,
    Git,
    Environment,
    Custom(String),
}

/// Secret information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Secret {
    /// Secret type
    pub secret_type: SecretType,
    
    /// Secret name/identifier
    pub name: String,
    
    /// Secret content (encrypted)
    pub content: Vec<u8>,
    
    /// Original file path
    pub original_path: PathBuf,
    
    /// File permissions (octal string)
    pub permissions: String,
    
    /// Secret metadata
    pub metadata: HashMap<String, String>,
    
    /// When this secret was captured
    pub captured_at: chrono::DateTime<chrono::Utc>,
    
    /// Secret checksum
    pub checksum: String,
}

/// Vault metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultMetadata {
    /// Vault version
    pub version: String,
    
    /// Creation timestamp
    pub created_at: chrono::DateTime<chrono::Utc>,
    
    /// Last modified timestamp
    pub modified_at: chrono::DateTime<chrono::Utc>,
    
    /// Vault description
    pub description: Option<String>,
    
    /// Encryption algorithm used
    pub encryption_algorithm: String,
    
    /// Key identifier (if using keyring)
    pub key_identifier: Option<String>,
    
    /// Total number of secrets
    pub secret_count: usize,
    
    /// Total size of encrypted data (bytes)
    pub total_size_bytes: u64,
    
    /// Vault checksum
    pub checksum: String,
}

/// Encrypted vault bundle
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedVault {
    /// Vault metadata
    pub metadata: VaultMetadata,
    
    /// Encrypted secrets bundle
    pub encrypted_data: Vec<u8>,
    
    /// Vault signature (for integrity verification)
    pub signature: Option<String>,
}

/// Vault capture result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultCaptureResult {
    /// Number of secrets captured
    pub count: usize,
    
    /// Total size of captured data (bytes)
    pub total_size_bytes: u64,
    
    /// List of captured secrets
    pub secrets: Vec<Secret>,
    
    /// Capture duration in milliseconds
    pub duration_ms: u64,
    
    /// Any warnings or errors
    pub warnings: Vec<String>,
    
    /// Output file path
    pub output_file: PathBuf,
}

/// Vault restoration result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultRestoreResult {
    /// Number of secrets restored
    pub count: usize,
    
    /// List of restored secrets
    pub secrets: Vec<Secret>,
    
    /// Restoration duration in milliseconds
    pub duration_ms: u64,
    
    /// Any warnings or errors
    pub warnings: Vec<String>,
}

/// Vault manager interface
pub struct VaultManager {
    config: UdsConfig,
    home_dir: PathBuf,
    vault_dir: PathBuf,
    identity: Option<Identity>,
    recipients: Vec<Recipient>,
    skip_vault: bool,
}

impl VaultManager {
    /// Create a new vault manager instance
    pub fn new(config: UdsConfig) -> UdsResult<Self> {
        let home_dir = dirs::home_dir()
            .ok_or_else(|| PathBuf::from("/tmp"));
        
        let vault_dir = config.data_directory.join("soul/vault");
        
        Ok(Self {
            config,
            home_dir,
            vault_dir,
            identity: None,
            recipients: Vec::new(),
            skip_vault: false,
        })
    }

    /// Create with skip option
    pub fn with_skip_vault(config: UdsConfig, skip_vault: bool) -> UdsResult<Self> {
        let mut manager = Self::new(config)?;
        manager.skip_vault = skip_vault;
        Ok(manager)
    }

    /// Initialize vault - generate or load encryption key
    pub async fn init_vault(&mut self) -> UdsResult<()> {
        if self.skip_vault {
            tracing::info!("Vault is disabled, skipping initialization");
            return Ok(());
        }

        tracing::info!("Initializing vault");

        // Ensure vault directory exists
        fs::create_dir_all(&self.vault_dir).await
            .map_err(|e| UdsError::Io(format!("Failed to create vault directory: {}", e)))?;

        // Try to load existing identity from keyring
        if self.load_identity_from_keyring().await? {
            tracing::info!("Loaded existing vault key from keyring");
            return Ok(());
        }

        // Try to load identity from file
        if self.load_identity_from_file().await? {
            tracing::info!("Loaded existing vault key from file");
            return Ok(());
        }

        // Generate new identity
        tracing::info!("Generating new vault encryption key");
        self.generate_new_identity().await?;

        // Prompt for passphrase
        let passphrase = self.prompt_passphrase().await?;
        
        // Save identity with passphrase
        self.save_identity_with_passphrase(&passphrase).await?;

        tracing::info!("Vault initialization completed");
        Ok(())
    }

    /// Generate new encryption identity
    async fn generate_new_identity(&mut self) -> UdsResult<()> {
        let identity = Identity::generate();
        
        // Store in keyring if available
        if self.save_identity_to_keyring(&identity).await.is_ok() {
            tracing::info!("Saved identity to system keyring");
        }
        
        self.identity = Some(identity);
        Ok(())
    }

    /// Save identity to system keyring
    async fn save_identity_to_keyring(&self, identity: &Identity) -> UdsResult<()> {
        // Try to use keyring crate
        let service = "uds-vault";
        let username = whoami::username().unwrap_or_else(|_| "user".to_string());
        
        let identity_str = identity.to_string();
        
        keyring::Entry::new(service, &username, "identity")
            .set_password(&identity_str)
            .map_err(|e| UdsError::Io(format!("Failed to save to keyring: {}", e)))?;
        
        Ok(())
    }

    /// Load identity from system keyring
    async fn load_identity_from_keyring(&self) -> UdsResult<bool> {
        let service = "uds-vault";
        let username = whoami::username().unwrap_or_else(|_| "user".to_string());
        
        match keyring::Entry::new(service, &username, "identity").get_password() {
            Ok(password) => {
                match Identity::from_str(&password) {
                    Ok(identity) => {
                        self.identity = Some(identity);
                        Ok(true)
                    }
                    Err(e) => {
                        tracing::warn!("Failed to parse identity from keyring: {}", e);
                        Ok(false)
                    }
                }
            }
            Err(keyring::Error::NoEntry) => Ok(false),
            Err(e) => {
                tracing::warn!("Failed to load from keyring: {}", e);
                Ok(false)
            }
        }
    }

    /// Save identity to encrypted file
    async fn save_identity_with_passphrase(&self, passphrase: &str) -> UdsResult<()> {
        let identity = self.identity.as_ref()
            .ok_or_else(|| UdsError::Capture("No identity to save".to_string()))?;
        
        let identity_file = self.vault_dir.join("identity.age");
        
        // Encrypt identity with passphrase
        let encrypted = self.encrypt_with_passphrase(identity.to_string().as_bytes(), passphrase).await?;
        
        fs::write(&identity_file, encrypted).await
            .map_err(|e| UdsError::Io(format!("Failed to write identity file: {}", e)))?;
        
        // Set restrictive permissions
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&identity_file).await?.permissions();
            perms.set_mode(0o600);
            fs::set_permissions(&identity_file, perms).await
                .map_err(|e| UdsError::Io(format!("Failed to set identity file permissions: {}", e)))?;
        }
        
        tracing::info!("Saved encrypted identity to: {:?}", identity_file);
        Ok(())
    }

    /// Load identity from encrypted file
    async fn load_identity_from_file(&self) -> UdsResult<bool> {
        let identity_file = self.vault_dir.join("identity.age");
        
        if !identity_file.exists() {
            return Ok(false);
        }

        let passphrase = self.prompt_passphrase().await?;
        let encrypted = fs::read(&identity_file).await
            .map_err(|e| UdsError::Io(format!("Failed to read identity file: {}", e)))?;
        
        let decrypted = self.decrypt_with_passphrase(&encrypted, &passphrase).await?;
        
        match Identity::from_str(&decrypted) {
            Ok(identity) => {
                self.identity = Some(identity);
                Ok(true)
            }
            Err(e) => {
                tracing::warn!("Failed to parse identity from file: {}", e);
                Ok(false)
            }
        }
    }

    /// Prompt user for passphrase
    async fn prompt_passphrase(&self) -> UdsResult<String> {
        use rpassword::read_password;
        
        println!("🔐 Enter vault passphrase (will be hidden):");
        let passphrase = read_password()
            .map_err(|e| UdsError::Io(format!("Failed to read passphrase: {}", e)))?;
        
        if passphrase.is_empty() {
            return Err(UdsError::Validation("Passphrase cannot be empty".to_string()));
        }
        
        if passphrase.len() < 8 {
            return Err(UdsError::Validation("Passphrase must be at least 8 characters".to_string()));
        }
        
        println!("✅ Passphrase accepted");
        Ok(passphrase)
    }

    /// Capture all secrets from various sources
    pub async fn capture_secrets(&mut self) -> UdsResult<VaultCaptureResult> {
        if self.skip_vault {
            return Ok(VaultCaptureResult {
                count: 0,
                total_size_bytes: 0,
                secrets: vec![],
                duration_ms: 0,
                warnings: vec!["Vault is disabled".to_string()],
                output_file: self.vault_dir.join("secrets.age"),
            });
        }

        let start_time = std::time::Instant::now();
        let mut secrets = Vec::new();
        let mut warnings = Vec::new();
        let mut total_size = 0u64;

        tracing::info!("Starting secret capture");

        // Ensure vault directory exists
        fs::create_dir_all(&self.vault_dir).await
            .map_err(|e| UdsError::Io(format!("Failed to create vault directory: {}", e)))?;

        // Capture SSH keys
        match self.capture_ssh_keys().await {
            Ok(mut ssh_secrets) => {
                total_size += ssh_secrets.iter().map(|s| s.content.len()).sum::<usize>() as u64;
                secrets.append(&mut ssh_secrets);
            }
            Err(e) => {
                warnings.push(format!("Failed to capture SSH keys: {}", e));
            }
        }

        // Capture GPG keys
        match self.capture_gpg_keys().await {
            Ok(mut gpg_secrets) => {
                total_size += gpg_secrets.iter().map(|s| s.content.len()).sum::<usize>() as u64;
                secrets.append(&mut gpg_secrets);
            }
            Err(e) => {
                warnings.push(format!("Failed to capture GPG keys: {}", e));
            }
        }

        // Capture AWS credentials
        match self.capture_aws_credentials().await {
            Ok(mut aws_secrets) => {
                total_size += aws_secrets.iter().map(|s| s.content.len()).sum::<usize>() as u64;
                secrets.append(&mut aws_secrets);
            }
            Err(e) => {
                warnings.push(format!("Failed to capture AWS credentials: {}", e));
            }
        }

        // Capture GCloud credentials
        match self.capture_gcloud_credentials().await {
            Ok(mut gcloud_secrets) => {
                total_size += gcloud_secrets.iter().map(|s| s.content.len()).sum::<usize>() as u64;
                secrets.append(&mut gcloud_secrets);
            }
            Err(e) => {
                warnings.push(format!("Failed to capture GCloud credentials: {}", e));
            }
        }

        // Capture Docker config
        match self.capture_docker_config().await {
            Ok(mut docker_secrets) => {
                total_size += docker_secrets.iter().map(|s| s.content.len()).sum::<usize>() as u64;
                secrets.append(&mut docker_secrets);
            }
            Err(e) => {
                warnings.push(format!("Failed to capture Docker config: {}", e));
            }
        }

        // Capture Git credentials
        match self.capture_git_credentials().await {
            Ok(mut git_secrets) => {
                total_size += git_secrets.iter().map(|s| s.content.len()).sum::<usize>() as u64;
                secrets.append(&mut git_secrets);
            }
            Err(e) => {
                warnings.push(format!("Failed to capture Git credentials: {}", e));
            }
        }

        // Capture environment variables
        match self.capture_environment_secrets().await {
            Ok(mut env_secrets) => {
                total_size += env_secrets.iter().map(|s| s.content.len()).sum::<usize>() as u64;
                secrets.append(&mut env_secrets);
            }
            Err(e) => {
                warnings.push(format!("Failed to capture environment secrets: {}", e));
            }
        }

        let duration = start_time.elapsed().as_millis() as u64;
        
        tracing::info!("Secret capture completed: {} secrets, {} bytes in {} ms", 
                      secrets.len(), total_size, duration);

        Ok(VaultCaptureResult {
            count: secrets.len(),
            total_size_bytes: total_size,
            secrets,
            duration_ms: duration,
            warnings,
            output_file: self.vault_dir.join("secrets.age"),
        })
    }

    /// Capture SSH keys
    async fn capture_ssh_keys(&self) -> UdsResult<Vec<Secret>> {
        let mut secrets = Vec::new();
        let ssh_dir = self.home_dir.join(".ssh");
        
        if !ssh_dir.exists() {
            return Ok(secrets);
        }

        let ssh_files = vec![
            ("id_rsa", "SSH private key"),
            ("id_ed25519", "SSH Ed25519 private key"),
            ("id_ecdsa", "SSH ECDSA private key"),
            ("id_dsa", "SSH DSA private key"),
            ("config", "SSH configuration"),
        ];

        for (filename, description) in ssh_files {
            let file_path = ssh_dir.join(filename);
            
            if !file_path.exists() {
                continue;
            }

            match self.capture_secret_file(&file_path, SecretType::SSH, filename, description).await {
                Ok(secret) => secrets.push(secret),
                Err(e) => tracing::warn!("Failed to capture SSH key {}: {}", filename, e),
            }
        }

        Ok(secrets)
    }

    /// Capture GPG keys
    async fn capture_gpg_keys(&self) -> UdsResult<Vec<Secret>> {
        let mut secrets = Vec::new();

        // Export secret keys
        let output = tokio::process::Command::new("gpg")
            .args(["--export-secret-keys", "--armor"])
            .output()
            .await;

        match output {
            Ok(result) if result.status.success() => {
                let content = result.stdout;
                let checksum = self.calculate_checksum(&content);
                
                let secret = Secret {
                    secret_type: SecretType::GPG,
                    name: "gpg-secret-keys".to_string(),
                    content,
                    original_path: PathBuf::from("gpg-export"),
                    permissions: "600".to_string(),
                    metadata: {
                        let mut meta = HashMap::new();
                        meta.insert("description".to_string(), "GPG secret keys".to_string());
                        meta.insert("export_command".to_string(), "gpg --export-secret-keys --armor".to_string());
                        meta
                    },
                    captured_at: chrono::Utc::now(),
                    checksum,
                };
                
                secrets.push(secret);
            }
            Ok(result) => {
                tracing::warn!("GPG export failed: {}", String::from_utf8_lossy(&result.stderr));
            }
            Err(e) => {
                tracing::warn!("Failed to run gpg command: {}", e);
            }
        }

        Ok(secrets)
    }

    /// Capture AWS credentials
    async fn capture_aws_credentials(&self) -> UdsResult<Vec<Secret>> {
        let mut secrets = Vec::new();
        let aws_dir = self.home_dir.join(".aws");
        
        if !aws_dir.exists() {
            return Ok(secrets);
        }

        let credentials_file = aws_dir.join("credentials");
        if credentials_file.exists() {
            match self.capture_secret_file(&credentials_file, SecretType::AWS, "credentials", "AWS credentials").await {
                Ok(secret) => secrets.push(secret),
                Err(e) => tracing::warn!("Failed to capture AWS credentials: {}", e),
            }
        }

        let config_dir = aws_dir.join("config");
        if config_dir.exists() {
            match self.capture_secret_file(&config_dir, SecretType::AWS, "config", "AWS config").await {
                Ok(secret) => secrets.push(secret),
                Err(e) => tracing::warn!("Failed to capture AWS config: {}", e),
            }
        }

        Ok(secrets)
    }

    /// Capture GCloud credentials
    async fn capture_gcloud_credentials(&self) -> UdsResult<Vec<Secret>> {
        let mut secrets = Vec::new();
        let gcloud_dir = self.home_dir.join(".config/gcloud");
        
        if !gcloud_dir.exists() {
            return Ok(secrets);
        }

        // Capture credentials file
        let credentials_file = gcloud_dir.join("application_default_credentials.json");
        if credentials_file.exists() {
            match self.capture_secret_file(&credentials_file, SecretType::GCloud, "credentials", "GCloud credentials").await {
                Ok(secret) => secrets.push(secret),
                Err(e) => tracing::warn!("Failed to capture GCloud credentials: {}", e),
            }
        }

        // Capture ADC directory
        let adc_dir = gcloud_dir.join("adc");
        if adc_dir.exists() {
            match self.capture_directory_recursive(&adc_dir, SecretType::GCloud).await {
                Ok(mut adc_secrets) => secrets.append(&mut adc_secrets),
                Err(e) => tracing::warn!("Failed to capture GCloud ADC: {}", e),
            }
        }

        Ok(secrets)
    }

    /// Capture Docker configuration
    async fn capture_docker_config(&self) -> UdsResult<Vec<Secret>> {
        let mut secrets = Vec::new();
        let docker_dir = self.home_dir.join(".docker");
        
        if !docker_dir.exists() {
            return Ok(secrets);
        }

        let config_file = docker_dir.join("config.json");
        if config_file.exists() {
            match self.capture_secret_file(&config_file, SecretType::Docker, "config", "Docker config").await {
                Ok(secret) => secrets.push(secret),
                Err(e) => secrets.push(secret),
            }
        }

        Ok(secrets)
    }

    /// Capture Git credentials
    async fn capture_git_credentials(&self) -> UdsResult<Vec<Secret>> {
        let mut secrets = Vec::new();
        
        // Global git credentials
        let global_credentials = self.home_dir.join(".git-credentials");
        if global_credentials.exists() {
            match self.capture_secret_file(&global_credentials, SecretType::Git, "git-credentials", "Global Git credentials").await {
                Ok(secret) => secrets.push(secret),
                Err(e) => tracing::warn!("Failed to capture global Git credentials: {}", e),
            }
        }

        // Local git credentials in repositories
        let git_repos = self.find_git_repositories().await?;
        for repo_path in git_repos {
            let credentials_file = repo_path.join(".git-credentials");
            if credentials_file.exists() {
                let repo_name = repo_path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown");
                
                match self.capture_secret_file(&credentials_file, SecretType::Git, &format!("git-credentials-{}", repo_name), &format!("Git credentials for {}", repo_name)).await {
                    Ok(secret) => secrets.push(secret),
                    Err(e) => tracing::warn!("Failed to capture Git credentials for {}: {}", repo_name, e),
                }
            }
        }

        Ok(secrets)
    }

    /// Capture environment variables
    async fn capture_environment_secrets(&self) -> UdsVec<Secret>> {
        let mut secrets = Vec::new();
        
        // Environment variables to capture
        let env_vars = vec![
            "AWS_ACCESS_KEY_ID",
            "AWS_SECRET_ACCESS_KEY",
            "AWS_SESSION_TOKEN",
            "GOOGLE_APPLICATION_CREDENTIALS",
            "GITHUB_TOKEN",
            "GITLAB_TOKEN",
            "DOCKER_HUB_TOKEN",
            "KUBECONFIG",
            "DATABASE_URL",
            "API_KEY",
            "SECRET_KEY",
            "PASSWORD",
            "TOKEN",
        ];

        for var_name in env_vars {
            if let Ok(value) = std::env::var(var_name) {
                let content = format!("{}={}", var_name, value);
                let checksum = self.calculate_checksum(content.as_bytes());
                
                let secret = Secret {
                    secret_type: SecretType::Environment,
                    name: var_name.to_string(),
                    content: content.as_bytes().to_vec(),
                    original_path: PathBuf::from("environment"),
                    permissions: "600".to_string(),
                    metadata: {
                        let mut meta = HashMap::new();
                        meta.insert("source".to_string(), "environment".to_string());
                        meta
                    },
                    captured_at: chrono::Utc::now(),
                    checksum,
                };
                
                secrets.push(secret);
            }
        }

        Ok(secrets)
    }

    /// Encrypt secrets bundle
    pub async fn encrypt_bundle(&self, secrets: &[Secret]) -> UdsResult<Vec<u8>> {
        if self.skip_vault {
            return Err(UdsError::Capture("Vault is disabled".to_string()));
        }

        if self.identity.is_none() {
            return Err(UdsError::Capture("Vault not initialized".to_string()));
        }

        tracing::info!("Encrypting secrets bundle with {} secrets", secrets.len());

        // Create metadata
        let metadata = VaultMetadata {
            version: "1.0".to_string(),
            created_at: chrono::Utc::now(),
            modified_at: chrono::Utc::now(),
            description: Some("UDS encrypted vault bundle".to_string()),
            encryption_algorithm: "age".to_string(),
            key_identifier: None,
            secret_count: secrets.len(),
            total_size_bytes: secrets.iter().map(|s| s.content.len()).sum::<usize>() as u64,
            checksum: String::new(), // Will be calculated
        };

        // Serialize secrets
        let secrets_json = serde_json::to_string(secrets)
            .map_err(|e| UdsError::Serialization(format!("Failed to serialize secrets: {}", e)))?;

        // Create bundle
        let bundle = format!("{}\n{}", serde_json::to_string(&metadata)?, secrets_json);
        let bundle_bytes = bundle.as_bytes();

        // Calculate checksum
        let checksum = self.calculate_checksum(bundle_bytes);

        // Update metadata with checksum
        let mut updated_metadata = metadata;
        updated_metadata.checksum = checksum.clone();

        // Create final bundle
        let final_bundle = format!("{}\n{}", serde_json::to_string(&updated_metadata)?, secrets_json);

        // Encrypt with age
        let encrypted = self.encrypt_with_identity(final_bundle.as_bytes()).await?;

        tracing::debug!("Encrypted bundle size: {} bytes", encrypted.len());
        Ok(encrypted)
    }

    /// Restore secrets from encrypted bundle
    pub async fn restore_secrets(&self) -> UdsResult<VaultRestoreResult> {
        if self.skip_vault {
            return Ok(VaultRestoreResult {
                count: 0,
                secrets: vec![],
                duration_ms: 0,
                warnings: vec!["Vault is disabled".to_string()],
            });
        }

        let start_time = std::time::Instant::now();
        let mut secrets = Vec::new();
        let mut warnings = Vec::new();

        let vault_file = self.vault_dir.join("secrets.age");
        if !vault_file.exists() {
            return Err(UdsError::Capture("Vault file not found".to_string()));
        }

        tracing::info!("Restoring secrets from vault");

        // Read encrypted vault
        let encrypted = fs::read(&vault_file).await
            .map_err(|e| UdsError::Io(format!("Failed to read vault file: {}", e)))?;

        // Decrypt vault
        let decrypted = self.decrypt_with_identity(&encrypted).await?;
        
        // Parse vault
        let vault: EncryptedVault = serde_json::from_str(&decrypted)
            .map_err(|e| UdsError::Serialization(format!("Failed to parse vault: {}", e)))?;

        // Verify integrity
        let calculated_checksum = self.calculate_checksum(&decrypted);
        if calculated_checksum != vault.metadata.checksum {
            warnings.push("Vault integrity check failed".to_string());
        }

        // Extract secrets from bundle
        let bundle_start = decrypted.find('{').unwrap_or(0);
        let bundle_content = &decrypted[bundle_start..];
        
        let bundle_secrets: Vec<Secret> = serde_json::from_str(bundle_content)
            .map_err(|e| UdsError::Serialization(format!("Failed to parse secrets: {}", e)))?;

        // Restore each secret
        for secret in bundle_secrets {
            match self.restore_secret(&secret).await {
                Ok(_) => {
                    tracing::debug!("Restored secret: {}", secret.name);
                }
                Err(e) => {
                    warnings.push(format!("Failed to restore secret {}: {}", secret.name, e));
                }
            }
        }

        let duration = start_time.elapsed().as_millis() as u64;
        
        tracing::info!("Secret restoration completed: {} secrets in {} ms", secrets.len(), duration);

        Ok(VaultRestoreResult {
            count: secrets.len(),
            secrets,
            duration_ms: duration,
            warnings,
        })
    }

    /// Check if vault is encrypted
    pub async fn is_encrypted(&self) -> bool {
        let vault_file = self.vault_dir.join("secrets.age");
        vault_file.exists()
    }

    /// Get last backup time
    pub async fn last_backup_time(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        let vault_file = self.vault_file.join("secrets.age");
        if !vault_file.exists() {
            return None;
        }

        let metadata = fs::metadata(&vault_file).await.ok()?;
        metadata.modified().ok().map(|time| time.into())
    }

    /// Get vault directory
    pub fn vault_dir(&self) -> &PathBuf {
        &self.vault_dir
    }

    /// Helper methods
    async fn capture_secret_file(&self, file_path: &Path, secret_type: SecretType, name: &str, description: &str) -> UdsResult<Secret> {
        let content = fs::read(file_path).await
            .map_err(|e| UdsError::Io(format!("Failed to read secret file: {}", e)))?;
        
        let checksum = self.calculate_checksum(&content);
        let permissions = self.get_file_permissions(file_path).await?;
        
        Ok(Secret {
            secret_type,
            name: name.to_string(),
            content,
            original_path: file_path.to_path_buf(),
            permissions,
            metadata: {
                let mut meta = HashMap::new();
                meta.insert("description".to_string(), description.to_string());
                meta
            },
            captured_at: chrono::Utc::now(),
            checksum,
        })
    }

    async fn capture_directory_recursive(&self, dir_path: &Path, secret_type: SecretType) -> UdsResult<Vec<Secret>> {
        let mut secrets = Vec::new();
        
        let mut entries = fs::read_dir(dir_path).await?;
        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            
            if path.is_dir() {
                match self.capture_directory_recursive(&path, secret_type).await {
                    Ok(mut dir_secrets) => secrets.append(&mut dir_secrets),
                    Err(e) => tracing::warn!("Failed to capture directory {}: {}", path.display(), e),
                }
            } else {
                let filename = path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown");
                
                match self.capture_secret_file(&path, secret_type.clone(), filename, &format!("File from {}", dir_path.display())).await {
                    Ok(secret) => secrets.push(secret),
                    Err(e) => tracing::warn!("Failed to capture file {}: {}", path.display(), e),
                }
            }
        }
        
        Ok(secrets)
    }

    fn find_git_repositories(&self) -> UdsResult<Vec<PathBuf>> {
        let mut repos = Vec::new();
        
        // Search common locations for git repositories
        let search_paths = vec![
            self.home_dir.join("Projects"),
            self.home_dir.join("projects"),
            self.home_dir.join("work"),
            self.home_dir.join("src"),
            self.home_dir.join("git"),
        ];

        for search_path in search_paths {
            if !search_path.exists() {
                continue;
            }

            let mut entries = std::fs::read_dir(&search_path)?;
            while let Some(entry) = entries.next() {
                let path = entry.path();
                if path.is_dir() {
                    let git_dir = path.join(".git");
                    if git_dir.exists() {
                        repos.push(path);
                    }
                }
            }
        }

        Ok(repos)
    }

    async fn restore_secret(&self, secret: &Secret) -> UdsResult<()> {
        let target_path = &secret.original_path;
        
        // Ensure parent directory exists
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent).await
                .map_err(|e| UdsError::Io(format!("Failed to create parent directory: {}", e)))?;
        }

        // Write secret content
        fs::write(target_path, &secret.content).await
            .map_err(|e| UdsError::Io(format!("Failed to write secret: {}", e)))?;

        // Set permissions for sensitive files
        if matches!(secret.secret_type, SecretType::SSH | SecretType::GPG) {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = u32::from_str_radix(&secret.permissions, 8)
                    .map_err(|e| UdsError::Validation(format!("Invalid permission format: {}", e)))?;
                let mut perms = fs::metadata(target_path).await?.permissions();
                perms.set_mode(mode);
                fs::set_permissions(target_path, perms).await
                    .map_err(|e| UdsError::Io(format!("Failed to set permissions: {}", e)))?;
            }
        }

        Ok(())
    }

    async fn get_file_permissions(&self, path: &Path) -> UdsResult<String> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let metadata = fs::metadata(path).await
                .map_err(|e| UdsError::Io(format!("Failed to get file metadata: {}", e)))?;
            Ok(format!("{:o}", metadata.permissions().mode() & 0o777))
        }
        #[cfg(not(unix))]
        {
            Ok("default".to_string())
        }
    }

    fn calculate_checksum(&self, data: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(data);
        format!("{:x}", hasher.finalize())
    }

    async fn encrypt_with_identity(&self, data: &[u8]) -> UdsResult<Vec<u8>> {
        let identity = self.identity.as_ref()
            .ok_or_else(|| Uds::Capture("No identity available for encryption".to_string()))?;
        
        let mut encryptor = Encryptor::with_recipients(vec![identity.to_public()]);
        let mut writer = ArmoredWriter::wrap_output(&mut encryptor);
        
        writer.write_all(data)
            .map_err(|e| UdsError::Io(format!("Failed to write to encryptor: {}", e)))?;
        
        writer.finish()
            .map_err(|e| UdsError::Io(format!("Failed to finish encryption: {}", e)))?;
        
        Ok(encryptor.into_output())
    }

    async fn encrypt_with_passphrase(&self, data: &[u8], passphrase: &str) -> UdsVec<u8>> {
        let recipient = Recipient::from_passphrase(passphrase);
        let mut encryptor = Encryptor::with_recipients(vec![recipient]);
        let mut writer = ArmoredWriter::wrap_output(&mut encryptor);
        
        writer.write_all(data)
            .map_err(|e| UdsError::Io(format!("Failed to write to encryptor: {}", e)))?;
        
        writer.finish()
            .map_err(|e| UdsError::Io(format!("Failed to finish encryption: {}", e)))?;
        
        Ok(encryptor.into_output())
    }

    async fn decrypt_with_identity(&self, data: &[u8]) -> UdsResult<String> {
        let identity = self.identity.as_ref()
            .ok_or_else(|| UdsError::Capture("No identity available for decryption".to_string()))?;
        
        let reader = ArmoredReader::new(data);
        let decryptor = Decryptor::new(reader, identity)?;
        
        let mut decrypted = String::new();
        decryptor.read_to_string(&mut decrypted)
            .map_err(|e| UdsError::Io(format!("Failed to decrypt: {}", e)))?;
        
        Ok(decrypted)
    }

    async fn decrypt_with_passphrase(&self, data: &[u8], passphrase: &str) -> UdsResult<String> {
        let recipient = Recipient::from_passphrase(passphrase);
        let reader = ArmoredReader::new(data);
        let decryptor = Decryptor::new(reader, recipient)?;
        
        let mut decrypted = String::new();
        decryptor.read_to_string(&mut decrypted)
            .map_err(|e| UdsError::Io(format!("Failed to decrypt: {}", e)))?;
        
        Ok(decrypted)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_vault_creation() {
        let config = UdsConfig::default();
        let vault = VaultManager::new(config).unwrap();
        
        assert!(vault.vault_dir().ends_with("soul/vault"));
    }

    #[test]
    fn test_secret_serialization() {
        let secret = Secret {
            secret_type: SecretType::SSH,
            name: "test-key".to_string(),
            content: b"test-content".to_vec(),
            original_path: PathBuf::from("/test/path"),
            permissions: "600".to_string(),
            metadata: HashMap::new(),
            captured_at: chrono::Utc::now(),
            checksum: "test-checksum".to_string(),
        };

        let json = serde_json::to_string(&secret).unwrap();
        let parsed: Secret = serde_json::from_str(&json).unwrap();
        assert_eq!(secret.secret_type, parsed.secret_type);
        assert_eq!(secret.name, parsed.name);
    }

    #[test]
    fn test_vault_metadata_serialization() {
        let metadata = VaultMetadata {
            version: "1.0".to_string(),
            created_at: chrono::Utc::now(),
            modified_at: chrono::Utc::now(),
            description: Some("Test vault".to_string()),
            encryption_algorithm: "age".to_string(),
            key_identifier: None,
            secret_count: 5,
            total_size_bytes: 1024,
            checksum: "test-checksum".to_string(),
        };

        let json = serde_json::to_string(&metadata).unwrap();
        let parsed: VaultMetadata = serde_json::from_str(&json).unwrap();
        assert_eq!(metadata.version, parsed.version);
        assert_eq!(metadata.secret_count, parsed.secret_count);
    }

    #[test]
    fn test_checksum_calculation() {
        let vault = VaultManager::new(UdsConfig::default()).unwrap();
        let data = b"test data";
        let checksum = vault.calculate_checksum(data);
        assert_eq!(checksum.len(), 64); // SHA-256 hash length
    }
}
