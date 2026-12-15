//! UDS Core Library
//! 
//! This is the core library for the UDS (OS Soul Transporter) project.
//! It provides the main functionality for capturing, storing, and restoring
//! Ubuntu system configurations and user data.
//!
//! ## Architecture
//!
//! The library is organized into several key modules:
//!
//! - **config**: Configuration management and default values
//! - **capture**: System state capture (packages, dotfiles, desktop settings)
//! - **restore**: System restoration and installation
//! - **sync**: Git operations and change synchronization
//! - **storage**: SQLite database operations and models
//! - **error**: Custom error types for the UDS ecosystem
//! - **utils**: Helper functions and utilities
//!
//! ## Example Usage
//!
//! ```rust,no_run
//! use uds_core::{UdsConfig, UdsEngine};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let config = UdsConfig::load()?;
//!     let engine = UdsEngine::new(config);
//!     
//!     // Capture system state
//!     let session = engine.capture_system().await?;
//!     
//!     // Restore system state
//!     engine.restore_system(&session.id).await?;
//!     
//!     Ok(())
//! }
//! ```

pub mod config;
pub mod capture;
pub mod restore;
pub mod sync;
pub mod storage;
pub mod error;
pub mod utils;

// Re-export commonly used types
pub use config::{UdsConfig, UdsDefaults};
pub use error::{UdsError, UdsResult};
pub use storage::{UdsStorage, TransportSession, SessionStatus};
pub use capture::{SystemCapture, CaptureOptions};
pub use restore::{SystemRestore, RestoreOptions};
pub use sync::{GitSync, ChangeDetector};

/// Main UDS engine that coordinates all operations
pub struct UdsEngine {
    config: UdsConfig,
    storage: UdsStorage,
    capture: SystemCapture,
    restore: SystemRestore,
    sync: GitSync,
}

impl UdsEngine {
    /// Create a new UDS engine instance
    pub async fn new(config: UdsConfig) -> UdsResult<Self> {
        let storage = UdsStorage::new(&config.database_url).await?;
        let capture = SystemCapture::new(config.clone());
        let restore = SystemRestore::new(config.clone());
        let sync = GitSync::new(&config.sync_directory)?;

        Ok(Self {
            config,
            storage,
            capture,
            restore,
            sync,
        })
    }

    /// Get the current configuration
    pub fn config(&self) -> &UdsConfig {
        &self.config
    }

    /// Get access to the storage layer
    pub fn storage(&self) -> &UdsStorage {
        &self.storage
    }

    /// Get access to the capture system
    pub fn capture(&self) -> &SystemCapture {
        &self.capture
    }

    /// Get access to the restore system
    pub fn restore(&self) -> &SystemRestore {
        &self.restore
    }

    /// Get access to the sync system
    pub fn sync(&self) -> &GitSync {
        &self.sync
    }

    /// Initialize the UDS environment
    pub async fn initialize(&self) -> UdsResult<()> {
        // Initialize storage
        self.storage.migrate().await?;
        
        // Initialize sync repository
        if !self.sync.is_initialized()? {
            self.sync.init().await?;
        }
        
        tracing::info!("UDS engine initialized successfully");
        Ok(())
    }

    /// Perform a complete system capture
    pub async fn capture_system(&self) -> UdsResult<TransportSession> {
        tracing::info!("Starting system capture");
        
        let options = CaptureOptions::default();
        let session = self.capture.capture_all(options).await?;
        
        tracing::info!("System capture completed: {}", session.id);
        Ok(session)
    }

    /// Perform a complete system restore
    pub async fn restore_system(&self, session: &TransportSession) -> UdsResult<RestoreResult> {
        tracing::info!("Starting system restore from session: {}", session.id);
        
        let options = RestoreOptions::default();
        let result = self.restore.restore_all(session, options).await?;
        
        tracing::info!("System restore completed successfully");
        Ok(result)
    }

    /// Perform a complete system restore by session ID
    pub async fn restore_system_by_id(&self, session_id: &str) -> UdsResult<()> {
        tracing::info!("Starting system restore from session: {}", session_id);
        
        let session = self.storage.get_session(session_id).await?
            .ok_or_else(|| UdsError::NotFound(format!("Session {}", session_id)))?;
        
        let options = RestoreOptions::default();
        self.restore.restore_all(&session, options).await?;
        
        tracing::info!("System restore completed");
        Ok(())
    }

    /// Sync changes to remote repository
    pub async fn sync_changes(&self) -> UdsResult<()> {
        tracing::info!("Syncing changes to remote repository");
        
        self.sync.push().await?;
        
        tracing::info!("Changes synced successfully");
        Ok(())
    }

    /// Detect system changes
    pub async fn detect_changes(&self) -> UdsResult<Vec<String>> {
        tracing::info!("Detecting system changes");
        
        let changes = self.sync.detect_changes().await?;
        
        tracing::info!("Detected {} changes", changes.len());
        Ok(changes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uds_engine_creation() {
        let config = UdsConfig::default();
        let result = UdsEngine::new(config);
        
        assert!(result.is_ok());
    }
}
