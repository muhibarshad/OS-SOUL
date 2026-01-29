//! Desktop settings capture demonstration example for UDS
//! 
//! This example shows how to use the desktop capture functionality
//! to capture GNOME, KDE, and other desktop environment settings.

use uds_core::capture::desktop::{DesktopCapture, DesktopEnvironment};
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

    // Create desktop capture instance
    let capture = DesktopCapture::new(config)?;

    println!("🖥️  UDS Desktop Settings Capture Demo");
    println!("==================================");

    // Detect desktop environment first
    let desktop_env = capture.detect_desktop_environment().await;
    println!("Detected desktop environment: {:?}", desktop_env);

    // Capture all desktop settings
    let result = capture.capture_all().await?;

    println!("\n📊 Desktop Capture Results:");
    println!("  Desktop Environment: {:?}", result.desktop_environment);
    println!("  Items captured: {}", result.count);
    println!("  Total size: {} bytes", result.total_size_bytes);
    println!("  Duration: {} ms", result.duration_ms);

    // Show captured items
    if let Some(dconf) = &result.dconf_settings {
        println!("\n🔧 Dconf Settings:");
        println!("  Settings lines: {}", dconf.lines().count());
        println!("  Saved to: soul/desktop/dconf-settings.ini");
    }

    if let Some(extensions) = &result.extensions {
        println!("\n🔌 GNOME Extensions:");
        println!("  Extensions captured: {}", extensions.len());
        for (i, ext) in extensions.iter().take(5).enumerate() {
            println!("    {}. {} ({})", i + 1, ext.name, ext.uuid);
            if let Some(version) = &ext.version {
                println!("       Version: {}", version);
            }
            if let Some(desc) = &ext.description {
                println!("       Description: {}", desc);
            }
        }
        if extensions.len() > 5 {
            println!("    ... and {} more", extensions.len() - 5);
        }
        println!("  Saved to: soul/desktop/extensions.json");
    }

    if let Some(fonts) = &result.fonts {
        println!("\n🔤 Fonts:");
        println!("  Fonts captured: {}", fonts.len());
        for (i, font) in fonts.iter().take(5).enumerate() {
            println!("    {}. {} ({} bytes)", i + 1, font.family, font.size_bytes);
            println!("       File: {:?}", font.file_path.file_name());
        }
        if fonts.len() > 5 {
            println!("    ... and {} more", fonts.len() - 5);
        }
        println!("  Saved to: soul/desktop/fonts/");
    }

    if let Some(themes) = &result.themes {
        println!("\n🎨 Themes:");
        if let Some(gtk_theme) = &themes.gtk_theme {
            println!("  GTK Theme: {}", gtk_theme);
        }
        if let Some(icon_theme) = &themes.icon_theme {
            println!("  Icon Theme: {}", icon_theme);
        }
        if let Some(cursor_theme) = &themes.cursor_theme {
            println!("  Cursor Theme: {}", cursor_theme);
        }
        if let Some(shell_theme) = &themes.shell_theme {
            println!("  Shell Theme: {}", shell_theme);
        }
        if let Some(sound_theme) = &themes.sound_theme {
            println!("  Sound Theme: {}", sound_theme);
        }
        println!("  Saved to: soul/desktop/themes.json");
    }

    if let Some(wallpaper) = &result.wallpaper {
        println!("\n🖼️  Wallpaper:");
        println!("  File: {:?}", wallpaper.file_path.file_name());
        println!("  Size: {} bytes", wallpaper.size_bytes);
        println!("  Format: {:?}", wallpaper.format);
        if let Some((width, height)) = wallpaper.dimensions {
            println!("  Dimensions: {}x{}", width, height);
        }
        println!("  SHA-256: {}...", &wallpaper.sha256_hash[..16]);
        if let Some(uri) = &wallpaper.uri {
            println!("  URI: {}", uri);
        }
    }

    // Show warnings if any
    if !result.warnings.is_empty() {
        println!("\n⚠️  Warnings:");
        for warning in &result.warnings {
            println!("  {}", warning);
        }
    }

    println!("\n✨ Desktop settings capture completed!");
    println!("Check the output directory for captured files:");
    
    let output_dir = capture.output_dir();
    if output_dir.exists() {
        for entry in std::fs::read_dir(output_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                println!("  📄 {}", path.file_name().unwrap_or_default().to_string_lossy());
            } else if path.is_dir() {
                println!("  📁 {}", path.file_name().unwrap_or_default().to_string_lossy());
                
                // Show some files in subdirectories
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

    // Show desktop environment specific information
    println!("\n🖥️  Desktop Environment Information:");
    match result.desktop_environment {
        DesktopEnvironment::GNOME => {
            println!("  GNOME Shell detected");
            println!("  - dconf settings captured");
            println!("  - GNOME extensions captured");
            println!("  - GTK/GNOME themes captured");
            println!("  - Wallpaper and fonts captured");
        }
        DesktopEnvironment::KDE => {
            println!("  KDE Plasma detected");
            println!("  - kdeglobals captured");
            println!("  - Basic KDE support implemented");
        }
        DesktopEnvironment::XFCE => {
            println!("  XFCE detected");
            println!("  - xfconf settings captured");
            println!("  - Basic XFCE support implemented");
        }
        DesktopEnvironment::Unknown => {
            println!("  Unknown or unsupported desktop environment");
            println!("  - No settings captured");
        }
        _ => {
            println!("  {:?} detected", result.desktop_environment);
            println!("  - Basic support implemented");
        }
    }

    Ok(())
}
