use std::sync::Arc;
use tokio::sync::RwLock;
use crate::config::Config;
use super::bulletproof::TradingEngine;

pub struct HealthMonitor {
    config: Config,
}

impl HealthMonitor {
    pub fn new(config: Config) -> Self {
        Self { config }
    }
    
    pub async fn check_engine(&self, engine: &Arc<RwLock<TradingEngine>>) -> bool {
        let engine = engine.read().await;
        engine.is_healthy()
    }
}

