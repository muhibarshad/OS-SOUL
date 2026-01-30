//! Middleware for the UDS API
//! 
//! This module contains custom middleware for authentication, logging, and other cross-cutting concerns.

use axum::{
    extract::Request,
    http::{header, StatusCode},
    middleware::Next,
    response::Response,
};
use std::time::Instant;
use tracing::{info, warn, error};

/// Request ID middleware - adds a unique ID to each request for tracing
pub async fn request_id_middleware(
    mut req: Request,
    next: Next,
) -> Response {
    let request_id = uuid::Uuid::new_v4().to_string();
    req.headers_mut().insert(
        "x-request-id",
        header::HeaderValue::from_str(&request_id).unwrap(),
    );
    
    let response = next.run(req).await;
    response
}

/// Authentication middleware (placeholder for future JWT implementation)
pub async fn auth_middleware(
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // TODO: Implement JWT authentication
    // For now, just pass through
    Ok(next.run(req).await)
}

/// Rate limiting middleware (backup for tower-governor)
pub async fn rate_limit_middleware(
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // TODO: Implement custom rate limiting if needed
    Ok(next.run(req).await)
}

/// Security headers middleware
pub async fn security_headers_middleware(
    req: Request,
    next: Next,
) -> Response {
    let mut response = next.run(req).await;
    
    let headers = response.headers_mut();
    
    // Add security headers
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        header::HeaderValue::from_static("nosniff"),
    );
    headers.insert(
        header::X_FRAME_OPTIONS,
        header::HeaderValue::from_static("DENY"),
    );
    headers.insert(
        header::X_XSS_PROTECTION,
        header::HeaderValue::from_static("1; mode=block"),
    );
    headers.insert(
        header::REFERRER_POLICY,
        header::HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    
    response
}

/// API version middleware - ensures API version header is present
pub async fn api_version_middleware(
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Check for API version header
    if let Some(version) = req.headers().get("api-version") {
        if let Ok(version_str) = version.to_str() {
            if version_str != "v1" {
                warn!("Unsupported API version: {}", version_str);
                return Err(StatusCode::NOT_FOUND);
            }
        }
    }
    
    Ok(next.run(req).await)
}

/// Request validation middleware - validates common request properties
pub async fn request_validation_middleware(
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Validate content-type for POST/PUT requests
    if matches!(req.method(), axum::http::Method::POST | axum::http::Method::PUT) {
        if let Some(content_type) = req.headers().get(header::CONTENT_TYPE) {
            let content_type_str = content_type.to_str().unwrap_or("");
            if !content_type_str.starts_with("application/json") {
                warn!("Invalid content-type: {}", content_type_str);
                return Err(StatusCode::UNSUPPORTED_MEDIA_TYPE);
            }
        }
    }
    
    Ok(next.run(req).await)
}

/// Compression middleware - compresses responses for large payloads
pub async fn compression_middleware(
    req: Request,
    next: Next,
) -> Response {
    // TODO: Implement response compression
    next.run(req).await
}

/// Cache control middleware - adds cache headers to responses
pub async fn cache_control_middleware(
    req: Request,
    next: Next,
) -> Response {
    let mut response = next.run(req).await;
    
    // Add cache control headers based on endpoint
    let path = req.uri().path();
    let cache_control = if path.starts_with("/api/v1/status") {
        "no-cache, no-store, must-revalidate"
    } else if path.starts_with("/api/v1/snapshots") {
        "max-age=300" // 5 minutes
    } else {
        "max-age=60" // 1 minute default
    };
    
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_str(cache_control).unwrap(),
    );
    
    response
}

/// Metrics middleware - tracks request metrics
pub async fn metrics_middleware(
    req: Request,
    next: Next,
) -> Response {
    let start = Instant::now();
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    
    let response = next.run(req).await;
    
    let duration = start.elapsed();
    let status = response.status();
    
    // TODO: Send metrics to metrics collector
    info!(
        method = %method,
        path = %path,
        status = %status,
        duration_ms = duration.as_millis(),
        "Request completed with metrics"
    );
    
    response
}

/// Health check middleware - ensures service dependencies are healthy
pub async fn health_check_middleware(
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Skip health check for the health endpoint itself
    if req.uri().path() == "/health" {
        return Ok(next.run(req).await);
    }
    
    // TODO: Check database connectivity
    // TODO: Check other service dependencies
    
    Ok(next.run(req).await)
}

/// Request size limiting middleware
pub async fn size_limit_middleware(
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    const MAX_REQUEST_SIZE: usize = 10 * 1024 * 1024; // 10MB
    
    // Check content-length header
    if let Some(content_length) = req.headers().get(header::CONTENT_LENGTH) {
        if let Ok(size_str) = content_length.to_str() {
            if let Ok(size) = size_str.parse::<usize>() {
                if size > MAX_REQUEST_SIZE {
                    warn!("Request too large: {} bytes", size);
                    return Err(StatusCode::PAYLOAD_TOO_LARGE);
                }
            }
        }
    }
    
    Ok(next.run(req).await)
}

/// CORS preflight middleware - handles OPTIONS requests
pub async fn cors_preflight_middleware(
    req: Request,
    next: Next,
) -> Response {
    if req.method() == axum::http::Method::OPTIONS {
        let mut response = Response::new(axum::body::Empty::new());
        *response.status_mut() = StatusCode::OK;
        
        let headers = response.headers_mut();
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_ORIGIN,
            header::HeaderValue::from_static("*"),
        );
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_METHODS,
            header::HeaderValue::from_static("GET, POST, PUT, DELETE, OPTIONS"),
        );
        headers.insert(
            header::ACCESS_CONTROL_ALLOW_HEADERS,
            header::HeaderValue::from_static("Content-Type, Authorization, X-Request-ID"),
        );
        headers.insert(
            header::ACCESS_CONTROL_MAX_AGE,
            header::HeaderValue::from_static("86400"),
        );
        
        return response;
    }
    
    next.run(req).await
}

/// User agent middleware - logs and validates user agents
pub async fn user_agent_middleware(
    req: Request,
    next: Next,
) -> Response {
    if let Some(user_agent) = req.headers().get(header::USER_AGENT) {
        if let Ok(user_agent_str) = user_agent.to_str() {
            // Log suspicious user agents
            if user_agent_str.contains("bot") || user_agent_str.contains("crawler") {
                info!("Bot request: {}", user_agent_str);
            }
        }
    }
    
    next.run(req).await
}

/// IP filtering middleware - filters requests by IP address
pub async fn ip_filter_middleware(
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // TODO: Implement IP filtering logic
    // For now, allow all requests
    Ok(next.run(req).await)
}

/// Request timeout middleware - adds timeout to requests
pub async fn timeout_middleware(
    req: Request,
    next: Next,
) -> Response {
    const REQUEST_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(30);
    
    let response = tokio::time::timeout(REQUEST_TIMEOUT, next.run(req)).await;
    
    match response {
        Ok(response) => response,
        Err(_) => {
            error!("Request timeout");
            let mut response = Response::new(axum::body::Empty::new());
            *response.status_mut() = StatusCode::REQUEST_TIMEOUT;
            response
        }
    }
}

/// Custom error response middleware - formats error responses consistently
pub async fn error_response_middleware(
    req: Request,
    next: Next,
) -> Response {
    let response = next.run(req).await;
    
    // If response is an error, format it consistently
    if response.status().is_client_error() || response.status().is_server_error() {
        // TODO: Format error response consistently
        // For now, just log the error
        error!(
            status = %response.status(),
            uri = %req.uri(),
            "Request failed"
        );
    }
    
    response
}

/// Request tracing middleware - adds distributed tracing
pub async fn tracing_middleware(
    req: Request,
    next: Next,
) -> Response {
    let span = tracing::info_span!(
        "http_request",
        method = %req.method(),
        uri = %req.uri(),
        version = ?req.version(),
    );
    
    let _enter = span.enter();
    next.run(req).await
}

/// Content negotiation middleware - handles content negotiation
pub async fn content_negotiation_middleware(
    req: Request,
    next: Next,
) -> Response {
    let mut response = next.run(req).await;
    
    // Add content negotiation headers
    response.headers_mut().insert(
        header::VARY,
        header::HeaderValue::from_static("Accept, Accept-Encoding"),
    );
    
    response
}

/// Request deduplication middleware - prevents duplicate requests
pub async fn deduplication_middleware(
    req: Request,
    next: Next,
) -> Response {
    // TODO: Implement request deduplication
    // For now, just pass through
    next.run(req).await
}

/// API key middleware - validates API keys
pub async fn api_key_middleware(
    req: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    // Check for API key in header
    if let Some(api_key) = req.headers().get("x-api-key") {
        if let Ok(api_key_str) = api_key.to_str() {
            // TODO: Validate API key against database
            if api_key_str == "test-api-key" {
                return Ok(next.run(req).await);
            }
        }
    }
    
    // Check for API key in query parameter
    let uri = req.uri();
    if let Some(query) = uri.query() {
        for param in query.split('&') {
            if let Some((key, value)) = param.split_once('=') {
                if key == "api_key" && value == "test-api-key" {
                    return Ok(next.run(req).await);
                }
            }
        }
    }
    
    warn!("Invalid or missing API key");
    Err(StatusCode::UNAUTHORIZED)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Method, Uri},
    };
    
    #[tokio::test]
    async fn test_request_id_middleware() {
        let request = Request::builder()
            .method(Method::GET)
            .uri("/test")
            .body(Body::empty())
            .unwrap();
        
        let response = request_id_middleware(request, Next::new(|_| async {
            Response::new(Body::empty())
        })).await;
        
        assert_eq!(response.status(), StatusCode::OK);
    }
    
    #[tokio::test]
    async fn test_security_headers_middleware() {
        let request = Request::builder()
            .method(Method::GET)
            .uri("/test")
            .body(Body::empty())
            .unwrap();
        
        let response = security_headers_middleware(request, Next::new(|_| async {
            Response::new(Body::empty())
        })).await;
        
        assert_eq!(response.status(), StatusCode::OK);
        assert!(response.headers().contains_key("x-content-type-options"));
        assert!(response.headers().contains_key("x-frame-options"));
        assert!(response.headers().contains_key("x-xss-protection"));
        assert!(response.headers().contains_key("referrer-policy"));
    }
    
    #[tokio::test]
    async fn test_api_version_middleware() {
        let request = Request::builder()
            .method(Method::GET)
            .uri("/test")
            .header("api-version", "v1")
            .body(Body::empty())
            .unwrap();
        
        let result = api_version_middleware(request, Next::new(|_| async {
            Response::new(Body::empty())
        })).await;
        
        assert!(result.is_ok());
    }
    
    #[tokio::test]
    async fn test_api_version_middleware_invalid() {
        let request = Request::builder()
            .method(Method::GET)
            .uri("/test")
            .header("api-version", "v2")
            .body(Body::empty())
            .unwrap();
        
        let result = api_version_middleware(request, Next::new(|_| async {
            Response::new(Body::empty())
        })).await;
        
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), StatusCode::NOT_FOUND);
    }
    
    #[tokio::test]
    async fn test_request_validation_middleware_valid() {
        let request = Request::builder()
            .method(Method::POST)
            .uri("/test")
            .header("content-type", "application/json")
            .body(Body::empty())
            .unwrap();
        
        let result = request_validation_middleware(request, Next::new(|_| async {
            Response::new(Body::empty())
        })).await;
        
        assert!(result.is_ok());
    }
    
    #[tokio::test]
    async fn test_request_validation_middleware_invalid() {
        let request = Request::builder()
            .method(Method::POST)
            .uri("/test")
            .header("content-type", "text/plain")
            .body(Body::empty())
            .unwrap();
        
        let result = request_validation_middleware(request, Next::new(|_| async {
            Response::new(Body::empty())
        })).await;
        
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }
}
