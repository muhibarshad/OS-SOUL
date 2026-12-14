//! WebSocket handlers for the UDS API
//! 
//! This module contains WebSocket connection handling for real-time updates.

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::Response,
};
use futures::{sink::SinkExt, stream::StreamExt};
use serde_json;
use std::collections::HashMap;
use tokio::sync::{broadcast, RwLock};
use tracing::{debug, error, info, warn};

use crate::{ApiEvent, ApiState};

/// WebSocket connection state
#[derive(Debug, Clone)]
struct WebSocketConnection {
    id: String,
    sender: tokio::sync::mpsc::UnboundedSender<Message>,
    subscriptions: Vec<String>,
    connected_at: chrono::DateTime<chrono::Utc>,
}

/// WebSocket manager
#[derive(Debug)]
struct WebSocketManager {
    connections: RwLock<HashMap<String, WebSocketConnection>>,
    event_sender: broadcast::Sender<ApiEvent>,
}

impl WebSocketManager {
    fn new(event_sender: broadcast::Sender<ApiEvent>) -> Self {
        Self {
            connections: RwLock::new(HashMap::new()),
            event_sender,
        }
    }
    
    async fn add_connection(&self, connection_id: String, sender: tokio::sync::mpsc::UnboundedSender<Message>) {
        let mut connections = self.connections.write().await;
        connections.insert(connection_id.clone(), WebSocketConnection {
            id: connection_id,
            sender,
            subscriptions: vec![],
            connected_at: chrono::Utc::now(),
        });
        info!("WebSocket connection added: {}", connection_id);
    }
    
    async fn remove_connection(&self, connection_id: &str) {
        let mut connections = self.connections.write().await;
        connections.remove(connection_id);
        info!("WebSocket connection removed: {}", connection_id);
    }
    
    async fn broadcast_event(&self, event: &ApiEvent) {
        let connections = self.connections.read().await;
        
        for (id, connection) in connections.iter() {
            // Check if connection is subscribed to this event type
            if self.should_send_event(connection, event) {
                if let Ok(message) = serde_json::to_string(event) {
                    if let Err(e) = connection.sender.send(Message::Text(message)) {
                        warn!("Failed to send message to connection {}: {}", id, e);
                    }
                }
            }
        }
    }
    
    fn should_send_event(&self, connection: &WebSocketConnection, event: &ApiEvent) -> bool {
        // TODO: Implement subscription filtering
        // For now, send all events to all connections
        true
    }
    
    async fn get_connection_count(&self) -> usize {
        self.connections.read().await.len()
    }
    
    async fn get_connection_stats(&self) -> serde_json::Value {
        let connections = self.connections.read().await;
        let now = chrono::Utc::now();
        
        let stats: Vec<serde_json::Value> = connections.iter().map(|(id, conn)| {
            serde_json::json!({
                "id": id,
                "connected_at": conn.connected_at,
                "duration_seconds": (now - conn.connected_at).num_seconds(),
                "subscriptions": conn.subscriptions,
            })
        }).collect();
        
        serde_json::json!({
            "total_connections": connections.len(),
            "connections": stats,
        })
    }
}

/// Handle WebSocket upgrade
pub async fn websocket_handler(
    ws: WebSocketUpgrade,
    State(state): State<ApiState>,
) -> Response {
    ws.on_upgrade(|socket| handle_websocket(socket, state))
}

/// Handle WebSocket connection
async fn handle_websocket(socket: WebSocket, state: ApiState) {
    let connection_id = uuid::Uuid::new_v4().to_string();
    info!("WebSocket connection established: {}", connection_id);
    
    let (mut sender, mut receiver) = socket.split();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Message>();
    
    // Add connection to manager
    let manager = WebSocketManager::new(state.event_sender.clone());
    manager.add_connection(connection_id.clone(), tx).await;
    
    // Send welcome message
    let welcome_msg = serde_json::json!({
        "type": "connection_established",
        "connection_id": connection_id,
        "timestamp": chrono::Utc::now(),
    });
    
    if let Ok(msg) = serde_json::to_string(&welcome_msg) {
        let _ = sender.send(Message::Text(msg)).await;
    }
    
    // Spawn task to handle incoming messages
    let connection_id_clone = connection_id.clone();
    let manager_clone = manager.clone();
    tokio::spawn(async move {
        while let Some(msg) = receiver.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    if let Err(e) = handle_websocket_message(
                        text,
                        &connection_id_clone,
                        &manager_clone,
                    ).await {
                        error!("Error handling WebSocket message: {}", e);
                    }
                }
                Ok(Message::Close(close_frame)) => {
                    info!("WebSocket connection closing: {} - {:?}", connection_id_clone, close_frame);
                    break;
                }
                Ok(Message::Ping(data)) => {
                    // Respond to ping with pong
                    if let Err(e) = sender.send(Message::Pong(data)).await {
                        error!("Failed to send pong: {}", e);
                        break;
                    }
                }
                Ok(Message::Pong(_)) => {
                    // Handle pong response
                    debug!("Received pong from connection: {}", connection_id_clone);
                }
                Err(e) => {
                    error!("WebSocket error: {}", e);
                    break;
                }
                _ => {}
            }
        }
        
        // Remove connection when done
        manager_clone.remove_connection(&connection_id_clone).await;
    });
    
    // Spawn task to handle outgoing messages
    let manager_clone = manager.clone();
    let mut event_receiver = state.event_sender.subscribe();
    
    tokio::spawn(async move {
        while let Ok(event) = event_receiver.recv().await {
            manager_clone.broadcast_event(&event).await;
        }
    });
    
    // Handle outgoing messages from the channel
    tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            if sender.send(msg).await.is_err() {
                break;
            }
        }
    });
    
    info!("WebSocket connection handler ended: {}", connection_id);
}

/// Handle incoming WebSocket messages
async fn handle_websocket_message(
    message: String,
    connection_id: &str,
    manager: &WebSocketManager,
) -> anyhow::Result<()> {
    debug!("WebSocket message from {}: {}", connection_id, message);
    
    let parsed: serde_json::Value = serde_json::from_str(&message)?;
    
    if let Some(msg_type) = parsed.get("type").and_then(|v| v.as_str()) {
        match msg_type {
            "subscribe" => {
                if let Some(subscriptions) = parsed.get("subscriptions").and_then(|v| v.as_array()) {
                    let subs: Vec<String> = subscriptions
                        .iter()
                        .filter_map(|v| v.as_str())
                        .map(|s| s.to_string())
                        .collect();
                    
                    // TODO: Update connection subscriptions
                    info!("Connection {} subscribed to: {:?}", connection_id, subs);
                }
            }
            "unsubscribe" => {
                if let Some(subscriptions) = parsed.get("subscriptions").and_then(|v| v.as_array()) {
                    let subs: Vec<String> = subscriptions
                        .iter()
                        .filter_map(|v| v.as_str())
                        .map(|s| s.to_string())
                        .collect();
                    
                    // TODO: Update connection subscriptions
                    info!("Connection {} unsubscribed from: {:?}", connection_id, subs);
                }
            }
            "ping" => {
                // Respond with pong
                let pong_msg = serde_json::json!({
                    "type": "pong",
                    "timestamp": chrono::Utc::now(),
                });
                
                // TODO: Send pong message back to connection
                debug!("Ping received from connection: {}", connection_id);
            }
            "get_stats" => {
                // Send connection statistics
                let stats = manager.get_connection_stats().await;
                let stats_msg = serde_json::json!({
                    "type": "stats",
                    "data": stats,
                    "timestamp": chrono::Utc::now(),
                });
                
                // TODO: Send stats message back to connection
                debug!("Stats requested from connection: {}", connection_id);
            }
            _ => {
                warn!("Unknown WebSocket message type: {}", msg_type);
            }
        }
    }
    
    Ok(())
}

/// WebSocket message types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WebSocketMessage {
    /// Subscribe to specific event types
    Subscribe {
        subscriptions: Vec<String>,
    },
    
    /// Unsubscribe from specific event types
    Unsubscribe {
        subscriptions: Vec<String>,
    },
    
    /// Ping message for connection health check
    Ping,
    
    /// Pong response
    Pong,
    
    /// Get connection statistics
    GetStats,
    
    /// Custom message
    Custom {
        data: serde_json::Value,
    },
}

/// WebSocket event types for subscription
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WebSocketEventType {
    /// Sync events
    SyncStarted,
    SyncProgress,
    SyncCompleted,
    SyncFailed,
    
    /// Snapshot events
    SnapshotCreated,
    SnapshotDeleted,
    
    /// Restore events
    RestoreStarted,
    RestoreCompleted,
    
    /// File events
    FileChanged,
    
    /// System events
    Error,
    StatusUpdate,
    
    /// All events
    All,
}

impl ToString for WebSocketEventType {
    fn to_string(&self) -> String {
        match self {
            WebSocketEventType::SyncStarted => "sync_started".to_string(),
            WebSocketEventType::SyncProgress => "sync_progress".to_string(),
            WebSocketEventType::SyncCompleted => "sync_completed".to_string(),
            WebSocketEventType::SyncFailed => "sync_failed".to_string(),
            WebSocketEventType::SnapshotCreated => "snapshot_created".to_string(),
            WebSocketEventType::SnapshotDeleted => "snapshot_deleted".to_string(),
            WebSocketEventType::RestoreStarted => "restore_started".to_string(),
            WebSocketEventType::RestoreCompleted => "restore_completed".to_string(),
            WebSocketEventType::FileChanged => "file_changed".to_string(),
            WebSocketEventType::Error => "error".to_string(),
            WebSocketEventType::StatusUpdate => "status_update".to_string(),
            WebSocketEventType::All => "all".to_string(),
        }
    }
}

/// Convert API event to WebSocket event type
impl From<&ApiEvent> for WebSocketEventType {
    fn from(event: &ApiEvent) -> Self {
        match event {
            ApiEvent::SyncStarted => WebSocketEventType::SyncStarted,
            ApiEvent::SyncProgress { .. } => WebSocketEventType::SyncProgress,
            ApiEvent::SyncCompleted { .. } => WebSocketEventType::SyncCompleted,
            ApiEvent::SyncFailed { .. } => WebSocketEventType::SyncFailed,
            ApiEvent::SnapshotCreated { .. } => WebSocketEventType::SnapshotCreated,
            ApiEvent::SnapshotDeleted { .. } => WebSocketEventType::SnapshotDeleted,
            ApiEvent::RestoreStarted { .. } => WebSocketEventType::RestoreStarted,
            ApiEvent::RestoreCompleted { .. } => WebSocketEventType::RestoreCompleted,
            ApiEvent::FileChanged { .. } => WebSocketEventType::FileChanged,
            ApiEvent::Error { .. } => WebSocketEventType::Error,
        }
    }
}

/// WebSocket connection pool for managing multiple connections
pub struct WebSocketPool {
    connections: RwLock<HashMap<String, WebSocketConnection>>,
    max_connections: usize,
}

impl WebSocketPool {
    pub fn new(max_connections: usize) -> Self {
        Self {
            connections: RwLock::new(HashMap::new()),
            max_connections,
        }
    }
    
    pub async fn add_connection(&self, id: String, sender: tokio::sync::mpsc::UnboundedSender<Message>) -> anyhow::Result<()> {
        let mut connections = self.connections.write().await;
        
        if connections.len() >= self.max_connections {
            return Err(anyhow::anyhow!("Maximum connections reached"));
        }
        
        connections.insert(id.clone(), WebSocketConnection {
            id,
            sender,
            subscriptions: vec![],
            connected_at: chrono::Utc::now(),
        });
        
        Ok(())
    }
    
    pub async fn remove_connection(&self, id: &str) {
        let mut connections = self.connections.write().await;
        connections.remove(id);
    }
    
    pub async fn broadcast(&self, message: &str) {
        let connections = self.connections.read().await;
        
        for (id, connection) in connections.iter() {
            if let Err(e) = connection.sender.send(Message::Text(message.to_string())) {
                warn!("Failed to broadcast to connection {}: {}", id, e);
            }
        }
    }
    
    pub async fn connection_count(&self) -> usize {
        self.connections.read().await.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::broadcast;
    
    #[tokio::test]
    async fn test_websocket_manager() {
        let (event_sender, _) = broadcast::channel(100);
        let manager = WebSocketManager::new(event_sender);
        
        assert_eq!(manager.get_connection_count().await, 0);
        
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let connection_id = "test-connection".to_string();
        
        manager.add_connection(connection_id.clone(), tx).await;
        assert_eq!(manager.get_connection_count().await, 1);
        
        manager.remove_connection(&connection_id).await;
        assert_eq!(manager.get_connection_count().await, 0);
    }
    
    #[tokio::test]
    async fn test_websocket_pool() {
        let pool = WebSocketPool::new(10);
        
        assert_eq!(pool.connection_count().await, 0);
        
        let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
        let connection_id = "test-connection".to_string();
        
        let result = pool.add_connection(connection_id.clone(), tx).await;
        assert!(result.is_ok());
        assert_eq!(pool.connection_count().await, 1);
        
        pool.remove_connection(&connection_id).await;
        assert_eq!(pool.connection_count().await, 0);
    }
    
    #[tokio::test]
    async fn test_websocket_pool_max_connections() {
        let pool = WebSocketPool::new(1);
        
        let (tx1, _rx1) = tokio::sync::mpsc::unbounded_channel();
        let (tx2, _rx2) = tokio::sync::mpsc::unbounded_channel();
        
        let result1 = pool.add_connection("conn1".to_string(), tx1).await;
        assert!(result1.is_ok());
        
        let result2 = pool.add_connection("conn2".to_string(), tx2).await;
        assert!(result2.is_err());
    }
    
    #[test]
    fn test_websocket_event_type_to_string() {
        assert_eq!(WebSocketEventType::SyncStarted.to_string(), "sync_started");
        assert_eq!(WebSocketEventType::SyncProgress.to_string(), "sync_progress");
        assert_eq!(WebSocketEventType::All.to_string(), "all");
    }
    
    #[test]
    fn test_api_event_to_websocket_event_type() {
        let sync_started = ApiEvent::SyncStarted;
        assert_eq!(
            WebSocketEventType::from(&sync_started),
            WebSocketEventType::SyncStarted
        );
        
        let sync_progress = ApiEvent::SyncProgress {
            stage: "packages".to_string(),
            percent: 50,
        };
        assert_eq!(
            WebSocketEventType::from(&sync_progress),
            WebSocketEventType::SyncProgress
        );
    }
}
