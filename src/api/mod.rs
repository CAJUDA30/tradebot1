use anyhow::Result;
use std::sync::Arc;
use tracing::info;

pub mod server;
pub mod websocket_manager;
pub mod consensus_api;
pub mod trading_api;
pub mod sentiment_websocket;

use crate::infrastructure::BulletproofInfrastructure;
use server::ApiServer;

pub async fn start_frontend_server(infrastructure: Arc<BulletproofInfrastructure>) -> Result<()> {
    info!("🌐 Starting frontend API server on port 8080");
    
    // Create and start the API server with full WebSocket and REST endpoints
    let api_server = Arc::new(ApiServer::new(infrastructure).await?);
    
    api_server.start().await?;
    
    Ok(())
}

