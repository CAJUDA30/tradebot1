use serde::{Deserialize, Serialize};
use anyhow::Result;
use std::env;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub exchange: ExchangeConfig,
    pub trading: TradingConfig,
    pub ai: AIConfig,
    pub risk: RiskConfig,
    pub monitoring: MonitoringConfig,
    pub infrastructure: InfrastructureConfig,
    pub sentiment: SentimentConfig,
    pub websocket: WebSocketConfig,
    pub performance: PerformanceConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExchangeConfig {
    pub api_key: String,
    pub api_secret: String,
    pub api_passphrase: String,
    pub sandbox: bool,
    pub base_url: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TradingConfig {
    pub enabled: bool,
    pub mode: TradingMode,
    pub initial_capital: f64,
    pub daily_profit_target_min: f64,
    pub daily_profit_target_max: f64,
    pub max_concurrent_positions: usize,
    pub min_trade_profit: f64,
    pub target_trade_profit: f64,
    pub max_daily_trades: usize,
    pub compound_profits: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub enum TradingMode {
    Live,
    Sandbox,
    Backtest,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AIConfig {
    pub model_path: String,
    pub consensus_threshold: f64,
    pub min_quality_score: f64,
    pub num_ai_models: usize,
    pub enable_cross_validation: bool,
    pub model_update_interval: u64,
    pub sentiment_weight: f64,  // Weight for 8th layer (sentiment)
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RiskConfig {
    pub max_position_size: f64,
    pub max_loss_per_trade: f64,
    pub max_daily_loss: f64,
    pub max_drawdown: f64,
    pub max_leverage: u32,
    pub default_leverage: u32,
    pub stop_loss_multiplier: f64,
    pub take_profit_ratio: f64,
    pub enable_emergency_stop: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MonitoringConfig {
    pub prometheus_port: u16,
    pub grafana_port: u16,
    pub health_check_interval: u64,
    pub alert_webhook: String,
    pub log_level: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct InfrastructureConfig {
    pub enable_redundancy: bool,
    pub num_redundant_systems: usize,
    pub failover_threshold: f64,
    pub self_healing_enabled: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SentimentConfig {
    pub enabled: bool,
    pub twitter: TwitterConfig,
    pub telegram: TelegramConfig,
    pub grok: GrokConfig,
    pub min_sentiment_score: f64,
    pub min_data_points: usize,
    pub cache_duration_seconds: u64,
    pub weights: SentimentWeights,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TwitterConfig {
    pub api_key: String,
    pub api_secret: String,
    pub bearer_token: String,
    pub max_tweets_per_query: usize,
    pub lookback_hours: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TelegramConfig {
    pub api_id: String,
    pub api_hash: String,
    pub bot_token: String,
    pub max_messages_per_group: usize,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GrokConfig {
    pub api_key: String,
    pub model: String,
    pub temperature: f64,
    pub max_tokens: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SentimentWeights {
    pub grok_ai: f64,
    pub twitter_raw: f64,
    pub telegram_raw: f64,
    pub influencer: f64,
    pub velocity: f64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WebSocketConfig {
    pub max_connections: usize,
    pub message_rate_limit: usize,
    pub reconnect_interval: u64,
    pub enable_compression: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PerformanceConfig {
    pub target_latency: u64,
    pub max_memory_usage: usize,
    pub cpu_threshold: f64,
    pub enable_caching: bool,
    pub cache_size: usize,
}

impl Config {
    pub fn load_from_env() -> Result<Self> {
        dotenv::dotenv().ok();
        
        Ok(Config {
            exchange: ExchangeConfig {
                api_key: env::var("KUCOIN_API_KEY")
                    .unwrap_or_else(|_| "YOUR_API_KEY".to_string()),
                api_secret: env::var("KUCOIN_API_SECRET")
                    .unwrap_or_else(|_| "YOUR_API_SECRET".to_string()),
                api_passphrase: env::var("KUCOIN_API_PASSPHRASE")
                    .unwrap_or_else(|_| "YOUR_API_PASSPHRASE".to_string()),
                sandbox: env::var("KUCOIN_SANDBOX")
                    .unwrap_or_else(|_| "true".to_string())
                    .parse()
                    .unwrap_or(true),
                base_url: env::var("KUCOIN_BASE_URL")
                    .unwrap_or_else(|_| "https://api-futures.kucoin.com".to_string()),
            },
            trading: TradingConfig {
                enabled: true,
                mode: if env::var("PRODUCTION").unwrap_or_else(|_| "false".to_string()) == "true" {
                    TradingMode::Live
                } else {
                    TradingMode::Sandbox
                },
                initial_capital: env::var("INITIAL_CAPITAL")
                    .unwrap_or_else(|_| "1000.0".to_string())
                    .parse()
                    .unwrap_or(1000.0),
                daily_profit_target_min: env::var("DAILY_PROFIT_TARGET_MIN")
                    .unwrap_or_else(|_| "1000.0".to_string())
                    .parse()
                    .unwrap_or(1000.0),
                daily_profit_target_max: env::var("DAILY_PROFIT_TARGET_MAX")
                    .unwrap_or_else(|_| "2000.0".to_string())
                    .parse()
                    .unwrap_or(2000.0),
                max_concurrent_positions: env::var("MAX_CONCURRENT_POSITIONS")
                    .unwrap_or_else(|_| "20".to_string())
                    .parse()
                    .unwrap_or(20),
                min_trade_profit: 5.0,
                target_trade_profit: 10.0,
                max_daily_trades: 200,
                compound_profits: true,
            },
            ai: AIConfig {
                model_path: "./models/ensemble.onnx".to_string(),
                consensus_threshold: 0.85,
                min_quality_score: 8.5,
                num_ai_models: 7,
                enable_cross_validation: true,
                model_update_interval: 300,
                sentiment_weight: 0.2,  // 20% weight for sentiment layer
            },
            risk: RiskConfig {
                max_position_size: 5000.0,
                max_loss_per_trade: 0.02,
                max_daily_loss: 500.0,
                max_drawdown: 0.20,
                max_leverage: 100,
                default_leverage: 20,
                stop_loss_multiplier: 1.5,
                take_profit_ratio: 3.0,
                enable_emergency_stop: true,
            },
            monitoring: MonitoringConfig {
                prometheus_port: 9090,
                grafana_port: 3001,
                health_check_interval: 10,
                alert_webhook: env::var("ALERT_WEBHOOK").unwrap_or_default(),
                log_level: env::var("RUST_LOG")
                    .unwrap_or_else(|_| "info".to_string()),
            },
            infrastructure: InfrastructureConfig {
                enable_redundancy: true,
                num_redundant_systems: 3,
                failover_threshold: 0.95,
                self_healing_enabled: true,
            },
            sentiment: SentimentConfig {
                enabled: env::var("TWITTER_BEARER_TOKEN").is_ok() 
                    || env::var("GROK_API_KEY").is_ok(),
                twitter: TwitterConfig {
                    api_key: env::var("TWITTER_API_KEY").unwrap_or_default(),
                    api_secret: env::var("TWITTER_API_SECRET").unwrap_or_default(),
                    bearer_token: env::var("TWITTER_BEARER_TOKEN").unwrap_or_default(),
                    max_tweets_per_query: 100,
                    lookback_hours: 4,
                },
                telegram: TelegramConfig {
                    api_id: env::var("TELEGRAM_API_ID").unwrap_or_default(),
                    api_hash: env::var("TELEGRAM_API_HASH").unwrap_or_default(),
                    bot_token: env::var("TELEGRAM_BOT_TOKEN").unwrap_or_default(),
                    max_messages_per_group: 200,
                },
                grok: GrokConfig {
                    api_key: env::var("GROK_API_KEY").unwrap_or_default(),
                    model: "grok-2-1212".to_string(),
                    temperature: 0.3,
                    max_tokens: 500,
                },
                min_sentiment_score: -0.2,
                min_data_points: 50,
                cache_duration_seconds: 300,
                weights: SentimentWeights {
                    grok_ai: 0.4,
                    twitter_raw: 0.2,
                    telegram_raw: 0.15,
                    influencer: 0.15,
                    velocity: 0.1,
                },
            },
            websocket: WebSocketConfig {
                max_connections: 15,  // 50% of KuCoin limit (30)
                message_rate_limit: 50,  // 50% of 100/10s limit
                reconnect_interval: 5,
                enable_compression: true,
            },
            performance: PerformanceConfig {
                target_latency: 3,  // 3ms
                max_memory_usage: 8_000_000_000,  // 8GB
                cpu_threshold: 80.0,
                enable_caching: true,
                cache_size: 1_000_000,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_defaults() {
        let config = Config::load_from_env().unwrap();
        assert_eq!(config.infrastructure.num_redundant_systems, 3);
        assert_eq!(config.ai.consensus_threshold, 0.85);
        assert_eq!(config.ai.sentiment_weight, 0.2);
    }
}

