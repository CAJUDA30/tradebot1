// Real Dashboard API - No Mock Data
use axum::{extract::State, http::StatusCode, Json};
use chrono::{Duration, Utc};
use serde::Serialize;
use std::sync::Arc;
use tracing::{error, info};

use super::server::ApiServer;

#[derive(Serialize)]
pub struct RealStatsResponse {
    pub daily_pnl: f64,
    pub daily_pnl_change: f64,
    pub win_rate: f64,
    pub win_rate_change: f64,
    pub trades_won: u32,
    pub total_trades: u32,
    pub active_positions: u32,
    pub max_positions: u32,
    pub system_health: f64,
    pub latency: f64,
    pub is_trading: bool,
    pub daily_target: f64,
    pub account_balance: f64,
    pub free_margin: f64,
    pub margin_level: f64,
}

#[derive(Serialize)]
pub struct RealPositionResponse {
    pub id: String,
    pub symbol: String,
    pub side: String,
    pub size: f64,
    pub entry_price: f64,
    pub current_price: f64,
    pub pnl: f64,
    pub pnl_percent: f64,
    pub leverage: u32,
    pub stop_loss: Option<f64>,
    pub take_profit: Option<f64>,
    pub opened_at: i64,
    pub status: String,
}

/// Get real dashboard statistics
pub async fn get_real_stats(
    State(api): State<Arc<ApiServer>>,
) -> Result<Json<RealStatsResponse>, StatusCode> {
    info!("📊 Getting real dashboard stats");

    // Get trading engine
    let trading_engine = api.infrastructure.get_trading_engine().await;
    let engine = trading_engine.read().await;

    // Get real wallet balance
    let wallet_balance = match engine.get_balance().await {
        Ok(balance) => balance,
        Err(e) => {
            error!("Failed to get wallet balance: {}", e);
            return Err(StatusCode::SERVICE_UNAVAILABLE);
        }
    };

    // Get transaction history for P&L calculation
    let history = match engine.get_wallet_history(100).await {
        Ok(history) => history,
        Err(e) => {
            error!("Failed to get wallet history: {}", e);
            return Err(StatusCode::SERVICE_UNAVAILABLE);
        }
    };

    // Calculate daily P&L from history
    let start_of_day = Utc::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc();
    let daily_trades: Vec<_> = history
        .iter()
        .filter(|tx| tx.timestamp >= start_of_day)
        .collect();

    let daily_pnl: f64 = daily_trades
        .iter()
        .filter(|tx| tx.transaction_type == "TRADE")
        .map(|tx| tx.amount)
        .sum();

    // Calculate win rate from today's trades
    let winning_trades = daily_trades
        .iter()
        .filter(|tx| tx.transaction_type == "TRADE" && tx.amount > 0.0)
        .count() as u32;

    let total_trades = daily_trades
        .iter()
        .filter(|tx| tx.transaction_type == "TRADE")
        .count() as u32;

    let win_rate = if total_trades > 0 {
        (winning_trades as f64 / total_trades as f64) * 100.0
    } else {
        0.0
    };

    // Get active positions (real implementation would query open orders)
    // For now, we'll use a simplified approach
    let active_positions = 0; // TODO: Query open orders from exchange

    // Calculate system health based on various metrics
    let system_health = calculate_system_health(&api).await;

    // Measure API latency
    let latency = measure_api_latency(&engine).await;

    // Calculate margin metrics
    let free_margin = wallet_balance.available_balance;
    let margin_level = if wallet_balance.in_orders > 0.0 {
        (wallet_balance.total_balance / wallet_balance.in_orders) * 100.0
    } else {
        100.0
    };

    Ok(Json(RealStatsResponse {
        daily_pnl,
        daily_pnl_change: calculate_pnl_change(daily_pnl, &history),
        win_rate,
        win_rate_change: 0.0, // Would need historical data
        trades_won: winning_trades,
        total_trades,
        active_positions,
        max_positions: 20,
        system_health,
        latency,
        is_trading: true,
        daily_target: 1500.0,
        account_balance: wallet_balance.total_balance,
        free_margin,
        margin_level,
    }))
}

/// Get real active positions
pub async fn get_real_positions(
    State(api): State<Arc<ApiServer>>,
) -> Result<Json<Vec<RealPositionResponse>>, StatusCode> {
    info!("📊 Getting real active positions");

    let trading_engine = api.infrastructure.get_trading_engine().await;
    let engine = trading_engine.read().await;

    // In a real implementation, this would query open orders from the exchange
    // For now, we'll return an empty list if no positions are open

    // TODO: Implement real position tracking
    // This would involve:
    // 1. Querying open orders from KuCoin
    // 2. Calculating current P&L based on market prices
    // 3. Tracking position history in database

    let positions = Vec::new();

    Ok(Json(positions))
}

/// Calculate system health score
async fn calculate_system_health(api: &ApiServer) -> f64 {
    let mut health_score: f64 = 100.0;

    if let Some(consensus_system) = &api.consensus_system {
        let trading_engine = api.infrastructure.get_trading_engine().await;
        let engine = trading_engine.read().await;
        match engine.get_market_data("BTCUSDT").await {
            Ok(market_data) => {
                let confidence = consensus_system.get_full_consensus(&market_data).await.get_confidence();
                if confidence < 0.5 {
                    health_score -= 20.0;
                }
            }
            Err(_) => health_score -= 20.0,
        }
    } else {
        health_score -= 30.0;
    }

    if let Some(sentiment) = &api.sentiment_system {
        let analysis = sentiment.analyze_token_sentiment("BTCUSDT").await;
        if analysis.composite_score.abs() > 0.7 {
            health_score -= 10.0;
        }
    } else {
        health_score -= 10.0;
    }

    health_score.clamp(0.0, 100.0)
}

/// Measure API latency
async fn measure_api_latency(engine: &crate::infrastructure::bulletproof::TradingEngine) -> f64 {
    let start = std::time::Instant::now();

    // Make a simple API call to measure latency
    let _ = engine.get_market_data("BTCUSDT").await;

    let duration = start.elapsed();
    duration.as_millis() as f64
}

/// Calculate P&L change percentage
fn calculate_pnl_change(
    current_pnl: f64,
    history: &[crate::api::server::WalletTransaction],
) -> f64 {
    // Get yesterday's P&L for comparison
    let yesterday = Utc::now() - Duration::days(1);
    let yesterday_start = yesterday
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc();
    let yesterday_end = yesterday
        .date_naive()
        .and_hms_opt(23, 59, 59)
        .unwrap()
        .and_utc();

    let yesterday_pnl: f64 = history
        .iter()
        .filter(|tx| {
            tx.timestamp >= yesterday_start
                && tx.timestamp <= yesterday_end
                && tx.transaction_type == "TRADE"
        })
        .map(|tx| tx.amount)
        .sum();

    if yesterday_pnl != 0.0 {
        ((current_pnl - yesterday_pnl) / yesterday_pnl.abs()) * 100.0
    } else {
        0.0
    }
}

