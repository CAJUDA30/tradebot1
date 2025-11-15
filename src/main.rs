use anyhow::Result;
use std::sync::Arc;
use tokio::signal;
use tracing::{info, error};

mod config;
mod infrastructure;
mod api;
mod exchange;
mod data;
mod ai;
mod sentiment;
mod strategies;
mod risk;
mod execution;
mod monitoring;

use crate::infrastructure::BulletproofInfrastructure;
use crate::sentiment::SocialSentimentSystem;
use crate::config::Config;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging with JSON format for production
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG")
                .unwrap_or_else(|_| "info,kucoin_bot=debug".to_string())
        )
        .json()
        .init();
    
    info!("🚀 Starting Ultimate KuCoin Trading Bot v2.0.0");
    info!("📊 8-Layer AI Consensus System with Social Sentiment Analysis");
    
    // Load configuration from environment
    let config = Config::load_from_env()?;
    info!("✅ Configuration loaded successfully");
    
    // Display configuration summary
    info!("Trading mode: {:?}", config.trading.mode);
    info!("Initial capital: ${:.2}", config.trading.initial_capital);
    info!("Daily profit target: ${:.2} - ${:.2}", 
          config.trading.daily_profit_target_min,
          config.trading.daily_profit_target_max);
    info!("Consensus threshold: {:.1}%", config.ai.consensus_threshold * 100.0);
    info!("Sentiment analysis: {}", if config.sentiment.enabled { "ENABLED" } else { "DISABLED" });
    
    // Initialize bulletproof infrastructure with triple redundancy
    info!("🔧 Initializing bulletproof infrastructure...");
    let mut infrastructure = BulletproofInfrastructure::new(config.clone()).await?;
    info!("✅ Triple redundancy infrastructure initialized");
    
    // Initialize social sentiment system (8th layer)
    if config.sentiment.enabled {
        info!("🧠 Initializing social sentiment analysis system (Layer 8)...");
        let sentiment_system = Arc::new(
            SocialSentimentSystem::new(config.sentiment.clone()).await?
        );
        info!("✅ Social sentiment system initialized");
        
        // Start all systems with sentiment integration
        infrastructure.initialize_with_sentiment(sentiment_system).await?;
    } else {
        info!("⚠️  Social sentiment analysis disabled - running with 7 layers only");
        infrastructure.initialize().await?;
    }
    
    // Wrap infrastructure in Arc after initialization
    let infrastructure = Arc::new(infrastructure);
    
    info!("🎯 All systems operational - starting trading operations");
    
    // Start frontend API server
    let api_infrastructure = infrastructure.clone();
    let frontend_api = tokio::spawn(async move {
        if let Err(e) = crate::api::start_frontend_server(api_infrastructure).await {
            error!("Frontend API server error: {}", e);
        }
    });
    
    // Wait for shutdown signal
    info!("✅ Bot is running. Press Ctrl+C to shutdown gracefully.");
    shutdown_signal().await;
    
    info!("🛑 Shutdown signal received, stopping all systems...");
    
    // Graceful shutdown
    infrastructure.shutdown().await?;
    frontend_api.abort();
    
    info!("👋 Shutdown complete. Goodbye!");
    
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };
    
    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };
    
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    
    tokio::select! {
        _ = ctrl_c => {
            info!("Ctrl+C received");
        },
        _ = terminate => {
            info!("SIGTERM received");
        },
    }
}

