//! Vault capture functionality for UDS
//! 
//! This module handles capturing and encrypting sensitive information,
//! including passwords, SSH keys, GPG keys, and other secrets.

use crate::config::UdsConfig;
use crate::error::{UdsError, UdsResult};
use serde::{Deserialize, Serialize};
use age::{
    armor::{ArmoredReader, ArmoredWriter},
    Decryptor, Encryptor,
};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use tokio::fs;

/// Encrypted vault structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedVault {
    /// Vault metadata
    pub metadata: VaultMetadata,
    
    /// Encrypted secrets
    pub secrets: Vec<EncryptedSecret>,
    
    /// Vault checksum for integrity verification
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
    
    /// Key derivation parameters
    pub key_derivation: KeyDerivationParams,
    
    /// System information at time of capture
    pub system_info: SystemInfo,
}

/// Key derivation parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyDerivationParams {
    /// Algorithm used
    pub algorithm: String,
    
    /// Salt (hex encoded)
    pub salt: String,
    
    /// Number of iterations
    pub iterations: u32,
    
    /// Memory limit (in bytes)
    pub memory_limit: Option<u64>,
}

/// System information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    /// Hostname
    pub hostname: Option<String>,
    
    /// Username
    pub username: Option<String>,
    
    /// Distribution
    pub distribution: Option<String>,
    
    /// Architecture
    pub architecture: String,
    
    /// UDS version
    pub uds_version: String,
}

/// Encrypted secret
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedSecret {
    /// Secret identifier
    pub id: String,
    
    /// Secret type
    pub secret_type: SecretType,
    
    /// Secret name/description
    pub name: String,
    
    /// Encrypted data (base64 encoded)
    pub encrypted_data: String,
    
    /// Nonce used for encryption
    pub nonce: String,
    
    /// Tags for categorization
    pub tags: Vec<String>,
    
    /// Original file path (if applicable)
    pub original_path: Option<PathBuf>,
    
    /// Permissions of original file
    pub permissions: Option<String>,
    
    /// Creation timestamp
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// Secret type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SecretType {
    /// SSH private key
    SshPrivateKey,
    /// SSH public key
    SshPublicKey,
    /// SSH configuration
    SshConfig,
    /// GPG private key
    GpgPrivateKey,
    /// GPG public key
    GpgPublicKey,
    /// GPG configuration
    GpgConfig,
    /// Password file
    PasswordFile,
    /// Environment variable
    EnvironmentVariable,
    /// Certificate
    Certificate,
    /// Private key (generic)
    PrivateKey,
    /// API key/token
    ApiKey,
    /// Database credentials
    DatabaseCredentials,
    /// Custom secret
    Custom(String),
}

/// Vault capture result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultCaptureResult {
    /// Number of secrets encrypted
    pub secret_count: usize,
    
    /// Types of secrets captured
    pub secret_types: Vec<String>,
    
    /// Encryption algorithm used
    pub encryption_algorithm: String,
    
    /// Capture duration in milliseconds
    pub duration_ms: u64,
    
    /// Output file path
    pub output_file: PathBuf,
}

/// Vault capture interface
pub struct VaultCapture {
    config: UdsConfig,
    encryption_key: Option<Vec<u8>>,
}

impl VaultCapture {
    /// Create a new vault capture instance
    pub fn new(config: UdsConfig) -> Self {
        Self {
            config,
            encryption_key: None,
        }
    }

    /// Set encryption key
    pub fn set_encryption_key(&mut self, key: Vec<u8>) {
        self.encryption_key = Some(key);
    }

    /// Generate or load encryption key
    pub async fn setup_encryption(&mut self) -> UdsResult<()> {
        if self.encryption_key.is_none() {
            if let Some(key_file) = &self.config.encryption.key_file {
                if key_file.exists() {
                    self.encryption_key = Some(self.load_key_from_file(key_file).await?);
                } else {
                    self.encryption_key = Some(self.generate_encryption_key()?);
                    self.save_key_to_file(key_file, &self.encryption_key.as_ref().unwrap()).await?;
                }
            } else {
                self.encryption_key = Some(self.generate_encryption_key()?);
            }
        }
        Ok(())
    }

    /// Generate encryption key
    fn generate_encryption_key(&self) -> UdsResult<Vec<u8>> {
        use rand::RngCore;
        let mut key = vec![0u8; 32]; // 256-bit key
        rand::thread_rng().fill_bytes(&mut key);
        Ok(key)
    }

    /// Load encryption key from file
    async fn load_key_from_file(&self, key_file: &Path) -> UdsResult<Vec<u8>> {
        let content = fs::read_to_string(key_file).await
            .map_err(|e| UdsError::Io(format!("Failed to read key file: {}", e)))?;
        
        // Decode base64 if needed
        let key = base64::decode(content.trim())
            .map_err(|e| UdsError::Encryption(format!("Failed to decode key: {}", e)))?;
        
        Ok(key)
    }

    /// Save encryption key to file
    async fn save_key_to_file(&self, key_file: &Path, key: &[u8]) -> UdsResult<()> {
        let encoded = base64::encode(key);
        
        // Ensure parent directory exists
        if let Some(parent) = key_file.parent() {
            fs::create_dir_all(parent).await
                .map_err(|e| UdsError::Io(format!("Failed to create key directory: {}", e)))?;
        }
        
        fs::write(key_file, encoded).await
            .map_err(|e| UdsError::Io(format!("Failed to write key file: {}", e)))?;
        
        // Set restrictive permissions
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(key_file).await?.permissions();
            perms.set_mode(0o600); // rw-------
            fs::set_permissions(key_file, perms).await
                .map_err(|e| UdsError::Io(format!("Failed to set key file permissions: {}", e)))?;
        }
        
        Ok(())
    }

    /// Capture and encrypt all secrets
    pub async fn capture(&mut self) -> UdsResult<VaultCaptureResult> {
        let start_time = std::time::Instant::now();
        
        tracing::info!("Starting vault capture");

        self.setup_encryption().await?;
        
        let mut secrets = Vec::new();
        let mut secret_types = std::collections::HashSet::new();

        // Capture SSH keys and config
        self.capture_ssh_secrets(&mut secrets).await?;
        secret_types.insert("ssh".to_string());

        // Capture GPG keys and config
        self.capture_gpg_secrets(&mut secrets).await?;
        secret_types.insert("gpg".to_string());

        // Capture password files
        self.capture_password_files(&mut secrets).await?;
        secret_types.insert("passwords".to_string());

        // Capture environment variables
        self.capture_environment_secrets(&mut secrets).await?;
        secret_types.insert("environment".to_string());

        // Capture certificates
        self.capture_certificates(&mut secrets).await?;
        secret_types.insert("certificates".to_string());

        // Create vault
        let vault = self.create_vault(secrets).await?;
        
        // Save encrypted vault
        let output_file = self.save_vault(&vault).await?;

        let duration = start_time.elapsed().as_millis() as u64;

        tracing::info!("Vault capture completed: {} secrets in {} ms", vault.secrets.len(), duration);

        Ok(VaultCaptureResult {
            secret_count: vault.secrets.len(),
            secret_types: secret_types.into_iter().collect(),
            encryption_algorithm: vault.metadata.encryption_algorithm.clone(),
            duration_ms: duration,
            output_file,
        })
    }

    /// Capture SSH keys and configuration
    async fn capture_ssh_secrets(&self, secrets: &mut Vec<EncryptedSecret>) -> UdsResult<()> {
        let home_dir = dirs::home_dir().ok_or_else(|| UdsError::Capture("Could not determine home directory".to_string()))?;
        let ssh_dir = home_dir.join(".ssh");

        if !ssh_dir.exists() {
            return Ok(());
        }

        // Capture SSH private keys
        for entry in std::fs::read_dir(&ssh_dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                if filename.starts_with("id_") && !filename.ends_with(".pub") {
                    if let Ok(content) = fs::read(&path).await {
                        let encrypted = self.encrypt_data(&content).await?;
                        let secret = EncryptedSecret {
                            id: uuid::Uuid::new_v4().to_string(),
                            secret_type: SecretType::SshPrivateKey,
                            name: filename.to_string(),
                            encrypted_data: base64::encode(&encrypted),
                            nonce: self.generate_nonce(),
                            tags: vec!["ssh".to_string(), "private-key".to_string()],
                            original_path: Some(path.clone()),
                            permissions: self.get_file_permissions(&path).await?,
                            created_at: chrono::Utc::now(),
                        };
                        secrets.push(secret);
                    }
                }
            }
        }

        // Capture SSH public keys
        for entry in std::fs::read_dir(&ssh_dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if let Some(filename) = path.file_name().and_then(|n| n.to_str()) {
                if filename.starts_with("id_") && filename.ends_with(".pub") {
                    if let Ok(content) = fs::read_to_string(&path).await {
                        let encrypted = self.encrypt_data(content.as_bytes()).await?;
                        let secret = EncryptedSecret {
                            id: uuid::Uuid::new_v4().to_string(),
                            secret_type: SecretType::SshPublicKey,
                            name: filename.to_string(),
                            encrypted_data: base64::encode(&encrypted),
                            nonce: self.generate_nonce(),
                            tags: vec!["ssh".to_string(), "public-key".to_string()],
                            original_path: Some(path.clone()),
                            permissions: self.get_file_permissions(&path).await?,
                            created_at: chrono::Utc::now(),
                        };
                        secrets.push(secret);
                    }
                }
            }
        }

        // Capture SSH config
        let config_file = ssh_dir.join("config");
        if config_file.exists() {
            if let Ok(content) = fs::read_to_string(&config_file).await {
                let encrypted = self.encrypt_data(content.as_bytes()).await?;
                let secret = EncryptedSecret {
                    id: uuid::Uuid::new_v4().to_string(),
                    secret_type: SecretType::SshConfig,
                    name: "config".to_string(),
                    encrypted_data: base64::encode(&encrypted),
                    nonce: self.generate_nonce(),
                    tags: vec!["ssh".to_string(), "config".to_string()],
                    original_path: Some(config_file.clone()),
                    permissions: self.get_file_permissions(&config_file).await?,
                    created_at: chrono::Utc::now(),
                };
                secrets.push(secret);
            }
        }

        Ok(())
    }

    /// Capture GPG keys and configuration
    async fn capture_gpg_secrets(&self, secrets: &mut Vec<EncryptedSecret>) -> UdsResult<()> {
        let home_dir = dirs::home_dir().ok_or_else(|| UdsError::Capture("Could not determine home directory".to_string()))?;
        let gpg_dir = home_dir.join(".gnupg");

        if !gpg_dir.exists() {
            return Ok(());
        }

        // Capture private keys
        let private_keys_dir = gpg_dir.join("private-keys-v1.d");
        if private_keys_dir.exists() {
            for entry in std::fs::read_dir(&private_keys_dir)? {
                let entry = entry?;
                let path = entry.path();
                
                if let Ok(content) = fs::read(&path).await {
                    let encrypted = self.encrypt_data(&content).await?;
                    let secret = EncryptedSecret {
                        id: uuid::Uuid::new_v4().to_string(),
                        secret_type: SecretType::GpgPrivateKey,
                        name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                        encrypted_data: base64::encode(&encrypted),
                        nonce: self.generate_nonce(),
                        tags: vec!["gpg".to_string(), "private-key".to_string()],
                        original_path: Some(path.clone()),
                        permissions: self.get_file_permissions(&path).await?,
                        created_at: chrono::Utc::now(),
                    };
                    secrets.push(secret);
                }
            }
        }

        // Capture GPG config
        let gpg_conf = gpg_dir.join("gpg.conf");
        if gpg_conf.exists() {
            if let Ok(content) = fs::read_to_string(&gpg_conf).await {
                let encrypted = self.encrypt_data(content.as_bytes()).await?;
                let secret = EncryptedSecret {
                    id: uuid::Uuid::new_v4().to_string(),
                    secret_type: SecretType::GpgConfig,
                    name: "gpg.conf".to_string(),
                    encrypted_data: base64::encode(&encrypted),
                    nonce: self.generate_nonce(),
                    tags: vec!["gpg".to_string(), "config".to_string()],
                    original_path: Some(gpg_conf.clone()),
                    permissions: self.get_file_permissions(&gpg_conf).await?,
                    created_at: chrono::Utc::now(),
                };
                secrets.push(secret);
            }
        }

        Ok(())
    }

    /// Capture password files
    async fn capture_password_files(&self, secrets: &mut Vec<EncryptedSecret>) -> UdsResult<()> {
        let home_dir = dirs::home_dir().ok_or_else(|| UdsError::Capture("Could not determine home directory".to_string()))?;

        // Common password files
        let password_files = vec![
            home_dir.join(".aws/credentials"),
            home_dir.join(".docker/config.json"),
            home_dir.join(".config/gcloud/application_default_credentials.json"),
            home_dir.join(".netrc"),
        ];

        for file_path in password_files {
            if file_path.exists() {
                if let Ok(content) = fs::read_to_string(&file_path).await {
                    let encrypted = self.encrypt_data(content.as_bytes()).await?;
                    let secret = EncryptedSecret {
                        id: uuid::Uuid::new_v4().to_string(),
                        secret_type: SecretType::PasswordFile,
                        name: file_path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                        encrypted_data: base64::encode(&encrypted),
                        nonce: self.generate_nonce(),
                        tags: vec!["password".to_string(), "credentials".to_string()],
                        original_path: Some(file_path.clone()),
                        permissions: self.get_file_permissions(&file_path).await?,
                        created_at: chrono::Utc::now(),
                    };
                    secrets.push(secret);
                }
            }
        }

        Ok(())
    }

    /// Capture environment variables
    async fn capture_environment_secrets(&self, secrets: &mut Vec<EncryptedSecret>) -> UdsResult<()> {
        let sensitive_vars = vec![
            "AWS_ACCESS_KEY_ID",
            "AWS_SECRET_ACCESS_KEY",
            "AWS_SESSION_TOKEN",
            "GOOGLE_APPLICATION_CREDENTIALS",
            "DATABASE_URL",
            "API_KEY",
            "SECRET_KEY",
            "TOKEN",
            "PASSWORD",
        ];

        for var_name in sensitive_vars {
            if let Ok(value) = std::env::var(var_name) {
                let encrypted = self.encrypt_data(value.as_bytes()).await?;
                let secret = EncryptedSecret {
                    id: uuid::Uuid::new_v4().to_string(),
                    secret_type: SecretType::EnvironmentVariable,
                    name: var_name.to_string(),
                    encrypted_data: base64::encode(&encrypted),
                    nonce: self.generate_nonce(),
                    tags: vec!["environment".to_string(), "variable".to_string()],
                    original_path: None,
                    permissions: None,
                    created_at: chrono::Utc::now(),
                };
                secrets.push(secret);
            }
        }

        Ok(())
    }

    /// Capture certificates
    async fn capture_certificates(&self, secrets: &mut Vec<EncryptedSecret>) -> UdsResult<()> {
        let home_dir = dirs::home_dir().ok_or_else(|| UdsError::Capture("Could not determine home directory".to_string()))?;

        // Common certificate locations
        let cert_dirs = vec![
            home_dir.join(".local/share/ca-certificates"),
            home_dir.join(".cert"),
            PathBuf::from("/etc/ssl/certs"),
        ];

        for cert_dir in cert_dirs {
            if cert_dir.exists() {
                for entry in std::fs::read_dir(&cert_dir)? {
                    let entry = entry?;
                    let path = entry.path();
                    
                    if let Some(extension) = path.extension().and_then(|e| e.to_str()) {
                        if extension == "crt" || extension == "pem" || extension == "key" {
                            if let Ok(content) = fs::read(&path).await {
                                let secret_type = if extension == "key" {
                                    SecretType::PrivateKey
                                } else {
                                    SecretType::Certificate
                                };

                                let encrypted = self.encrypt_data(&content).await?;
                                let secret = EncryptedSecret {
                                    id: uuid::Uuid::new_v4().to_string(),
                                    secret_type,
                                    name: path.file_name().unwrap_or_default().to_string_lossy().to_string(),
                                    encrypted_data: base64::encode(&encrypted),
                                    nonce: self.generate_nonce(),
                                    tags: vec!["certificate".to_string()],
                                    original_path: Some(path.clone()),
                                    permissions: self.get_file_permissions(&path).await?,
                                    created_at: chrono::Utc::now(),
                                };
                                secrets.push(secret);
                            }
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Encrypt data using age
    async fn encrypt_data(&self, data: &[u8]) -> UdsResult<Vec<u8>> {
        let key = self.encryption_key.as_ref()
            .ok_or_else(|| UdsError::Encryption("Encryption key not set".to_string()))?;

        let encryptor = Encryptor::with_user_passphrase(key);
        let mut encrypted = Vec::new();
        let mut writer = encryptor.wrap_output(ArmoredWriter::wrap_output(&mut encrypted))
            .map_err(|e| UdsError::Encryption(format!("Failed to create encryptor: {}", e)))?;

        writer.write_all(data)
            .map_err(|e| UdsError::Encryption(format!("Failed to encrypt data: {}", e)))?;
        writer.finish()
            .map_err(|e| UdsError::Encryption(format!("Failed to finish encryption: {}", e)))?;

        Ok(encrypted)
    }

    /// Generate nonce for encryption
    fn generate_nonce(&self) -> String {
        use rand::RngCore;
        let mut nonce = vec![0u8; 12]; // 96-bit nonce
        rand::thread_rng().fill_bytes(&mut nonce);
        base64::encode(&nonce)
    }

    /// Get file permissions
    async fn get_file_permissions(&self, path: &Path) -> UdsResult<String> {
        let metadata = fs::metadata(path).await
            .map_err(|e| UdsError::Io(format!("Failed to get file metadata: {}", e)))?;
        
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            Ok(format!("{:o}", metadata.permissions().mode() & 0o777))
        }
        
        #[cfg(not(unix))]
        {
            Ok("default".to_string())
        }
    }

    /// Create vault from secrets
    async fn create_vault(&self, secrets: Vec<EncryptedSecret>) -> UdsResult<EncryptedVault> {
        let now = chrono::Utc::now();
        
        let metadata = VaultMetadata {
            version: "1.0".to_string(),
            created_at: now,
            modified_at: now,
            description: Some("UDS encrypted vault".to_string()),
            encryption_algorithm: "x25519".to_string(),
            key_derivation: KeyDerivationParams {
                algorithm: "scrypt".to_string(),
                salt: base64::encode(&self.generate_salt()),
                iterations: 32768,
                memory_limit: Some(64 * 1024 * 1024), // 64MB
            },
            system_info: SystemInfo {
                hostname: std::env::var("HOSTNAME").ok(),
                username: std::env::var("USER").ok(),
                distribution: self.get_distribution().await?,
                architecture: std::env::consts::ARCH.to_string(),
                uds_version: "0.1.0".to_string(),
            },
        };

        let checksum = self.calculate_vault_checksum(&secrets).await?;

        Ok(EncryptedVault {
            metadata,
            secrets,
            checksum,
        })
    }

    /// Generate salt for key derivation
    fn generate_salt(&self) -> Vec<u8> {
        use rand::RngCore;
        let mut salt = vec![0u8; 32];
        rand::thread_rng().fill_bytes(&mut salt);
        salt
    }

    /// Get distribution information
    async fn get_distribution(&self) -> UdsResult<Option<String>> {
        if let Ok(content) = fs::read_to_string("/etc/os-release").await {
            for line in content.lines() {
                if line.starts_with("ID=") {
                    let distro = line.split('=').nth(1).unwrap_or("").trim_matches('"');
                    return Ok(Some(distro.to_string()));
                }
            }
        }
        Ok(None)
    }

    /// Calculate vault checksum
    async fn calculate_vault_checksum(&self, secrets: &[EncryptedSecret]) -> UdsResult<String> {
        use sha2::{Sha256, Digest};
        
        let mut hasher = Sha256::new();
        for secret in secrets {
            hasher.update(secret.id.as_bytes());
            hasher.update(secret.encrypted_data.as_bytes());
        }
        
        Ok(format!("{:x}", hasher.finalize()))
    }

    /// Save vault to file
    async fn save_vault(&self, vault: &EncryptedVault) -> UdsResult<PathBuf> {
        let output_dir = &self.config.data_directory;
        std::fs::create_dir_all(output_dir)
            .map_err(|e| UdsError::Io(format!("Failed to create output directory: {}", e)))?;

        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let output_file = output_dir.join(format!("vault_{}.age", timestamp));

        let json = serde_json::to_string_pretty(vault)
            .map_err(|e| UdsError::Serialization(format!("Failed to serialize vault: {}", e)))?;

        // Encrypt the entire vault
        let encrypted_vault = self.encrypt_data(json.as_bytes()).await?;
        
        fs::write(&output_file, encrypted_vault).await
            .map_err(|e| UdsError::Io(format!("Failed to write vault file: {}", e)))?;

        // Set restrictive permissions
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&output_file).await?.permissions();
            perms.set_mode(0o600); // rw-------
            fs::set_permissions(&output_file, perms).await
                .map_err(|e| UdsError::Io(format!("Failed to set vault file permissions: {}", e)))?;
        }

        Ok(output_file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_secret_type() {
        assert_eq!(SecretType::SshPrivateKey, SecretType::SshPrivateKey);
        assert_ne!(SecretType::SshPrivateKey, SecretType::SshPublicKey);
    }

    #[test]
    fn test_encrypted_secret_serialization() {
        let secret = EncryptedSecret {
            id: "test-id".to_string(),
            secret_type: SecretType::SshPrivateKey,
            name: "id_rsa".to_string(),
            encrypted_data: "encrypted-data".to_string(),
            nonce: "nonce".to_string(),
            tags: vec!["ssh".to_string()],
            original_path: Some(PathBuf::from("/home/user/.ssh/id_rsa")),
            permissions: Some("600".to_string()),
            created_at: chrono::Utc::now(),
        };

        let json = serde_json::to_string(&secret).unwrap();
        let parsed: EncryptedSecret = serde_json::from_str(&json).unwrap();
        assert_eq!(secret.id, parsed.id);
        assert_eq!(secret.secret_type, parsed.secret_type);
    }

    #[test]
    fn test_vault_metadata_serialization() {
        let metadata = VaultMetadata {
            version: "1.0".to_string(),
            created_at: chrono::Utc::now(),
            modified_at: chrono::Utc::now(),
            description: Some("Test vault".to_string()),
            encryption_algorithm: "x25519".to_string(),
            key_derivation: KeyDerivationParams {
                algorithm: "scrypt".to_string(),
                salt: "salt".to_string(),
                iterations: 32768,
                memory_limit: Some(64 * 1024 * 1024),
            },
            system_info: SystemInfo {
                hostname: Some("test-host".to_string()),
                username: Some("test-user".to_string()),
                distribution: Some("ubuntu".to_string()),
                architecture: "x86_64".to_string(),
                uds_version: "0.1.0".to_string(),
            },
        };

        let json = serde_json::to_string(&metadata).unwrap();
        let parsed: VaultMetadata = serde_json::from_str(&json).unwrap();
        assert_eq!(metadata.version, parsed.version);
    }

    #[tokio::test]
    async fn test_vault_capture_creation() {
        let config = UdsConfig::default();
        let mut capture = VaultCapture::new(config);
        // Should not panic
    }
}
