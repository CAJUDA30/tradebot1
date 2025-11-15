// Monitoring and Metrics Module
// Provides Prometheus metrics and health checks

use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use lazy_static::lazy_static;
use prometheus::{
    register_counter, register_gauge, register_histogram, register_int_counter, register_int_gauge,
    Counter, Encoder, Gauge, Histogram, HistogramOpts, IntCounter, IntGauge, Registry, TextEncoder,
};
use std::sync::Arc;
use tracing::{error, info};

lazy_static! {
    pub static ref REGISTRY: Registry = Registry::new();

    // Trade metrics
    pub static ref TRADES_TOTAL: IntCounter = register_int_counter!(
        "trades_total",
        "Total number of trades executed"
    ).unwrap();

    pub static ref TRADES_SUCCESSFUL: IntCounter = register_int_counter!(
        "trades_successful",
        "Total number of successful trades"
    ).unwrap();

    pub static ref TRADES_FAILED: IntCounter = register_int_counter!(
        "trades_failed",
        "Total number of failed trades"
    ).unwrap();

    pub static ref TRADE_LATENCY: Histogram = register_histogram!(
        HistogramOpts::new("trade_latency_seconds", "Trade execution latency in seconds")
            .buckets(vec![0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0])
    ).unwrap();

    // Consensus metrics
    pub static ref CONSENSUS_SCORE: Gauge = register_gauge!(
        "consensus_score",
        "Current consensus score from 8-layer AI system"
    ).unwrap();

    pub static ref CONSENSUS_CALCULATIONS: IntCounter = register_int_counter!(
        "consensus_calculations_total",
        "Total number of consensus calculations"
    ).unwrap();

    pub static ref CONSENSUS_LATENCY: Histogram = register_histogram!(
        HistogramOpts::new("consensus_latency_seconds", "Consensus calculation latency")
            .buckets(vec![0.05, 0.1, 0.25, 0.5, 1.0, 2.0])
    ).unwrap();

    // Market data metrics
    pub static ref MARKET_DATA_REQUESTS: IntCounter = register_int_counter!(
        "market_data_requests_total",
        "Total number of market data requests"
    ).unwrap();

    pub static ref MARKET_DATA_ERRORS: IntCounter = register_int_counter!(
        "market_data_errors_total",
        "Total number of market data fetch errors"
    ).unwrap();

    pub static ref MARKET_DATA_LATENCY: Histogram = register_histogram!(
        HistogramOpts::new("market_data_latency_seconds", "Market data fetch latency")
            .buckets(vec![0.01, 0.05, 0.1, 0.25, 0.5, 1.0])
    ).unwrap();

    // System metrics
    pub static ref ACTIVE_POSITIONS: IntGauge = register_int_gauge!(
        "active_positions",
        "Number of currently active positions"
    ).unwrap();

    pub static ref ACCOUNT_BALANCE: Gauge = register_gauge!(
        "account_balance_usdt",
        "Current account balance in USDT"
    ).unwrap();

    pub static ref DAILY_PNL: Gauge = register_gauge!(
        "daily_pnl_usdt",
        "Daily profit and loss in USDT"
    ).unwrap();

    pub static ref WIN_RATE: Gauge = register_gauge!(
        "win_rate_percentage",
        "Current win rate percentage"
    ).unwrap();

    pub static ref API_REQUESTS: IntCounter = register_int_counter!(
        "api_requests_total",
        "Total number of API requests"
    ).unwrap();

    pub static ref API_ERRORS: IntCounter = register_int_counter!(
        "api_errors_total",
        "Total number of API errors"
    ).unwrap();

    pub static ref WEBSOCKET_CONNECTIONS: IntGauge = register_int_gauge!(
        "websocket_connections",
        "Number of active WebSocket connections"
    ).unwrap();

    // Rate limiting metrics
    pub static ref RATE_LIMIT_HITS: IntCounter = register_int_counter!(
        "rate_limit_hits_total",
        "Number of times rate limit was hit"
    ).unwrap();

    // Circuit breaker metrics
    pub static ref CIRCUIT_BREAKER_OPENS: IntCounter = register_int_counter!(
        "circuit_breaker_opens_total",
        "Number of times circuit breaker opened"
    ).unwrap();

    pub static ref CIRCUIT_BREAKER_STATE: IntGauge = register_int_gauge!(
        "circuit_breaker_state",
        "Current circuit breaker state (0=closed, 1=open, 2=half-open)"
    ).unwrap();

    // Sentiment analysis metrics
    pub static ref SENTIMENT_SCORE: Gauge = register_gauge!(
        "sentiment_score",
        "Current market sentiment score"
    ).unwrap();

    pub static ref TWITTER_MENTIONS: IntGauge = register_int_gauge!(
        "twitter_mentions_total",
        "Total Twitter mentions analyzed"
    ).unwrap();

    pub static ref TELEGRAM_MESSAGES: IntGauge = register_int_gauge!(
        "telegram_messages_total",
        "Total Telegram messages analyzed"
    ).unwrap();
}

/// Initialize all metrics with the registry
pub fn init_metrics() {
    info!("Initializing Prometheus metrics");

    // Register all metrics with the global registry
    REGISTRY.register(Box::new(TRADES_TOTAL.clone())).unwrap();
    REGISTRY
        .register(Box::new(TRADES_SUCCESSFUL.clone()))
        .unwrap();
    REGISTRY.register(Box::new(TRADES_FAILED.clone())).unwrap();
    REGISTRY.register(Box::new(TRADE_LATENCY.clone())).unwrap();
    REGISTRY
        .register(Box::new(CONSENSUS_SCORE.clone()))
        .unwrap();
    REGISTRY
        .register(Box::new(CONSENSUS_CALCULATIONS.clone()))
        .unwrap();
    REGISTRY
        .register(Box::new(CONSENSUS_LATENCY.clone()))
        .unwrap();
    REGISTRY
        .register(Box::new(MARKET_DATA_REQUESTS.clone()))
        .unwrap();
    REGISTRY
        .register(Box::new(MARKET_DATA_ERRORS.clone()))
        .unwrap();
    REGISTRY
        .register(Box::new(MARKET_DATA_LATENCY.clone()))
        .unwrap();
    REGISTRY
        .register(Box::new(ACTIVE_POSITIONS.clone()))
        .unwrap();
    REGISTRY
        .register(Box::new(ACCOUNT_BALANCE.clone()))
        .unwrap();
    REGISTRY.register(Box::new(DAILY_PNL.clone())).unwrap();
    REGISTRY.register(Box::new(WIN_RATE.clone())).unwrap();
    REGISTRY.register(Box::new(API_REQUESTS.clone())).unwrap();
    REGISTRY.register(Box::new(API_ERRORS.clone())).unwrap();
    REGISTRY
        .register(Box::new(WEBSOCKET_CONNECTIONS.clone()))
        .unwrap();
    REGISTRY
        .register(Box::new(RATE_LIMIT_HITS.clone()))
        .unwrap();
    REGISTRY
        .register(Box::new(CIRCUIT_BREAKER_OPENS.clone()))
        .unwrap();
    REGISTRY
        .register(Box::new(CIRCUIT_BREAKER_STATE.clone()))
        .unwrap();
    REGISTRY
        .register(Box::new(SENTIMENT_SCORE.clone()))
        .unwrap();
    REGISTRY
        .register(Box::new(TWITTER_MENTIONS.clone()))
        .unwrap();
    REGISTRY
        .register(Box::new(TELEGRAM_MESSAGES.clone()))
        .unwrap();

    info!("✅ Metrics initialized successfully");
}

/// Prometheus metrics endpoint handler
pub async fn metrics_handler() -> Result<impl IntoResponse, StatusCode> {
    let encoder = TextEncoder::new();
    let metric_families = REGISTRY.gather();

    match encoder.encode_to_string(&metric_families) {
        Ok(metrics) => Ok(metrics),
        Err(e) => {
            error!("Failed to encode metrics: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// Health check endpoint
pub async fn health_check() -> impl IntoResponse {
    let health = HealthResponse {
        status: "healthy".to_string(),
        timestamp: chrono::Utc::now().timestamp_millis(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime: get_uptime_seconds(),
    };

    (StatusCode::OK, serde_json::to_string(&health).unwrap())
}

/// Liveness probe for Kubernetes
pub async fn liveness_probe() -> StatusCode {
    // Basic check that the service is running
    StatusCode::OK
}

/// Readiness probe for Kubernetes
pub async fn readiness_probe(State(api): State<Arc<crate::api::server::ApiServer>>) -> StatusCode {
    let consensus_system = match &api.consensus_system {
        Some(system) => system.clone(),
        None => return StatusCode::SERVICE_UNAVAILABLE,
    };

    let trading_engine = api.infrastructure.get_trading_engine().await;
    let engine = trading_engine.read().await;

    // Try to fetch market data to verify exchange connectivity and consensus responsiveness
    match engine.get_market_data("BTCUSDT").await {
        Ok(market_data) => {
            let confidence = consensus_system
                .get_full_consensus(&market_data)
                .await
                .get_confidence();

            if confidence <= 0.0 {
                return StatusCode::SERVICE_UNAVAILABLE;
            }

            StatusCode::OK
        }
        Err(e) => {
            error!("Readiness check failed: {}", e);
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}

#[derive(serde::Serialize)]
struct HealthResponse {
    status: String,
    timestamp: i64,
    version: String,
    uptime: u64,
}

fn get_uptime_seconds() -> u64 {
    // In a real implementation, this would track actual uptime
    // For now, return a placeholder
    3600 // 1 hour
}

/// Record a trade metric
pub fn record_trade(success: bool, latency: f64) {
    TRADES_TOTAL.inc();

    if success {
        TRADES_SUCCESSFUL.inc();
    } else {
        TRADES_FAILED.inc();
    }

    TRADE_LATENCY.observe(latency);
}

/// Record consensus calculation
pub fn record_consensus(score: f64, latency: f64) {
    CONSENSUS_CALCULATIONS.inc();
    CONSENSUS_SCORE.set(score);
    CONSENSUS_LATENCY.observe(latency);
}

/// Record market data request
pub fn record_market_data(success: bool, latency: f64) {
    MARKET_DATA_REQUESTS.inc();

    if !success {
        MARKET_DATA_ERRORS.inc();
    }

    MARKET_DATA_LATENCY.observe(latency);
}

/// Update system metrics
pub fn update_system_metrics(balance: f64, daily_pnl: f64, win_rate: f64, active_positions: i64) {
    ACCOUNT_BALANCE.set(balance);
    DAILY_PNL.set(daily_pnl);
    WIN_RATE.set(win_rate);
    ACTIVE_POSITIONS.set(active_positions);
}

/// Update sentiment metrics
pub fn update_sentiment_metrics(score: f64, twitter_mentions: i64, telegram_messages: i64) {
    SENTIMENT_SCORE.set(score);
    TWITTER_MENTIONS.set(twitter_mentions);
    TELEGRAM_MESSAGES.set(telegram_messages);
}

/// Record API request
pub fn record_api_request(success: bool) {
    API_REQUESTS.inc();

    if !success {
        API_ERRORS.inc();
    }
}

/// Update WebSocket connections count
pub fn update_websocket_connections(count: i64) {
    WEBSOCKET_CONNECTIONS.set(count);
}

/// Record rate limit hit
pub fn record_rate_limit_hit() {
    RATE_LIMIT_HITS.inc();
}

/// Record circuit breaker state change
pub fn record_circuit_breaker(state: CircuitBreakerState) {
    match state {
        CircuitBreakerState::Closed => CIRCUIT_BREAKER_STATE.set(0),
        CircuitBreakerState::Open => {
            CIRCUIT_BREAKER_STATE.set(1);
            CIRCUIT_BREAKER_OPENS.inc();
        }
        CircuitBreakerState::HalfOpen => CIRCUIT_BREAKER_STATE.set(2),
    }
}

#[derive(Debug, Clone)]
pub enum CircuitBreakerState {
    Closed,
    Open,
    HalfOpen,
}
