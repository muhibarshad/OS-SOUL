//! Integration tests for the UDS API

use axum::{body::Body, http::{Request, StatusCode, Method}, Router};
use serde_json::{json, Value};
use tower::ServiceExt;
use uds_api::{create_api_state, create_router};
use uds_core::{config::UdsConfig, storage::Database};

async fn create_test_app() -> Router {
    let config = UdsConfig::default();
    let database = Database::new_in_memory().await.unwrap();
    let state = create_api_state(config, database).await.unwrap();
    create_router(state)
}

#[tokio::test]
async fn test_health_endpoint() {
    let app = create_test_app().await;
    
    let request = Request::builder()
        .method(Method::GET)
        .uri("/health")
        .body(Body::empty())
        .unwrap();
    
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_status_endpoint() {
    let app = create_test_app().await;
    
    let request = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/status")
        .body(Body::empty())
        .unwrap();
    
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_list_snapshots() {
    let app = create_test_app().await;
    
    let request = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/snapshots")
        .body(Body::empty())
        .unwrap();
    
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_create_snapshot() {
    let app = create_test_app().await;
    
    let snapshot_request = json!({
        "description": "Test snapshot",
        "capture_packages": true,
        "capture_dotfiles": true,
        "capture_desktop": false,
        "capture_vault": false,
        "tags": ["test"],
        "encrypt": false
    });
    
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/snapshots")
        .header("content-type", "application/json")
        .body(Body::from(snapshot_request.to_string()))
        .unwrap();
    
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn test_list_packages() {
    let app = create_test_app().await;
    
    let request = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/packages")
        .body(Body::empty())
        .unwrap();
    
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_trigger_sync() {
    let app = create_test_app().await;
    
    let sync_request = json!({
        "sync_type": "bidirectional",
        "force": false,
        "components": ["packages", "dotfiles"],
        "skip_packages": false,
        "dry_run": false
    });
    
    let request = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/sync/trigger")
        .header("content-type", "application/json")
        .body(Body::from(sync_request.to_string()))
        .unwrap();
    
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_get_config() {
    let app = create_test_app().await;
    
    let request = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/config")
        .body(Body::empty())
        .unwrap();
    
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_invalid_endpoint() {
    let app = create_test_app().await;
    
    let request = Request::builder()
        .method(Method::GET)
        .uri("/api/v1/invalid-endpoint")
        .body(Body::empty())
        .unwrap();
    
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_cors_headers() {
    let app = create_test_app().await;
    
    let request = Request::builder()
        .method(Method::OPTIONS)
        .uri("/api/v1/status")
        .header("origin", "http://localhost:3000")
        .header("access-control-request-method", "GET")
        .body(Body::empty())
        .unwrap();
    
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert!(response.headers().contains_key("access-control-allow-origin"));
}
