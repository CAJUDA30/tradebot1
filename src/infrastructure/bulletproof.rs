use anyhow::Result;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

use crate::config::Config;
use crate::sentiment::SocialSentimentSystem;
use crate::ai::EnhancedEightLayerConsensus;
use crate::exchange::{KuCoinClient, MarketData};

pub struct TradingEngine {
    id: String,
    config: Config,
    client: Arc<KuCoinClient>,
    consensus: Arc<RwLock<Option<Arc<EnhancedEightLayerConsensus>>>>,
    is_running: Arc<RwLock<bool>>,
    health_status: Arc<RwLock<HealthStatus>>,
}

#[derive(Debug, Clone)]
pub struct HealthStatus {
    pub healthy: bool,
    pub last_heartbeat: std::time::Instant,
    pub error_count: u32,
}

impl TradingEngine {
    pub async fn new(id: String, config: Config) -> Result<Self> {
        let client = Arc::new(KuCoinClient::new(config.exchange.clone())?);
        
        Ok(Self {
            id,
            config,
            client,
            consensus: Arc::new(RwLock::new(None)),
            is_running: Arc::new(RwLock::new(false)),
            health_status: Arc::new(RwLock::new(HealthStatus {
                healthy: true,
                last_heartbeat: std::time::Instant::now(),
                error_count: 0,
            })),
        })
    }
    
    pub async fn set_sentiment_system(&mut self, sentiment_system: Arc<SocialSentimentSystem>) {
        let consensus = Arc::new(EnhancedEightLayerConsensus::new(
            self.config.ai.consensus_threshold,
            self.config.ai.sentiment_weight,
            sentiment_system,
        ));
        
        *self.consensus.write().await = Some(consensus);
    }
    
    pub async fn start(&mut self) -> Result<()> {
        info!("Starting trading engine: {}", self.id);
        *self.is_running.write().await = true;
        
        // Start main trading loop
        self.start_trading_loop();
        
        Ok(())
    }
    
    pub async fn stop(&mut self) -> Result<()> {
        info!("Stopping trading engine: {}", self.id);
        *self.is_running.write().await = false;
        Ok(())
    }
    
    fn start_trading_loop(&self) {
        let id = self.id.clone();
        let is_running = self.is_running.clone();
        let client = self.client.clone();
        let consensus = self.consensus.clone();
        let health_status = self.health_status.clone();
        
        tokio::spawn(async move {
            info!("Trading loop started for engine: {}", id);
            
            while *is_running.read().await {
                // Update heartbeat
                health_status.write().await.last_heartbeat = std::time::Instant::now();
                
                // Get market data
                match client.get_market_data("BTCUSDT").await {
                    Ok(market_data) => {
                        // Analyze with consensus system if available
                        if let Some(consensus_system) = consensus.read().await.as_ref() {
                            let decision = consensus_system.get_full_consensus(&market_data).await;
                            
                            if decision.should_trade() {
                                info!("[{}] Trade signal: {:?}", id, decision);
                                // TODO: Execute trade
                            }
                        }
                    },
                    Err(e) => {
                        health_status.write().await.error_count += 1;
                    }
                }
                
                tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
            }
            
            info!("Trading loop stopped for engine: {}", id);
        });
    }
    
    pub fn is_healthy(&self) -> bool {
        // TODO: Implement actual health check
        true
    }
}

