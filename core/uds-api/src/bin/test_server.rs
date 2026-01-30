//! Test server for the UDS API

use uds_api_minimal::{start_minimal_api_server};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();
    
    // Start the API server
    start_minimal_api_server(8080).await
}
