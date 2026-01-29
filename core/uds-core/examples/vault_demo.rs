//! Vault demonstration example for UDS
//! 
//! This example shows how to use the vault functionality
//! to capture, encrypt, and restore sensitive information.

use uds_core::capture::vault::{VaultManager, SecretType};
use uds_core::config::UdsConfig;
use tokio;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    // Create configuration
    let config = UdsConfig {
        data_directory: std::path::PathBuf::from("./uds_data"),
        ..Default::default()
    };

    println!("🔐 UDS Vault Demo");
    println!("================");

    // Create vault manager
    let mut vault = VaultManager::new(config)?;

    // Initialize vault (generate or load encryption key)
    println!("\n🔑 Initializing vault...");
    vault.init_vault().await?;
    
    println!("✅ Vault initialized successfully");

    // Check if vault is encrypted
    if vault.is_encrypted().await {
        println!("🔒 Vault is encrypted");
        
        if let Some(backup_time) = vault.last_backup_time().await {
            println!("📅 Last backup: {}", backup_time.format("%Y-%m-%d %H:%M:%S"));
        }
    } else {
        println!("❌ Vault is not encrypted");
    }

    // Capture all secrets
    println!("\n🔍 Capturing secrets...");
    let capture_result = vault.capture_secrets().await?;

    println!("\n📊 Capture Results:");
    println!("  Secrets captured: {}", capture_result.count);
    println!("  Total size: {} bytes", capture_result.total_size_bytes);
    println!("  Duration: {} ms", capture_result.duration_ms);

    // Show captured secrets
    if !capture_result.secrets.is_empty() {
        println!("\n🔍 Captured Secrets:");
        for (i, secret) in capture_result.secrets.iter().take(10).enumerate() {
            println!("    {}. {} ({})", i + 1, secret.name, format!("{:?}", secret.secret_type));
            println!("       Path: {:?}", secret.original_path);
            println!("       Size: {} bytes", secret.content.len());
            println!("       Permissions: {}", secret.permissions);
            println!("       Captured: {}", secret.captured_at.format("%Y-%m-%d %H:%M:%S"));
            println!("       Checksum: {}...", &secret.checksum[..16]);
        }
        
        if capture_result.secrets.len() > 10 {
            println!("    ... and {} more", capture_result.secrets.len() - 10);
        }
    }

    // Show warnings if any
    if !capture_result.warnings.is_empty() {
        println!("\n⚠️  Warnings:");
        for warning in &capture_result.warnings {
            println!("  {}", warning);
        }
    }

    // Encrypt secrets bundle
    println!("\n🔐 Encrypting secrets bundle...");
    let encrypted_bundle = vault.encrypt_bundle(&capture_result.secrets).await?;
    println!("✅ Bundle encrypted: {} bytes", encrypted_bundle.len());

    // Save encrypted bundle
    let bundle_file = vault.vault_dir().join("secrets.age");
    tokio::fs::write(&bundle_file, encrypted_bundle).await?;
    println!("💾 Saved to: {:?}", bundle_file);

    // Demonstrate restoration (commented out for safety)
    println!("\n🔄 Restoring secrets...");
    // let restore_result = vault.restore_secrets().await?;
    // println!("Restored {} secrets", restore_result.count);

    // Show vault status
    println!("\n📋 Vault Status:");
    println!("  Directory: {:?}", vault.vault_dir());
    println!("  Encrypted: {}", vault.is_encrypted().await);
    println!("  Output file: {:?}", bundle_file);

    // Show security information
    println!("\n🔒 Security Information:");
    println!("  - Age encryption with X25519 key pairs");
    println!("  - System keyring storage (with fallback to encrypted file)");
    println!("  - Passphrase-protected identity files");
    println!("  - SHA-256 checksums for integrity verification");
    println!("  - Restrictive file permissions (600 for SSH/GPG keys)");
    println!("  - No plaintext secrets stored");

    // Show captured secret types
    let secret_types: std::collections::HashSet<_> = capture_result.secrets.iter()
        .map(|s| &s.secret_type)
        .collect();
    
    println!("\n🔑 Secret Types Captured:");
    for secret_type in secret_types {
        let count = capture_result.secrets.iter()
            .filter(|s| s.secret_type == secret_type)
            .count();
        println!("  {:?}: {} secrets", secret_type, count);
    }

    println!("\n✨ Vault demo completed!");
    println!("All sensitive data has been encrypted and stored securely.");

    // Provide usage examples
    println!("\n📖�️  Usage Examples:");
    println!("  // Initialize vault:");
    println!("  let mut vault = VaultManager::new(config)?;");
    println!("  vault.init_vault().await?;");
    println!("");
    println!("  // Capture secrets:");
    println!("  let result = vault.capture_secrets().await?;");
    println!("");
    println!("  // Encrypt bundle:");
    println!("  let encrypted = vault.encrypt_bundle(&result.secrets).await?;");
    println!  fs::write(\"vault/secrets.age\", encrypted).await?;");
    println!("");
    println!("  // Restore secrets:");
    println!("  let restored = vault.restore_secrets().await?;");

    Ok(())
}
