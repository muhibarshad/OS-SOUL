//! Configuration management for UDS
//! 
//! This module provides configuration loading, validation, and management
//! functionality for the UDS system.

pub mod config;
pub mod defaults;

pub use config::{UdsConfig, ConfigFormat};
pub use defaults::UdsDefaults;
