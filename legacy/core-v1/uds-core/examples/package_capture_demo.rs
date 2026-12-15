//! Package capture demonstration example for UDS
//! 
//! This example shows how to use the package capture functionality
//! to capture installed packages from various package managers.

use uds_core::capture::packages::PackageCapture;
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

    // Create package capture instance
    let capture = PackageCapture::new(config);

    println!("🚀 UDS Package Capture Demo");
    println!("========================");

    // Capture all packages
    let results = capture.capture_all().await?;

    println!("\n📦 Package Capture Results:");
    for result in &results {
        println!("  {} Manager: {} packages ({} ms)", 
                 format!("{:?}", result.manager),
                 result.count,
                 result.duration_ms);
        
        if !result.warnings.is_empty() {
            for warning in &result.warnings {
                println!("    ⚠️  Warning: {}", warning);
            }
        }
    }

    let total_packages: usize = results.iter().map(|r| r.count).sum();
    println!("\n📊 Summary:");
    println!("  Total packages captured: {}", total_packages);
    println!("  Package managers used: {}", results.len());
    println!("  Output directory: {:?}", capture.output_dir());

    // Show some example packages
    println!("\n🔍 Sample Packages:");
    for result in &results {
        if !result.packages.is_empty() {
            println!("  {}:", format!("{:?}", result.manager));
            for (i, package) in result.packages.iter().take(3).enumerate() {
                println!("    {}. {} {} ({})", 
                         i + 1,
                         package.name,
                         package.version,
                         if package.is_manual { "manual" } else { "auto" });
            }
            if result.packages.len() > 3 {
                println!("    ... and {} more", result.packages.len() - 3);
            }
        }
    }

    println!("\n✨ Package capture demo completed!");
    println!("Check the output directory for captured package files:");
    
    let output_dir = capture.output_dir();
    if output_dir.exists() {
        for entry in std::fs::read_dir(output_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                println!("  📄 {}", path.file_name().unwrap_or_default().to_string_lossy());
            }
        }
    }

    Ok(())
}
