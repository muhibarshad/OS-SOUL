//! Desktop settings capture functionality for UDS
//! 
//! This module handles capturing desktop environment settings,
//! including GNOME, KDE, XFCE, and other desktop configurations.

use crate::config::UdsConfig;
use crate::error::{UdsError, UdsResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Command;
use tokio::process::Command as AsyncCommand;

/// Desktop settings structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopSettings {
    /// Desktop environment name
    pub desktop_environment: Option<String>,
    
    /// Desktop version
    pub version: Option<String>,
    
    /// Theme settings
    pub theme: ThemeSettings,
    
    /// Font settings
    pub fonts: FontSettings,
    
    /// Wallpaper settings
    pub wallpaper: WallpaperSettings,
    
    /// Panel and dock settings
    pub panels: Vec<PanelSettings>,
    
    /// Keyboard shortcuts
    pub keyboard_shortcuts: HashMap<String, String>,
    
    /// Mouse and touchpad settings
    pub input: InputSettings,
    
    /// Display settings
    pub display: DisplaySettings,
    
    /// Application preferences
    pub applications: ApplicationSettings,
    
    /// Power management settings
    pub power: PowerSettings,
    
    /// Network and connectivity settings
    pub network: NetworkSettings,
    
    /// Accessibility settings
    pub accessibility: AccessibilitySettings,
    
    /// Custom dconf/gsettings keys
    pub custom_settings: HashMap<String, HashMap<String, serde_json::Value>>,
}

/// Theme settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeSettings {
    /// GTK theme name
    pub gtk_theme: Option<String>,
    
    /// Icon theme name
    pub icon_theme: Option<String>,
    
    /// Cursor theme name
    pub cursor_theme: Option<String>,
    
    /// Window manager theme
    pub window_theme: Option<String>,
    
    /// Dark mode enabled
    pub dark_mode: bool,
    
    /// Accent colors
    pub accent_colors: Option<HashMap<String, String>>,
}

/// Font settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontSettings {
    /// Default font family
    pub default_font: Option<String>,
    
    /// Document font family
    pub document_font: Option<String>,
    
    /// Monospace font family
    pub monospace_font: Option<String>,
    
    /// Font sizes
    pub font_sizes: FontSizes,
    
    /// Font hinting
    pub hinting: Option<String>,
    
    /// Font antialiasing
    pub antialiasing: bool,
}

/// Font sizes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FontSizes {
    /// Default font size
    pub default: f64,
    
    /// Document font size
    pub document: f64,
    
    /// Monospace font size
    pub monospace: f64,
    
    /// Window title font size
    pub window_title: f64,
}

/// Wallpaper settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperSettings {
    /// Wallpaper file path
    pub file_path: Option<String>,
    
    /// Wallpaper mode (stretch, center, tile, etc.)
    pub mode: Option<String>,
    
    /// Background color
    pub background_color: Option<String>,
    
    /// Slideshow settings
    pub slideshow: Option<SlideshowSettings>,
}

/// Slideshow settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlideshowSettings {
    /// Enabled
    pub enabled: bool,
    
    /// Image directories
    pub directories: Vec<String>,
    
    /// Change interval in seconds
    pub interval_seconds: u32,
    
    /// Random order
    pub random_order: bool,
}

/// Panel settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelSettings {
    /// Panel identifier
    pub id: String,
    
    /// Panel position (top, bottom, left, right)
    pub position: String,
    
    /// Panel size
    pub size: u32,
    
    /// Auto-hide enabled
    pub auto_hide: bool,
    
    /// Panel applets
    pub applets: Vec<AppletInfo>,
}

/// Applet information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppletInfo {
    /// Applet name
    pub name: String,
    
    /// Applet type
    pub applet_type: String,
    
    /// Applet position on panel
    pub position: u32,
    
    /// Applet configuration
    pub config: HashMap<String, serde_json::Value>,
}

/// Input device settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputSettings {
    /// Keyboard settings
    pub keyboard: KeyboardSettings,
    
    /// Mouse settings
    pub mouse: MouseSettings,
    
    /// Touchpad settings
    pub touchpad: TouchpadSettings,
}

/// Keyboard settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyboardSettings {
    /// Keyboard layout
    pub layout: Option<String>,
    
    /// Keyboard variant
    pub variant: Option<String>,
    
    /// Repeat delay in milliseconds
    pub repeat_delay: u32,
    
    /// Repeat rate in characters per second
    pub repeat_rate: u32,
}

/// Mouse settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MouseSettings {
    /// Primary button (left/right)
    pub primary_button: String,
    
    /// Acceleration profile
    pub acceleration: Option<String>,
    
    /// Sensitivity
    pub sensitivity: f64,
    
    /// Natural scrolling
    pub natural_scrolling: bool,
}

/// Touchpad settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TouchpadSettings {
    /// Enabled
    pub enabled: bool,
    
    /// Tap to click
    pub tap_to_click: bool,
    
    /// Two-finger scrolling
    pub two_finger_scroll: bool,
    
    /// Natural scrolling
    pub natural_scrolling: bool,
    
    /// Disable while typing
    pub disable_while_typing: bool,
}

/// Display settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplaySettings {
    /// Primary display
    pub primary_display: Option<String>,
    
    /// Display configurations
    pub displays: Vec<DisplayConfig>,
    
    /// Night light settings
    pub night_light: NightLightSettings,
}

/// Display configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayConfig {
    /// Display name
    pub name: String,
    
    /// Resolution
    pub resolution: (u32, u32),
    
    /// Refresh rate
    pub refresh_rate: f64,
    
    /// Scale factor
    pub scale_factor: f64,
    
    /// Rotation
    pub rotation: String,
    
    /// Position (x, y)
    pub position: (i32, i32),
    
    /// Primary display
    pub primary: bool,
}

/// Night light settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NightLightSettings {
    /// Enabled
    pub enabled: bool,
    
    /// Temperature (Kelvin)
    pub temperature: u32,
    
    /// Schedule (automatic, sunset, custom)
    pub schedule: String,
    
    /// Start time (HH:MM)
    pub start_time: Option<String>,
    
    /// End time (HH:MM)
    pub end_time: Option<String>,
}

/// Application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationSettings {
    /// Default applications for file types
    pub default_applications: HashMap<String, String>,
    
    /// Startup applications
    pub startup_applications: Vec<StartupApp>,
    
    /// Favorite applications (dock/launcher)
    pub favorite_applications: Vec<String>,
}

/// Startup application
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartupApp {
    /// Application name
    pub name: String,
    
    /// Command to execute
    pub command: String,
    
    /// Delay in seconds
    pub delay: u32,
    
    /// Enabled
    pub enabled: bool,
}

/// Power settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PowerSettings {
    /// Power profile (performance, balanced, power-saver)
    pub profile: String,
    
    /// Sleep settings
    pub sleep: SleepSettings,
    
    /// Battery settings
    pub battery: BatterySettings,
}

/// Sleep settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SleepSettings {
    /// Display sleep timeout (seconds)
    pub display_sleep: u32,
    
    /// Computer sleep timeout (seconds)
    pub computer_sleep: u32,
    
    /// Sleep when lid is closed (laptop)
    pub sleep_on_lid_close: bool,
}

/// Battery settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatterySettings {
    /// Critical battery level (%)
    pub critical_level: u8,
    
    /// Low battery level (%)
    pub low_level: u8,
    
    /// Action on critical battery
    pub critical_action: String,
    
    /// Show battery percentage
    pub show_percentage: bool,
}

/// Network settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetworkSettings {
    /// Network manager settings
    pub network_manager: HashMap<String, serde_json::Value>,
    
    /// VPN settings
    pub vpn_connections: Vec<VpnConnection>,
    
    /// Proxy settings
    pub proxy: ProxySettings,
}

/// VPN connection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VpnConnection {
    /// Connection name
    pub name: String,
    
    /// VPN type
    pub vpn_type: String,
    
    /// Auto-connect
    pub auto_connect: bool,
    
    /// Connection configuration
    pub config: HashMap<String, serde_json::Value>,
}

/// Proxy settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxySettings {
    /// Proxy mode (none, manual, auto)
    pub mode: String,
    
    /// HTTP proxy URL
    pub http_proxy: Option<String>,
    
    /// HTTPS proxy URL
    pub https_proxy: Option<String>,
    
    /// SOCKS proxy URL
    pub socks_proxy: Option<String>,
    
    /// Proxy auto-config URL
    pub auto_config_url: Option<String>,
    
    /// Proxy bypass hosts
    pub bypass_hosts: Vec<String>,
}

/// Accessibility settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessibilitySettings {
    /// High contrast mode
    pub high_contrast: bool,
    
    /// Large text
    pub large_text: bool,
    
    /// Screen reader
    pub screen_reader: bool,
    
    /// Sticky keys
    pub sticky_keys: bool,
    
    /// Slow keys
    pub slow_keys: bool,
    
    /// Visual alerts
    pub visual_alerts: bool,
}

/// Desktop capture result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopCaptureResult {
    /// Desktop environment detected
    pub desktop_environment: Option<String>,
    
    /// Settings captured
    pub settings: DesktopSettings,
    
    /// Capture duration in milliseconds
    pub duration_ms: u64,
    
    /// Output file path
    pub output_file: std::path::PathBuf,
}

/// Desktop capture interface
pub struct DesktopCapture {
    config: UdsConfig,
}

impl DesktopCapture {
    /// Create a new desktop capture instance
    pub fn new(config: UdsConfig) -> Self {
        Self { config }
    }

    /// Capture desktop settings
    pub async fn capture(&self) -> UdsResult<DesktopCaptureResult> {
        let start_time = std::time::Instant::now();
        
        tracing::info!("Starting desktop settings capture");

        let desktop_env = self.detect_desktop_environment().await?;
        let mut settings = DesktopSettings {
            desktop_environment: desktop_env.clone(),
            version: None,
            theme: ThemeSettings::default(),
            fonts: FontSettings::default(),
            wallpaper: WallpaperSettings::default(),
            panels: vec![],
            keyboard_shortcuts: HashMap::new(),
            input: InputSettings::default(),
            display: DisplaySettings::default(),
            applications: ApplicationSettings::default(),
            power: PowerSettings::default(),
            network: NetworkSettings::default(),
            accessibility: AccessibilitySettings::default(),
            custom_settings: HashMap::new(),
        };

        // Capture settings based on desktop environment
        match desktop_env.as_deref() {
            Some("gnome" | "ubuntu") => {
                self.capture_gnome_settings(&mut settings).await?;
            }
            Some("kde") => {
                self.capture_kde_settings(&mut settings).await?;
            }
            Some("xfce") => {
                self.capture_xfce_settings(&mut settings).await?;
            }
            _ => {
                self.capture_generic_settings(&mut settings).await?;
            }
        }

        // Save settings to file
        let output_file = self.save_settings(&settings).await?;

        let duration = start_time.elapsed().as_millis() as u64;

        tracing::info!("Desktop settings capture completed in {} ms", duration);

        Ok(DesktopCaptureResult {
            desktop_environment,
            settings,
            duration_ms: duration,
            output_file,
        })
    }

    /// Detect the current desktop environment
    async fn detect_desktop_environment(&self) -> UdsResult<Option<String>> {
        // Check XDG_CURRENT_DESKTOP
        if let Ok(xdg_desktop) = std::env::var("XDG_CURRENT_DESKTOP") {
            let desktop = xdg_desktop.to_lowercase();
            if desktop.contains("gnome") {
                return Ok(Some("gnome".to_string()));
            } else if desktop.contains("kde") {
                return Ok(Some("kde".to_string()));
            } else if desktop.contains("xfce") {
                return Ok(Some("xfce".to_string()));
            } else if desktop.contains("ubuntu") {
                return Ok(Some("ubuntu".to_string()));
            }
        }

        // Check DESKTOP_SESSION
        if let Ok(desktop_session) = std::env::var("DESKTOP_SESSION") {
            let session = desktop_session.to_lowercase();
            if session.contains("gnome") {
                return Ok(Some("gnome".to_string()));
            } else if session.contains("kde") {
                return Ok(Some("kde".to_string()));
            } else if session.contains("xfce") {
                return Ok(Some("xfce".to_string()));
            }
        }

        // Try to detect by running processes
        if self.is_process_running("gnome-shell").await? {
            return Ok(Some("gnome".to_string()));
        } else if self.is_process_running("plasmashell").await? {
            return Ok(Some("kde".to_string()));
        } else if self.is_process_running("xfce4-session").await? {
            return Ok(Some("xfce".to_string()));
        }

        Ok(None)
    }

    /// Check if a process is running
    async fn is_process_running(&self, process_name: &str) -> UdsResult<bool> {
        let output = AsyncCommand::new("pgrep")
            .arg("-x")
            .arg(process_name)
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to run pgrep: {}", e)))?;

        Ok(output.status.success())
    }

    /// Capture GNOME desktop settings
    async fn capture_gnome_settings(&self, settings: &mut DesktopSettings) -> UdsResult<()> {
        tracing::debug!("Capturing GNOME settings");

        // Get GNOME version
        if let Ok(output) = AsyncCommand::new("gnome-shell")
            .args(["--version"])
            .output()
            .await
        {
            if output.status.success() {
                let version_str = String::from_utf8_lossy(&output.stdout);
                settings.version = Some(version_str.trim().to_string());
            }
        }

        // Capture theme settings
        self.capture_gsettings_value("org.gnome.desktop.interface", "gtk-theme", &mut settings.theme.gtk_theme).await?;
        self.capture_gsettings_value("org.gnome.desktop.interface", "icon-theme", &mut settings.theme.icon_theme).await?;
        self.capture_gsettings_value("org.gnome.desktop.interface", "cursor-theme", &mut settings.theme.cursor_theme).await?;
        
        let mut dark_mode = false;
        self.capture_gsettings_value("org.gnome.desktop.interface", "gtk-theme", &mut dark_mode).await?;
        settings.theme.dark_mode = dark_mode;

        // Capture font settings
        self.capture_gsettings_value("org.gnome.desktop.interface", "font-name", &mut settings.fonts.default_font).await?;
        self.capture_gsettings_value("org.gnome.desktop.interface", "document-font-name", &mut settings.fonts.document_font).await?;
        self.capture_gsettings_value("org.gnome.desktop.interface", "monospace-font-name", &mut settings.fonts.monospace_font).await?;
        
        self.capture_gsettings_value("org.gnome.desktop.interface", "font-size", &mut settings.fonts.font_sizes.default).await?;
        self.capture_gsettings_value("org.gnome.desktop.interface", "document-font-size", &mut settings.fonts.font_sizes.document).await?;
        self.capture_gsettings_value("org.gnome.desktop.interface", "monospace-font-size", &mut settings.fonts.font_sizes.monospace).await?;

        // Capture wallpaper settings
        self.capture_gsettings_value("org.gnome.desktop.background", "picture-uri", &mut settings.wallpaper.file_path).await?;
        self.capture_gsettings_value("org.gnome.desktop.background", "picture-options", &mut settings.wallpaper.mode).await?;
        self.capture_gsettings_value("org.gnome.desktop.background", "primary-color", &mut settings.wallpaper.background_color).await?;

        // Capture input settings
        self.capture_gsettings_value("org.gnome.desktop.input-sources", "sources", &mut settings.input.keyboard.layout).await?;
        self.capture_gsettings_value("org.gnome.desktop.peripherals.mouse", "natural-scroll", &mut settings.input.mouse.natural_scrolling).await?;
        self.capture_gsettings_value("org.gnome.desktop.peripherals.touchpad", "tap-to-click", &mut settings.input.touchpad.tap_to_click).await?;

        // Capture display settings
        self.capture_gsettings_value("org.gnome.settings-daemon.plugins.color", "night-light-enabled", &mut settings.display.night_light.enabled).await?;
        self.capture_gsettings_value("org.gnome.settings-daemon.plugins.color", "night-light-temperature", &mut settings.display.night_light.temperature).await?;

        // Capture favorite applications
        self.capture_gsettings_value("org.gnome.shell", "favorite-apps", &mut settings.applications.favorite_applications).await?;

        Ok(())
    }

    /// Capture KDE desktop settings
    async fn capture_kde_settings(&self, _settings: &mut DesktopSettings) -> UdsResult<()> {
        tracing::debug!("Capturing KDE settings");
        
        // TODO: Implement KDE settings capture
        // This would involve reading KDE config files and using kconfig commands
        
        Ok(())
    }

    /// Capture XFCE desktop settings
    async fn capture_xfce_settings(&self, _settings: &mut DesktopSettings) -> UdsResult<()> {
        tracing::debug!("Capturing XFCE settings");
        
        // TODO: Implement XFCE settings capture
        // This would involve reading XFCE config files from ~/.config/xfce4/
        
        Ok(())
    }

    /// Capture generic desktop settings
    async fn capture_generic_settings(&self, _settings: &mut DesktopSettings) -> UdsResult<()> {
        tracing::debug!("Capturing generic desktop settings");
        
        // TODO: Implement generic settings capture
        // This would try to capture common settings from various locations
        
        Ok(())
    }

    /// Capture a gsettings value
    async fn capture_gsettings_value<T>(&self, schema: &str, key: &str, target: &mut T) -> UdsResult<()>
    where
        T: serde::de::DeserializeOwned,
    {
        let output = AsyncCommand::new("gsettings")
            .args(["get", schema, key])
            .output()
            .await
            .map_err(|e| UdsError::Capture(format!("Failed to run gsettings: {}", e)))?;

        if output.status.success() {
            let value_str = String::from_utf8_lossy(&output.stdout).trim();
            
            // Parse the value based on type
            if let Ok(parsed) = self.parse_gsettings_value(value_str) {
                *target = parsed;
            }
        }

        Ok(())
    }

    /// Parse gsettings value string into appropriate type
    fn parse_gsettings_value<T>(&self, value: &str) -> UdsResult<T>
    where
        T: serde::de::DeserializeOwned,
    {
        // Handle different gsettings output formats
        let processed_value = if value.starts_with('[') && value.ends_with(']') {
            // Array format - keep as is for JSON parsing
            value
        } else if value.starts_with('\'') && value.ends_with('\'') {
            // String format - remove quotes
            &value[1..value.len()-1]
        } else if value == "true" || value == "false" {
            // Boolean format - keep as is
            value
        } else if value.parse::<f64>().is_ok() {
            // Number format - keep as is
            value
        } else {
            // Default to quoted string
            &format!("\"{}\"", value)
        };

        serde_json::from_str(processed_value)
            .map_err(|e| UdsError::Serialization(format!("Failed to parse gsettings value '{}': {}", value, e)))
    }

    /// Save settings to file
    async fn save_settings(&self, settings: &DesktopSettings) -> UdsResult<std::path::PathBuf> {
        let output_dir = &self.config.data_directory;
        std::fs::create_dir_all(output_dir)
            .map_err(|e| UdsError::Io(format!("Failed to create output directory: {}", e)))?;

        let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");
        let output_file = output_dir.join(format!("desktop_settings_{}.json", timestamp));

        let json = serde_json::to_string_pretty(settings)
            .map_err(|e| UdsError::Serialization(format!("Failed to serialize desktop settings: {}", e)))?;

        tokio::fs::write(&output_file, json).await
            .map_err(|e| UdsError::Io(format!("Failed to write desktop settings file: {}", e)))?;

        Ok(output_file)
    }
}

impl Default for ThemeSettings {
    fn default() -> Self {
        Self {
            gtk_theme: None,
            icon_theme: None,
            cursor_theme: None,
            window_theme: None,
            dark_mode: false,
            accent_colors: None,
        }
    }
}

impl Default for FontSettings {
    fn default() -> Self {
        Self {
            default_font: None,
            document_font: None,
            monospace_font: None,
            font_sizes: FontSizes::default(),
            hinting: None,
            antialiasing: true,
        }
    }
}

impl Default for FontSizes {
    fn default() -> Self {
        Self {
            default: 11.0,
            document: 11.0,
            monospace: 11.0,
            window_title: 11.0,
        }
    }
}

impl Default for WallpaperSettings {
    fn default() -> Self {
        Self {
            file_path: None,
            mode: None,
            background_color: None,
            slideshow: None,
        }
    }
}

impl Default for InputSettings {
    fn default() -> Self {
        Self {
            keyboard: KeyboardSettings::default(),
            mouse: MouseSettings::default(),
            touchpad: TouchpadSettings::default(),
        }
    }
}

impl Default for KeyboardSettings {
    fn default() -> Self {
        Self {
            layout: None,
            variant: None,
            repeat_delay: 660,
            repeat_rate: 25,
        }
    }
}

impl Default for MouseSettings {
    fn default() -> Self {
        Self {
            primary_button: "left".to_string(),
            acceleration: None,
            sensitivity: 0.0,
            natural_scrolling: false,
        }
    }
}

impl Default for TouchpadSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            tap_to_click: true,
            two_finger_scroll: true,
            natural_scrolling: false,
            disable_while_typing: true,
        }
    }
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            primary_display: None,
            displays: vec![],
            night_light: NightLightSettings::default(),
        }
    }
}

impl Default for NightLightSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            temperature: 4000,
            schedule: "automatic".to_string(),
            start_time: None,
            end_time: None,
        }
    }
}

impl Default for ApplicationSettings {
    fn default() -> Self {
        Self {
            default_applications: HashMap::new(),
            startup_applications: vec![],
            favorite_applications: vec![],
        }
    }
}

impl Default for PowerSettings {
    fn default() -> Self {
        Self {
            profile: "balanced".to_string(),
            sleep: SleepSettings::default(),
            battery: BatterySettings::default(),
        }
    }
}

impl Default for SleepSettings {
    fn default() -> Self {
        Self {
            display_sleep: 600,
            computer_sleep: 1800,
            sleep_on_lid_close: true,
        }
    }
}

impl Default for BatterySettings {
    fn default() -> Self {
        Self {
            critical_level: 5,
            low_level: 20,
            critical_action: "hibernate".to_string(),
            show_percentage: true,
        }
    }
}

impl Default for NetworkSettings {
    fn default() -> Self {
        Self {
            network_manager: HashMap::new(),
            vpn_connections: vec![],
            proxy: ProxySettings::default(),
        }
    }
}

impl Default for ProxySettings {
    fn default() -> Self {
        Self {
            mode: "none".to_string(),
            http_proxy: None,
            https_proxy: None,
            socks_proxy: None,
            auto_config_url: None,
            bypass_hosts: vec![],
        }
    }
}

impl Default for AccessibilitySettings {
    fn default() -> Self {
        Self {
            high_contrast: false,
            large_text: false,
            screen_reader: false,
            sticky_keys: false,
            slow_keys: false,
            visual_alerts: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_desktop_settings_serialization() {
        let settings = DesktopSettings::default();
        let json = serde_json::to_string(&settings).unwrap();
        let parsed: DesktopSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(settings.desktop_environment, parsed.desktop_environment);
    }

    #[test]
    fn test_theme_settings_default() {
        let theme = ThemeSettings::default();
        assert!(!theme.dark_mode);
        assert!(theme.gtk_theme.is_none());
    }

    #[test]
    fn test_desktop_capture_creation() {
        let config = UdsConfig::default();
        let capture = DesktopCapture::new(config);
        // Should not panic
    }
}
