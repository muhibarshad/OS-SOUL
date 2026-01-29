//! Comprehensive error handling for UDS
//! 
//! This module provides custom error types for all UDS operations,
//! including capture, restore, sync, storage, and configuration errors.

use thiserror::Error;

/// Main UDS error type
#[derive(Error, Debug)]
pub enum UdsError {
    /// Configuration-related errors
    #[error("Configuration error: {0}")]
    Config(String),

    /// Capture-related errors
    #[error("Capture error: {0}")]
    Capture(String),

    /// Restore-related errors
    #[error("Restore error: {0}")]
    Restore(String),

    /// Synchronization-related errors
    #[error("Sync error: {0}")]
    Sync(String),

    /// Git-related errors
    #[error("Git error: {0}")]
    Git(String),

    /// Storage/database-related errors
    #[error("Storage error: {0}")]
    Storage(String),

    /// Encryption-related errors
    #[error("Encryption error: {0}")]
    Encryption(String),

    /// File system I/O errors
    #[error("I/O error: {0}")]
    Io(String),

    /// Path-related errors
    #[error("Path error: {0}")]
    Path(String),

    /// Serialization/deserialization errors
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// Network-related errors
    #[error("Network error: {0}")]
    Network(String),

    /// Validation errors
    #[error("Validation error: {0}")]
    Validation(String),

    /// Permission errors
    #[error("Permission error: {0}")]
    Permission(String),

    /// Resource not found errors
    #[error("Not found: {0}")]
    NotFound(String),

    /// Timeout errors
    #[error("Timeout error: {0}")]
    Timeout(String),

    /// Authentication errors
    #[error("Authentication error: {0}")]
    Authentication(String),

    /// System compatibility errors
    #[error("Compatibility error: {0}")]
    Compatibility(String),

    /// External process errors
    #[error("Process error: {0}")]
    Process(String),

    /// Generic errors with context
    #[error("Error: {0}")]
    Generic(String),

    /// Multiple errors aggregated
    #[error("Multiple errors occurred")]
    Multiple(Vec<UdsError>),
}

impl UdsError {
    /// Create a configuration error
    pub fn config(message: impl Into<String>) -> Self {
        Self::Config(message.into())
    }

    /// Create a capture error
    pub fn capture(message: impl Into<String>) -> Self {
        Self::Capture(message.into())
    }

    /// Create a restore error
    pub fn restore(message: impl Into<String>) -> Self {
        Self::Restore(message.into())
    }

    /// Create a sync error
    pub fn sync(message: impl Into<String>) -> Self {
        Self::Sync(message.into())
    }

    /// Create a git error
    pub fn git(message: impl Into<String>) -> Self {
        Self::Git(message.into())
    }

    /// Create a storage error
    pub fn storage(message: impl Into<String>) -> Self {
        Self::Storage(message.into())
    }

    /// Create an encryption error
    pub fn encryption(message: impl Into<String>) -> Self {
        Self::Encryption(message.into())
    }

    /// Create an I/O error
    pub fn io(message: impl Into<String>) -> Self {
        Self::Io(message.into())
    }

    /// Create a path error
    pub fn path(message: impl Into<String>) -> Self {
        Self::Path(message.into())
    }

    /// Create a serialization error
    pub fn serialization(message: impl Into<String>) -> Self {
        Self::Serialization(message.into())
    }

    /// Create a network error
    pub fn network(message: impl Into<String>) -> Self {
        Self::Network(message.into())
    }

    /// Create a validation error
    pub fn validation(message: impl Into<String>) -> Self {
        Self::Validation(message.into())
    }

    /// Create a permission error
    pub fn permission(message: impl Into<String>) -> Self {
        Self::Permission(message.into())
    }

    /// Create a not found error
    pub fn not_found(message: impl Into<String>) -> Self {
        Self::NotFound(message.into())
    }

    /// Create a timeout error
    pub fn timeout(message: impl Into<String>) -> Self {
        Self::Timeout(message.into())
    }

    /// Create an authentication error
    pub fn authentication(message: impl Into<String>) -> Self {
        Self::Authentication(message.into())
    }

    /// Create a compatibility error
    pub fn compatibility(message: impl Into<String>) -> Self {
        Self::Compatibility(message.into())
    }

    /// Create a process error
    pub fn process(message: impl Into<String>) -> Self {
        Self::Process(message.into())
    }

    /// Create a generic error
    pub fn generic(message: impl Into<String>) -> Self {
        Self::Generic(message.into())
    }

    /// Create a multiple errors error
    pub fn multiple(errors: Vec<UdsError>) -> Self {
        Self::Multiple(errors)
    }

    /// Check if this is a retryable error
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Network(_) | Self::Timeout(_) | Self::Process(_) => true,
            Self::Multiple(errors) => errors.iter().any(|e| e.is_retryable()),
            _ => false,
        }
    }

    /// Check if this is a fatal error
    pub fn is_fatal(&self) -> bool {
        match self {
            Self::Permission(_) | Self::Compatibility(_) | Self::Authentication(_) => true,
            Self::Multiple(errors) => errors.iter().any(|e| e.is_fatal()),
            _ => false,
        }
    }

    /// Get error category for logging/metrics
    pub fn category(&self) -> ErrorCategory {
        match self {
            Self::Config(_) => ErrorCategory::Config,
            Self::Capture(_) => ErrorCategory::Capture,
            Self::Restore(_) => ErrorCategory::Restore,
            Self::Sync(_) | Self::Git(_) => ErrorCategory::Sync,
            Self::Storage(_) => ErrorCategory::Storage,
            Self::Encryption(_) => ErrorCategory::Encryption,
            Self::Io(_) | Self::Path(_) => ErrorCategory::FileSystem,
            Self::Serialization(_) => ErrorCategory::Serialization,
            Self::Network(_) => ErrorCategory::Network,
            Self::Validation(_) => ErrorCategory::Validation,
            Self::Permission(_) => ErrorCategory::Permission,
            Self::NotFound(_) => ErrorCategory::NotFound,
            Self::Timeout(_) => ErrorCategory::Timeout,
            Self::Authentication(_) => ErrorCategory::Authentication,
            Self::Compatibility(_) => ErrorCategory::Compatibility,
            Self::Process(_) => ErrorCategory::Process,
            Self::Generic(_) | Self::Multiple(_) => ErrorCategory::Generic,
        }
    }

    /// Get error severity level
    pub fn severity(&self) -> ErrorSeverity {
        match self {
            Self::Permission(_) | Self::Compatibility(_) | Self::Authentication(_) => ErrorSeverity::Critical,
            Self::Storage(_) | Self::Encryption(_) => ErrorSeverity::High,
            Self::Config(_) | Self::Capture(_) | Self::Restore(_) => ErrorSeverity::Medium,
            Self::Sync(_) | Self::Git(_) | Self::Network(_) | Self::Timeout(_) | Self::Process(_) => ErrorSeverity::Medium,
            Self::Io(_) | Self::Path(_) | Self::Serialization(_) | Self::Validation(_) => ErrorSeverity::Low,
            Self::NotFound(_) => ErrorSeverity::Info,
            Self::Generic(_) | Self::Multiple(_) => ErrorSeverity::Medium,
        }
    }

    /// Get suggested user action
    pub fn suggested_action(&self) -> Option<&'static str> {
        match self {
            Self::Permission(_) => Some("Check file permissions and try running with appropriate privileges"),
            Self::Config(_) => Some("Check your configuration file and environment variables"),
            Self::Network(_) => Some("Check your network connection and firewall settings"),
            Self::Storage(_) => Some("Check database permissions and disk space"),
            Self::Encryption(_) => Some("Verify encryption keys and permissions"),
            Self::NotFound(_) => Some("Verify the requested resource exists"),
            Self::Timeout(_) => Some("Try again with a longer timeout or check system load"),
            Self::Compatibility(_) => Some("Check system requirements and compatibility"),
            _ => None,
        }
    }
}

/// Error category for classification
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorCategory {
    Config,
    Capture,
    Restore,
    Sync,
    Storage,
    Encryption,
    FileSystem,
    Serialization,
    Network,
    Validation,
    Permission,
    NotFound,
    Timeout,
    Authentication,
    Compatibility,
    Process,
    Generic,
}

/// Error severity levels
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ErrorSeverity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

/// Result type alias for UDS operations
pub type UdsResult<T> = Result<T, UdsError>;

/// Error context for additional information
#[derive(Debug, Clone)]
pub struct ErrorContext {
    /// Operation being performed
    pub operation: String,
    /// Component/module where error occurred
    pub component: String,
    /// User ID if applicable
    pub user_id: Option<String>,
    /// Session ID if applicable
    pub session_id: Option<String>,
    /// Request ID if applicable
    pub request_id: Option<String>,
    /// Additional metadata
    pub metadata: std::collections::HashMap<String, String>,
}

impl ErrorContext {
    /// Create a new error context
    pub fn new(operation: &str, component: &str) -> Self {
        Self {
            operation: operation.to_string(),
            component: component.to_string(),
            user_id: None,
            session_id: None,
            request_id: None,
            metadata: std::collections::HashMap::new(),
        }
    }

    /// Add user ID to context
    pub fn with_user_id(mut self, user_id: &str) -> Self {
        self.user_id = Some(user_id.to_string());
        self
    }

    /// Add session ID to context
    pub fn with_session_id(mut self, session_id: &str) -> Self {
        self.session_id = Some(session_id.to_string());
        self
    }

    /// Add request ID to context
    pub fn with_request_id(mut self, request_id: &str) -> Self {
        self.request_id = Some(request_id.to_string());
        self
    }

    /// Add metadata to context
    pub fn with_metadata(mut self, key: &str, value: &str) -> Self {
        self.metadata.insert(key.to_string(), value.to_string());
        self
    }
}

/// Enhanced error with context
#[derive(Error, Debug)]
#[error("{error}")]
pub struct ContextualError {
    #[source]
    pub error: UdsError,
    pub context: ErrorContext,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl ContextualError {
    /// Create a new contextual error
    pub fn new(error: UdsError, context: ErrorContext) -> Self {
        Self {
            error,
            context,
            timestamp: chrono::Utc::now(),
        }
    }

    /// Add context to an existing error
    pub fn with_context(error: UdsError, operation: &str, component: &str) -> Self {
        Self::new(error, ErrorContext::new(operation, component))
    }
}

/// Convert from std::io::Error
impl From<std::io::Error> for UdsError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error.to_string())
    }
}

/// Convert from serde_json::Error
impl From<serde_json::Error> for UdsError {
    fn from(error: serde_json::Error) -> Self {
        Self::Serialization(error.to_string())
    }
}

/// Convert from sqlx::Error
impl From<sqlx::Error> for UdsError {
    fn from(error: sqlx::Error) -> Self {
        Self::Storage(error.to_string())
    }
}

/// Convert from git2::Error
impl From<git2::Error> for UdsError {
    fn from(error: git2::Error) -> Self {
        Self::Git(error.to_string())
    }
}

/// Convert from walkdir::Error
impl From<walkdir::Error> for UdsError {
    fn from(error: walkdir::Error) -> Self {
        Self::Io(error.to_string())
    }
}

/// Convert from regex::Error
impl From<regex::Error> for UdsError {
    fn from(error: regex::Error) -> Self {
        Self::Validation(format!("Invalid regex pattern: {}", error))
    }
}

/// Convert from chrono::ParseError
impl From<chrono::ParseError> for UdsError {
    fn from(error: chrono::ParseError) -> Self {
        Self::Serialization(format!("Date/time parsing error: {}", error))
    }
}

/// Convert from url::ParseError
impl From<url::ParseError> for UdsError {
    fn from(error: url::ParseError) -> Self {
        Self::Validation(format!("URL parsing error: {}", error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        let error = UdsError::config("Invalid configuration");
        assert!(matches!(error, UdsError::Config(_)));
        assert_eq!(error.category(), ErrorCategory::Config);
        assert_eq!(error.severity(), ErrorSeverity::Medium);
    }

    #[test]
    fn test_error_retryable() {
        assert!(UdsError::network("Connection failed").is_retryable());
        assert!(!UdsError::permission("Access denied").is_retryable());
    }

    #[test]
    fn test_error_fatal() {
        assert!(UdsError::permission("Access denied").is_fatal());
        assert!(!UdsError::network("Connection failed").is_fatal());
    }

    #[test]
    fn test_error_context() {
        let context = ErrorContext::new("capture", "packages")
            .with_user_id("user123")
            .with_session_id("session456")
            .with_metadata("package_manager", "apt");
        
        assert_eq!(context.operation, "capture");
        assert_eq!(context.component, "packages");
        assert_eq!(context.user_id, Some("user123".to_string()));
        assert_eq!(context.session_id, Some("session456".to_string()));
        assert_eq!(context.metadata.get("package_manager"), Some(&"apt".to_string()));
    }

    #[test]
    fn test_contextual_error() {
        let base_error = UdsError::capture("Failed to capture packages");
        let contextual = ContextualError::with_context(base_error, "system_capture", "package_capture");
        
        assert_eq!(contextual.context.operation, "system_capture");
        assert_eq!(contextual.context.component, "package_capture");
    }

    #[test]
    fn test_error_conversions() {
        let io_error = std::io::Error::new(std::io::ErrorKind::NotFound, "File not found");
        let uds_error: UdsError = io_error.into();
        assert!(matches!(uds_error, UdsError::Io(_)));
        
        let json_error = serde_json::Error::syntax(serde_json::error::ErrorCode::ExpectedColon, 1, 1);
        let uds_error: UdsError = json_error.into();
        assert!(matches!(uds_error, UdsError::Serialization(_)));
    }
}
