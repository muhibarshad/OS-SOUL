//! UDS Core Library
//! 
//! This library provides shared functionality for the UDS (OS Soul Transporter) project.

pub mod config;
pub mod database;
pub mod models;
pub mod error;

pub use error::{UdsError, UdsResult};
