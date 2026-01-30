//! GNOME desktop settings capture functionality for UDS
//! 
//! This module handles capturing GNOME desktop environment settings,
//! including dconf settings, wallpapers, extensions, fonts, and themes.
//! Also includes basic KDE Plasma detection and support.

use crate::config::UdsConfig;
use crate::error::{UdsError, UdsResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tokio::fs;
use tokio::process::Command;

/// Desktop environment enumeration
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DesktopEnvironment {
    GNOME,
    KDE,
    XFCE,
    LXDE,
    MATE,
    Cinnamon,
    Unknown,
}

/// GNOME extension information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Extension {
    /// Extension UUID
    pub uuid: String,
    
    /// Extension name
    pub name: String,
    
    /// Extension description
    pub description: Option<String>,
    
    /// Extension version
    pub version: Option<String>,
    
    /// Whether extension is enabled
    pub enabled: bool,
    
    /// Extension URL
    pub url: Option<String>,
    
    /// Extension metadata
    pub metadata: HashMap<String, serde_json::Value>,
}

/// Font information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Font {
    /// Font family name
    pub family: String,
    
    /// Font file path
    pub file_path: PathBuf,
    
    /// Font size (if applicable)
    pub size: Option<f32>,
    
    /// Font style
    pub style: Option<String>,
    
    /// Font weight
    pub weight: Option<String>,
    
    /// File size in bytes
    pub size_bytes: u64,
    
    /// SHA-256 hash
    pub sha256_hash: String,
}

/// Theme information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeInfo {
    /// GTK theme
    pub gtk_theme: Option<String>,
    
    /// Icon theme
    pub icon_theme: Option<String>,
    
    /// Cursor theme
    pub cursor_theme: Option<String>,
    
    /// Shell theme
    pub shell_theme: Option<String>,
    
    /// Sound theme
    pub sound_theme: Option<String>,
    
    /// Additional theme metadata
    pub metadata: HashMap<String, String>,
}

/// Wallpaper information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperInfo {
    /// Wallpaper file path
    pub file_path: PathBuf,
    
    /// Wallpaper URI (GNOME format)
    pub uri: Option<String>,
    
    /// Wallpaper file size
    pub size_bytes: u64,
    
    /// SHA-256 hash
    pub sha256_hash: String,
    
    /// Image format
    pub format: Option<String>,
    
    /// Image dimensions
    pub dimensions: Option<(u32, u32)>,
}

/// Desktop capture result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopCaptureResult {
    /// Desktop environment detected
    pub desktop_environment: DesktopEnvironment,
    
    /// Number of items captured
    pub count: usize,
    
    /// Total size in bytes
    pub total_size_bytes: u64,
    
    /// Capture duration in milliseconds
    pub duration_ms: u64,
    
    /// Captured dconf settings
    pub dconf_settings: Option<String>,
    
    /// Captured extensions
    pub extensions: Option<Vec<Extension>>,
    
    /// Captured fonts
    pub fonts: Option<Vec<Font>>,
    
    /// Captured themes
    pub themes: Option<ThemeInfo>,
    
    /// Captured wallpaper
    pub wallpaper: Option<WallpaperInfo>,
    
    /// Any warnings or errors
    pub warnings: Vec<String>,
    
    /// Output directory
    pub output_directory: PathBuf,
}

/// Desktop capture interface
pub struct DesktopCapture {
    config: UdsConfig,
    home_dir: PathBuf,
    output_dir: PathBuf,
}

impl DesktopCapture {
    /// Create a new desktop capture instance
    pub fn new(config: UdsConfig) -> UdsResult<Self> {
        let home_dir = dirs::home_dir()
            .ok_or_else(|| UdsError::Capture("Could not determine home directory".to_string()))?;
        
        let output_dir = config.data_directory.join("soul/desktop");
        
        Ok(Self {
            config,
            home_dir,
            output_dir,
        })
    }

    /// Detect the current desktop environment
    pub async fn detect_desktop_environment(&self) -> DesktopEnvironment {
        // Check for GNOME
        if self.is_gnome_running().await {
            return DesktopEnvironment::GNOME;
        }
        
        // Check for KDE
        if self.is_kde_running().await {
            return DesktopEnvironment::KDE;
        }
        
        // Check for XFCE
        if self.is_xfce_running().await {
            return DesktopEnvironment::XFCE;
        }
        
        // Check for LXDE
        if self.is_lxde_running().await {
            return DesktopEnvironment::LXDE;
        }
        
        // Check for MATE
        if self.is_mate_running().await {
            return DesktopEnvironment::MATE;
        }
        
        // Check for Cinnamon
        if self.is_cinnamon_running().await {
            return DesktopEnvironment::Cinnamon;
        }
        
        DesktopEnvironment::Unknown
    }

    /// Capture all desktop settings
    pub async fn capture_all(&self) -> UdsResult<DesktopCaptureResult> {
        let start_time = std::time::Instant::now();
        
        tracing::info!("Starting desktop settings capture");
        
        // Ensure output directory exists
        fs::create_dir_all(&self.output_dir).await
            .map_err(|e| UdsError::Io(format!("Failed to create output directory: {}", e)))?;

        // Detect desktop environment
        let desktop_env = self.detect_desktop_environment().await;
        tracing::info!("Detected desktop environment: {:?}", desktop_env);

        let mut result = DesktopCaptureResult {
            desktop_environment: desktop_env.clone(),
            count: 0,
            total_size_bytes: 0,
            duration_ms: 0,
            dconf_settings: None,
            extensions: None,
            fonts: None,
            themes: None,
            wallpaper: None,
            warnings: Vec::new(),
            output_directory: self.output_dir.clone(),
        };

        // Capture based on desktop environment
        match desktop_env {
            DesktopEnvironment::GNOME => {
                self.capture_gnome_settings(&mut result).await?;
            }
            DesktopEnvironment::KDE => {
                self.capture_kde_settings(&mut result).await?;
            }
            DesktopEnvironment::XFCE => {
                self.capture_xfce_settings(&mut result).await?;
            }
            _ => {
                result.warnings.push("Unsupported desktop environment".to_string());
            }
        }

        result.duration_ms = start_time.elapsed().as_millis() as u64;
        
        tracing::info!("Desktop capture completed: {} items in {} ms", result.count, result.duration_ms);

        Ok(result)
    }

    /// Capture GNOME desktop settings
    async fn capture_gnome_settings(&mut self, result: &mut DesktopCaptureResult) -> UdsResult<()> {
        // Capture dconf settings
        match self.capture_dconf().await {
            Ok(settings) => {
                result.dconf_settings = Some(settings);
                result.count += 1;
            }
            Err(e) => {
                result.warnings.push(format!("Failed to capture dconf settings: {}", e));
            }
        }

        // Capture wallpaper
        match self.capture_wallpaper().await {
            Ok(wallpaper) => {
                result.wallpaper = Some(wallpaper.clone());
                result.count += 1;
                result.total_size_bytes += wallpaper.size_bytes;
            }
            Err(e) => {
                result.warnings.push(format!("Failed to capture wallpaper: {}", e));
            }
        }

        // Capture extensions
        match self.capture_gnome_extensions().await {
            Ok(extensions) => {
                result.extensions = Some(extensions.clone());
                result.count += 1;
            }
            Err(e) => {
                result.warnings.push(format!("Failed to capture extensions: {}", e));
            }
        }

        // Capture fonts
        match self.capture_fonts().await {
            Ok(fonts) => {
                result.fonts = Some(fonts.clone());
                result.count += 1;
                result.total_size_bytes += fonts.iter().map(|f| f.size_bytes).sum::<u64>();
            }
            Err(e) => {
                result.warnings.push(format!("Failed to capture fonts: {}", e));
            }
        }

        // Capture themes
        match self.capture_themes().await {
            Ok(themes) => {
                result.themes = Some(themes.clone());
                result.count += 1;
            }
            Err(e) => {
                result.warnings.push(format!("Failed to capture themes: {}", e));
            }
        }

        Ok(())
    }

    /// Capture dconf settings
    async fn capture_dconf(&self) -> UdsResult<String> {
        tracing::debug!("Capturing dconf settings");

        let output = Command::new("dconf")
            .args(["dump", "/"])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to run dconf dump: {}", e)))?;

        if !output.status.success() {
            return Err(UdsError::Capture(format!("dconf dump failed: {}", String::from_utf8_lossy(&output.stderr))));
        }

        let dconf_content = String::from_utf8_lossy(&output.stdout);
        
        // Save to file
        let dconf_file = self.output_dir.join("dconf-settings.ini");
        fs::write(&dconf_file, &dconf_content).await
            .map_err(|e| UdsError::Io(format!("Failed to write dconf settings: {}", e)))?;

        tracing::debug!("Dconf settings saved to: {:?}", dconf_file);
        Ok(dconf_content.to_string())
    }

    /// Capture wallpaper
    async fn capture_wallpaper(&self) -> UdsResult<WallpaperInfo> {
        tracing::debug!("Capturing wallpaper");

        // Get wallpaper URI
        let output = Command::new("gsettings")
            .args(["get", "org.gnome.desktop.background", "picture-uri"])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to get wallpaper URI: {}", e)))?;

        if !output.status.success() {
            return Err(UdsError::Capture("Failed to get wallpaper URI".to_string()));
        }

        let uri = String::from_utf8_lossy(&output.stdout).trim();
        if uri.is_empty() || uri == "'(null)'" {
            return Err(UdsError::Capture("No wallpaper set".to_string()));
        }

        // Extract file path from URI
        let file_path = self.extract_path_from_uri(&uri)?;
        
        if !file_path.exists() {
            return Err(UdsError::Capture(format!("Wallpaper file not found: {:?}", file_path)));
        }

        // Calculate SHA-256 hash
        let content = fs::read(&file_path).await
            .map_err(|e| UdsError::Io(format!("Failed to read wallpaper file: {}", e)))?;
        
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(&content);
        let sha256_hash = format!("{:x}", hasher.finalize());

        // Get file metadata
        let metadata = fs::metadata(&file_path).await
            .map_err(|e| UdsError::Io(format!("Failed to get wallpaper metadata: {}", e)))?;
        
        let size_bytes = metadata.len();
        
        // Detect image format
        let format = self.detect_image_format(&file_path).await.ok();
        
        // Get image dimensions
        let dimensions = self.get_image_dimensions(&file_path).await.ok();

        // Copy wallpaper to output directory
        let extension = file_path.extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("jpg");
        
        let wallpaper_file = self.output_dir.join(format!("wallpaper.{}", extension));
        fs::copy(&file_path, &wallpaper_file).await
            .map_err(|e| UdsError::Io(format!("Failed to copy wallpaper: {}", e)))?;

        let wallpaper_info = WallpaperInfo {
            file_path: wallpaper_file,
            uri: Some(uri.to_string()),
            size_bytes,
            sha256_hash,
            format,
            dimensions,
        };

        tracing::debug!("Wallpaper captured: {:?}", wallpaper_info);
        Ok(wallpaper_info)
    }

    /// Capture GNOME extensions
    async fn capture_gnome_extensions(&self) -> UdsResult<Vec<Extension>> {
        tracing::debug!("Capturing GNOME extensions");

        let mut extensions = Vec::new();

        // Get enabled extensions
        let output = Command::new("gnome-extensions")
            .args(["list", "--enabled"])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to list extensions: {}", e)))?;

        if !output.status.success() {
            return Err(UdsError::Capture("Failed to list GNOME extensions".to_string()));
        }

        let enabled_extensions = String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.trim().to_string())
            .collect::<Vec<_>>();

        // Get details for each extension
        for uuid in enabled_extensions {
            match self.get_extension_details(&uuid).await {
                Ok(extension) => extensions.push(extension),
                Err(e) => tracing::warn!("Failed to get details for extension {}: {}", uuid, e),
            }
        }

        // Save to JSON file
        let json_content = serde_json::to_string_pretty(&extensions)
            .map_err(|e| UdsError::Serialization(format!("Failed to serialize extensions: {}", e)))?;
        
        let extensions_file = self.output_dir.join("extensions.json");
        fs::write(&extensions_file, json_content).await
            .map_err(|e| UdsError::Io(format!("Failed to write extensions: {}", e)))?;

        tracing::debug!("Captured {} GNOME extensions", extensions.len());
        Ok(extensions)
    }

    /// Get details for a specific extension
    async fn get_extension_details(&self, uuid: &str) -> UdsResult<Extension> {
        let output = Command::new("gnome-extensions")
            .args(["show", uuid])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to get extension details: {}", e)))?;

        if !output.status.success() {
            return Err(UdsError::Capture(format!("Failed to get details for extension {}", uuid)));
        }

        let stdout = String::from_utf8_lossy(&output.stdout);
        
        // Parse extension details
        let mut extension = Extension {
            uuid: uuid.to_string(),
            name: "Unknown".to_string(),
            description: None,
            version: None,
            enabled: true,
            url: None,
            metadata: HashMap::new(),
        };

        for line in stdout.lines() {
            if line.starts_with("Name:") {
                extension.name = line.split(':').nth(1).unwrap_or("Unknown").trim().to_string();
            } else if line.starts_with("Description:") {
                extension.description = Some(line.split(':').nth(1).unwrap_or("").trim().to_string());
            } else if line.starts_with("Version:") {
                extension.version = Some(line.split(':').nth(1).unwrap_or("").trim().to_string());
            } else if line.starts_with("URL:") {
                extension.url = Some(line.split(':').nth(1).unwrap_or("").trim().to_string());
            }
        }

        Ok(extension)
    }

    /// Capture fonts
    async fn capture_fonts(&self) -> UdsResult<Vec<Font>> {
        tracing::debug!("Capturing fonts");

        let mut fonts = Vec::new();
        let fonts_dir = self.home_dir.join(".local/share/fonts");
        
        if !fonts_dir.exists() {
            return Ok(fonts);
        }

        let output_dir = self.output_dir.join("fonts");
        fs::create_dir_all(&output_dir).await
            .map_err(|e| UdsError::Io(format!("Failed to create fonts output directory: {}", e)))?;

        // Scan fonts directory
        let mut entries = fs::read_dir(&fonts_dir).await
            .map_err(|e| UdsError::Io(format!("Failed to read fonts directory: {}", e)))?;

        while let Some(entry) = entries.next_entry().await
            .map_err(|e| UdsError::Io(format!("Failed to read directory entry: {}", e)))? {
            let entry_path = entry.path();
            
            if !entry_path.is_file() {
                continue;
            }

            // Check if it's a font file
            if !self.is_font_file(&entry_path).await {
                continue;
            }

            match self.capture_font_file(&entry_path, &output_dir).await {
                Ok(font) => fonts.push(font),
                Err(e) => tracing::warn!("Failed to capture font {}: {}", entry_path.display(), e),
            }
        }

        tracing::debug!("Captured {} fonts", fonts.len());
        Ok(fonts)
    }

    /// Capture a single font file
    async fn capture_font_file(&self, src_path: &Path, dst_dir: &Path) -> UdsResult<Font> {
        let filename = src_path.file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| UdsError::Capture("Invalid font file name".to_string()))?;

        // Calculate SHA-256 hash
        let content = fs::read(src_path).await
            .map_err(|e| UdsError::Io(format!("Failed to read font file: {}", e)))?;
        
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(&content);
        let sha256_hash = format!("{:x}", hasher.finalize());

        // Copy font file
        let dst_path = dst_dir.join(filename);
        fs::copy(src_path, &dst_path).await
            .map_err(|e| UdsError::Io(format!("Failed to copy font file: {}", e)))?;

        // Get font family name (simplified)
        let family = self.extract_font_family(&filename);

        Ok(Font {
            family,
            file_path: dst_path,
            size: None,
            style: None,
            weight: None,
            size_bytes: content.len() as u64,
            sha256_hash,
        })
    }

    /// Capture themes
    async fn capture_themes(&self) -> UdsResult<ThemeInfo> {
        tracing::debug!("Capturing themes");

        let mut theme_info = ThemeInfo {
            gtk_theme: None,
            icon_theme: None,
            cursor_theme: None,
            shell_theme: None,
            sound_theme: None,
            metadata: HashMap::new(),
        };

        // Get GTK theme
        if let Ok(gtk_theme) = self.get_gsettings_value("org.gnome.desktop.interface", "gtk-theme").await {
            theme_info.gtk_theme = Some(gtk_theme);
        }

        // Get icon theme
        if let Ok(icon_theme) = self.get_gsettings_value("org.gnome.desktop.interface", "icon-theme").await {
            theme_info.icon_theme = Some(icon_theme);
        }

        // Get cursor theme
        if let Ok(cursor_theme) = self.get_gsettings_value("org.gnome.desktop.interface", "cursor-theme").await {
            theme_info.cursor_theme = Some(cursor_theme);
        }

        // Get shell theme
        if let Ok(shell_theme) = self.get_gsettings_value("org.gnome.shell.extensions", "shell-theme").await {
            theme_info.shell_theme = Some(shell_theme);
        }

        // Get sound theme
        if let Ok(sound_theme) = self.get_gsettings_value("org.gnome.desktop.sound", "theme-name").await {
            theme_info.sound_theme = Some(sound_theme);
        }

        // Save to JSON file
        let json_content = serde_json::to_string_pretty(&theme_info)
            .map_err(|e| UdsError::Serialization(format!("Failed to serialize themes: {}", e)))?;
        
        let themes_file = self.output_dir.join("themes.json");
        fs::write(&themes_file, json_content).await
            .map_err(|e| UdsError::Io(format!("Failed to write themes: {}", e)))?;

        tracing::debug!("Captured theme information");
        Ok(theme_info)
    }

    /// Capture KDE settings (basic support)
    async fn capture_kde_settings(&mut self, result: &mut DesktopCaptureResult) -> UdsResult<()> {
        tracing::debug!("Capturing KDE settings");

        // For now, just copy kdeglobals file
        let kdeglobals_path = self.home_dir.join(".config/kdeglobals");
        if kdeglobals_path.exists() {
            let output_path = self.output_dir.join("kdeglobals");
            fs::copy(&kdeglobals_path, &output_path).await
                .map_err(|e| UdsError::Io(format!("Failed to copy kdeglobals: {}", e)))?;
            
            result.count += 1;
            result.total_size_bytes += fs::metadata(&output_path).await?.len();
        } else {
            result.warnings.push("kdeglobals file not found".to_string());
        }

        Ok(())
    }

    /// Capture XFCE settings (basic support)
    async fn capture_xfce_settings(&mut self, result: &mut DesktopCaptureResult) -> UdsResult<()> {
        tracing::debug!("Capturing XFCE settings");

        // For now, just copy xfconf files
        let xfconf_dir = self.home_dir.join(".config/xfce4/xfconf");
        if xfconf_dir.exists() {
            let output_dir = self.output_dir.join("xfconf");
            fs::create_dir_all(&output_dir).await?;
            
            self.copy_directory_recursive(&xfconf_dir, &output_dir).await?;
            result.count += 1;
        } else {
            result.warnings.push("XFCE config directory not found".to_string());
        }

        Ok(())
    }

    /// Helper methods
    async fn is_gnome_running(&self) -> bool {
        Command::new("pgrep")
            .args(["-f", "gnome-shell"])
            .output()
            .await
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    async fn is_kde_running(&self) -> bool {
        Command::new("pgrep")
            .args(["-f", "plasmashell"])
            .output()
            .await
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    async fn is_xfce_running(&self) -> bool {
        Command::new("pgrep")
            .args(["-f", "xfce4-session"])
            .output()
            .await
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    async fn is_lxde_running(&self) -> bool {
        Command::new("pgrep")
            .args(["-f", "lxsession"])
            .output()
            .await
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    async fn is_mate_running(&self) -> bool {
        Command::new("pgrep")
            .args(["-f", "mate-session"])
            .output()
            .await
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    async fn is_cinnamon_running(&self) -> bool {
        Command::new("pgrep")
            .args(["-f", "cinnamon"])
            .output()
            .await
            .map(|output| output.status.success())
            .unwrap_or(false)
    }

    fn extract_path_from_uri(&self, uri: &str) -> UdsResult<PathBuf> {
        // Handle file:// URIs
        if uri.starts_with("file://") {
            let path = uri.strip_prefix("file://")
                .ok_or_else(|| UdsError::Capture("Invalid file URI".to_string()))?;
            Ok(PathBuf::from(path))
        } else {
            Ok(PathBuf::from(uri.trim_matches('\'')))
        }
    }

    async fn detect_image_format(&self, path: &Path) -> UdsResult<String> {
        let output = Command::new("file")
            .args(["--brief", "--mime-type", path.to_str().unwrap_or("")])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to detect image format: {}", e)))?;
        
        let mime_type = String::from_utf8_lossy(&output.stdout).trim();
        
        if mime_type.contains("jpeg") {
            Ok("jpeg".to_string())
        } else if mime_type.contains("png") {
            Ok("png".to_string())
        } else if mime_type.contains("webp") {
            Ok("webp".to_string())
        } else {
            Ok("unknown".to_string())
        }
    }

    async fn get_image_dimensions(&self, path: &Path) -> UdsResult<(u32, u32)> {
        let output = Command::new("identify")
            .args(["-format", "%w %h", path.to_str().unwrap_or("")])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to get image dimensions: {}", e)))?;
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        let parts: Vec<&str> = stdout.trim().split_whitespace().collect();
        
        if parts.len() >= 2 {
            let width = parts[0].parse::<u32>()
                .map_err(|_| UdsError::Capture("Invalid width".to_string()))?;
            let height = parts[1].parse::<u32>()
                .map_err(|_| UdsError::Capture("Invalid height".to_string()))?;
            Ok((width, height))
        } else {
            Err(UdsError::Capture("Failed to parse image dimensions".to_string()))
        }
    }

    async fn is_font_file(&self, path: &Path) -> bool {
        let output = Command::new("file")
            .args(["--brief", "--mime-type", path.to_str().unwrap_or("")])
            .await
            .map(|output| String::from_utf8_lossy(&output.stdout));
        
        match output {
            Ok(mime_type) => {
                mime_type.contains("font") || 
                mime_type.contains("opentype") || 
                mime_type.contains("truetype")
            }
            Err(_) => {
                // Fallback to extension check
                path.extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| {
                        ext.eq_ignore_ascii_case("ttf") ||
                        ext.eq_ignore_ascii_case("otf") ||
                        ext.eq_ignore_ascii_case("woff") ||
                        ext.eq_ignore_ascii_case("woff2")
                    })
                    .unwrap_or(false)
            }
        }
    }

    fn extract_font_family(&self, filename: &str) -> String {
        // Simple extraction - remove extension and common prefixes
        let name = filename
            .split('.')
            .next()
            .unwrap_or(filename)
            .to_lowercase();
        
        // Remove common prefixes
        name.trim_start_matches("noto")
            .trim_start_matches("dejavu")
            .trim_start_matches("liberation")
            .trim_start_matches("ubuntu")
            .trim_start_matches("roboto")
            .trim_start_matches("source")
            .trim_start_matches("hack")
            .to_string()
    }

    async fn get_gsettings_value(&self, schema: &str, key: &str) -> UdsResult<String> {
        let output = Command::new("gsettings")
            .args(["get", schema, key])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to get gsettings value: {}", e)))?;
        
        if !output.status.success() {
            return Err(UdsError::Capture(format!("Failed to get gsettings value for {}.{}", schema, key)));
        }

        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    async fn copy_directory_recursive(&self, src: &Path, dst: &Path) -> UdsResult<()> {
        fs::create_dir_all(dst).await?;
        
        let mut entries = fs::read_dir(src).await?;
        while let Some(entry) = entries.next_entry().await? {
            let src_path = entry.path();
            let dst_path = dst.join(entry.file_name());
            
            if src_path.is_dir() {
                self.copy_directory_recursive(&src_path, &dst_path).await?;
            } else {
                fs::copy(&src_path, &dst_path).await?;
            }
        }
        
        Ok(())
    }

    /// Get the output directory
    pub fn output_dir(&self) -> &PathBuf {
        &self.output_dir
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_desktop_capture_creation() {
        let config = UdsConfig::default();
        let capture = DesktopCapture::new(config).unwrap();
        
        assert!(capture.output_dir().ends_with("soul/desktop"));
    }

    #[test]
    fn test_desktop_environment() {
        assert_eq!(DesktopEnvironment::GNOME, DesktopEnvironment::GNOME);
        assert_ne!(DesktopEnvironment::GNOME, DesktopEnvironment::KDE);
    }

    #[test]
    fn test_extension_serialization() {
        let extension = Extension {
            uuid: "test-uuid".to_string(),
            name: "Test Extension".to_string(),
            description: Some("Test description".to_string()),
            version: Some("1.0.0".to_string()),
            enabled: true,
            url: Some("https://example.com".to_string()),
            metadata: HashMap::new(),
        };

        let json = serde_json::to_string(&extension).unwrap();
        let parsed: Extension = serde_json::from_str(&json).unwrap();
        assert_eq!(extension.uuid, parsed.uuid);
        assert_eq!(extension.name, parsed.name);
    }

    #[test]
    fn test_theme_info_serialization() {
        let theme = ThemeInfo {
            gtk_theme: Some("Adwaita".to_string()),
            icon_theme: Some("Adwaita".to_string()),
            cursor_theme: Some("Adwaita".to_string()),
            shell_theme: None,
            sound_theme: None,
            metadata: HashMap::new(),
        };

        let json = serde_json::to_string(&theme).unwrap();
        let parsed: ThemeInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(theme.gtk_theme, parsed.gtk_theme);
        assert_eq!(theme.icon_theme, parsed.icon_theme);
    }
}
