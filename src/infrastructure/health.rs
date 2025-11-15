use super::bulletproof::TradingEngine;
use crate::config::Config;
use std::sync::Arc;
use tokio::sync::RwLock;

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
