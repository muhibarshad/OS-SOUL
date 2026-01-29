//! Dotfile capture demonstration example for UDS
//! 
//! This example shows how to use the dotfile capture functionality
//! to capture configuration files, dotfiles, and custom binaries.

use uds_core::capture::dotfiles::{DotfileCapture, DotfileCaptureConfig, DotfileCategory};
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

    // Create custom capture configuration
    let capture_config = DotfileCaptureConfig {
        max_file_size: 5 * 1024 * 1024, // 5MB
        include_binaries: true,
        follow_symlinks: false,
        preserve_permissions: true,
        preserve_timestamps: true,
        ..Default::default()
    };

    // Create dotfile capture instance
    let capture = DotfileCapture::with_config(config, capture_config)?;

    println!("🚀 UDS Dotfile Capture Demo");
    println!("=========================");

    // Capture all dotfiles, configs, and binaries
    let results = capture.capture_all().await?;

    println!("\n📁 Dotfile Capture Results:");
    for result in &results {
        println!("  {} Category: {} files, {} bytes ({} ms)", 
                 format!("{:?}", result.category),
                 result.count,
                 result.total_size_bytes,
                 result.duration_ms);
        
        if !result.warnings.is_empty() {
            for warning in &result.warnings {
                println!("    ⚠️  Warning: {}", warning);
            }
        }
    }

    let total_files: usize = results.iter().map(|r| r.count).sum();
    let total_size: u64 = results.iter().map(|r| r.total_size_bytes).sum();
    
    println!("\n📊 Summary:");
    println!("  Total files captured: {}", total_files);
    println!("  Total size: {} bytes", total_size);
    println!("  Output directory: {:?}", capture.output_base());

    // Show some example captured files
    println!("\n🔍 Sample Captured Files:");
    for result in &results {
        if !result.dotfiles.is_empty() {
            println!("  {}:", format!("{:?}", result.category));
            for (i, dotfile) in result.dotfiles.iter().take(5).enumerate() {
                println!("    {}. {} ({} bytes, {})", 
                         i + 1,
                         dotfile.relative_path,
                         dotfile.size_bytes,
                         if dotfile.is_binary { "binary" } else { "text" });
                println!("       SHA-256: {}", &dotfile.sha256_hash[..16]);
                println!("       Priority: {}, Tags: {:?}", dotfile.priority, dotfile.tags);
            }
            if result.dotfiles.len() > 5 {
                println!("    ... and {} more", result.dotfiles.len() - 5);
            }
        }
    }

    println!("\n✨ Dotfile capture demo completed!");
    println!("Check the output directory for captured files:");
    
    let output_base = capture.output_base();
    if output_base.exists() {
        for entry in std::fs::read_dir(output_base)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                println!("  📁 {}", path.file_name().unwrap_or_default().to_string_lossy());
                
                // Show some files in each subdirectory
                if let Ok(sub_entries) = std::fs::read_dir(&path) {
                    for sub_entry in sub_entries.take(3) {
                        let sub_entry = sub_entry?;
                        let sub_path = sub_entry.path();
                        if sub_path.is_file() {
                            println!("    📄 {}", sub_path.file_name().unwrap_or_default().to_string_lossy());
                        }
                    }
                }
            }
        }
    }

    // Create a sample .udsignore file for demonstration
    let udsignore_path = output_base.join(".udsignore");
    std::fs::write(&udsignore_path, r#"# UDS ignore patterns
*.log
*.tmp
Cache/
cache/
logs/
.DS_Store
Thumbs.db
node_modules/
target/
*.pyc
__pycache__/
# Custom patterns
*.backup
*.old
"#)?;
    println!("\n📝 Created sample .udsignore file at: {:?}", udsignore_path);

    Ok(())
}
