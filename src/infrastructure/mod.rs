use anyhow::Result;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn, error};

mod bulletproof;
mod health;
mod failover;
mod self_healing;

pub use bulletproof::TradingEngine;

use crate::config::Config;
use crate::sentiment::SocialSentimentSystem;

/// Bulletproof infrastructure with triple redundancy
pub struct BulletproofInfrastructure {
    // Three redundant trading engines
    primary_engine: Arc<RwLock<TradingEngine>>,
    secondary_engine: Arc<RwLock<TradingEngine>>,
    tertiary_engine: Arc<RwLock<TradingEngine>>,
    
    // Active engine tracker
    active_engine: Arc<RwLock<EngineId>>,
    
    // Configuration - public for API access
    pub config: Config,
    
    // Sentiment system - public for API access
    pub sentiment_system: Option<Arc<SocialSentimentSystem>>,
    
    // Health monitor
    health_monitor: Arc<health::HealthMonitor>,
    
    // Self-healing system
    self_healing: Arc<self_healing::SelfHealingSystem>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EngineId {
    Primary,
    Secondary,
    Tertiary,
}

impl BulletproofInfrastructure {
    /// Get the currently active trading engine
    pub async fn get_trading_engine(&self) -> Arc<RwLock<TradingEngine>> {
        let active = *self.active_engine.read().await;
        match active {
            EngineId::Primary => self.primary_engine.clone(),
            EngineId::Secondary => self.secondary_engine.clone(),
            EngineId::Tertiary => self.tertiary_engine.clone(),
        }
    }
    
    pub async fn new(config: Config) -> Result<Self> {
        info!("🏗️  Initializing bulletproof infrastructure with triple redundancy");
        
        // Create three independent trading engines
        let primary_engine = Arc::new(RwLock::new(
            TradingEngine::new("primary".to_string(), config.clone()).await?
        ));
        info!("  ✓ Primary engine initialized");
        
        let secondary_engine = Arc::new(RwLock::new(
            TradingEngine::new("secondary".to_string(), config.clone()).await?
        ));
        info!("  ✓ Secondary engine initialized");
        
        let tertiary_engine = Arc::new(RwLock::new(
            TradingEngine::new("tertiary".to_string(), config.clone()).await?
        ));
        info!("  ✓ Tertiary engine initialized");
        
        let infrastructure = Self {
            primary_engine,
            secondary_engine,
            tertiary_engine,
            active_engine: Arc::new(RwLock::new(EngineId::Primary)),
            config: config.clone(),
            sentiment_system: None,
            health_monitor: Arc::new(health::HealthMonitor::new(config.clone())),
            self_healing: Arc::new(self_healing::SelfHealingSystem::new()),
        };
        
        Ok(infrastructure)
    }
    
    pub async fn initialize(&self) -> Result<()> {
        info!("🚀 Initializing all trading systems (7-layer mode)");
        
        // Start engines
        self.primary_engine.write().await.start().await?;
        self.secondary_engine.write().await.start().await?;
        self.tertiary_engine.write().await.start().await?;
        
        // Start health monitoring
        self.start_health_monitoring();
        
        // Start self-healing
        if self.config.infrastructure.self_healing_enabled {
            self.start_self_healing();
        }
        
        info!("✅ All systems operational");
        Ok(())
    }
    
    pub async fn initialize_with_sentiment(&mut self, sentiment_system: Arc<SocialSentimentSystem>) -> Result<()> {
        info!("🚀 Initializing all trading systems with sentiment analysis (8-layer mode)");
        
        // Store sentiment system
        self.sentiment_system = Some(sentiment_system.clone());
        
        // Initialize engines with sentiment system
        self.primary_engine.write().await.set_sentiment_system(sentiment_system.clone()).await;
        self.secondary_engine.write().await.set_sentiment_system(sentiment_system.clone()).await;
        self.tertiary_engine.write().await.set_sentiment_system(sentiment_system.clone()).await;
        
        // Start engines
        self.primary_engine.write().await.start().await?;
        self.secondary_engine.write().await.start().await?;
        self.tertiary_engine.write().await.start().await?;
        
        // Start health monitoring
        self.start_health_monitoring();
        
        // Start self-healing
        if self.config.infrastructure.self_healing_enabled {
            self.start_self_healing();
        }
        
        // Start continuous sentiment monitoring
        tokio::spawn(sentiment_system.clone().continuous_monitoring());
        
        info!("✅ All systems operational with 8-layer consensus");
        Ok(())
    }
    
    pub async fn shutdown(&self) -> Result<()> {
        info!("Shutting down all trading engines");
        
        self.primary_engine.write().await.stop().await?;
        self.secondary_engine.write().await.stop().await?;
        self.tertiary_engine.write().await.stop().await?;
        
        info!("All engines stopped");
        Ok(())
    }
    
    fn start_health_monitoring(&self) {
        let primary = self.primary_engine.clone();
        let secondary = self.secondary_engine.clone();
        let tertiary = self.tertiary_engine.clone();
        let active_engine = self.active_engine.clone();
        let health_monitor = self.health_monitor.clone();
        
        tokio::spawn(async move {
            loop {
                // Check health of all engines
                let primary_healthy = health_monitor.check_engine(&primary).await;
                let secondary_healthy = health_monitor.check_engine(&secondary).await;
                let tertiary_healthy = health_monitor.check_engine(&tertiary).await;
                
                // Perform failover if active engine is unhealthy
                let current_active = *active_engine.read().await;
                
                match current_active {
                    EngineId::Primary if !primary_healthy => {
                        warn!("🚨 Primary engine unhealthy, failing over to secondary");
                        *active_engine.write().await = EngineId::Secondary;
                    },
                    EngineId::Secondary if !secondary_healthy => {
                        warn!("🚨 Secondary engine unhealthy, failing over to tertiary");
                        *active_engine.write().await = EngineId::Tertiary;
                    },
                    EngineId::Tertiary if !tertiary_healthy => {
                        error!("🚨 All engines unhealthy! System in degraded state");
                    },
                    _ => {},
                }
                
                tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
            }
        });
    }
    
    fn start_self_healing(&self) {
        let primary = self.primary_engine.clone();
        let secondary = self.secondary_engine.clone();
        let tertiary = self.tertiary_engine.clone();
        let self_healing = self.self_healing.clone();
        
        tokio::spawn(async move {
            loop {
                self_healing.heal_engine(&primary).await;
                self_healing.heal_engine(&secondary).await;
                self_healing.heal_engine(&tertiary).await;
                
                tokio::time::sleep(tokio::time::Duration::from_secs(30)).await;
            }
        });
    }
    
    pub async fn is_operational(&self) -> bool {
        let active = *self.active_engine.read().await;
        
        match active {
            EngineId::Primary => self.primary_engine.read().await.is_healthy(),
            EngineId::Secondary => self.secondary_engine.read().await.is_healthy(),
            EngineId::Tertiary => self.tertiary_engine.read().await.is_healthy(),
        }
    }
}

