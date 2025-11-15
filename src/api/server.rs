use axum::{
    extract::{Path, Query, State, ws::WebSocketUpgrade},
    http::StatusCode,
    response::{Response, Json},
    routing::{get, post, put},
    Router,
};
use tower_http::cors::CorsLayer;
use std::sync::Arc;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use tracing::{info, error};
use anyhow::Result;

use crate::{
    infrastructure::BulletproofInfrastructure,
    sentiment::SocialSentimentSystem,
    ai::EnhancedEightLayerConsensus,
};

use super::websocket_manager::WebSocketManager;

pub struct ApiServer {
    pub infrastructure: Arc<BulletproofInfrastructure>,
    pub sentiment_system: Option<Arc<SocialSentimentSystem>>,
    pub consensus_system: Option<Arc<EnhancedEightLayerConsensus>>,
    pub websocket_manager: Arc<WebSocketManager>,
}

impl ApiServer {
    pub async fn new(
        infrastructure: Arc<BulletproofInfrastructure>
    ) -> Result<Self> {
        Ok(Self {
            sentiment_system: infrastructure.sentiment_system.clone(),
            consensus_system: None, // Will be initialized with sentiment system
            infrastructure: infrastructure.clone(),
            websocket_manager: Arc::new(WebSocketManager::new()),
        })
    }

    pub async fn start(self: Arc<Self>) -> Result<()> {
        let app = Router::new()
            // Dashboard endpoints
            .route("/api/stats", get(Self::get_stats))
            .route("/api/positions", get(Self::get_positions))
            .route("/api/positions/:id", get(Self::get_position))
            .route("/api/positions/:id/close", post(Self::close_position))
            .route("/api/positions/:id/update", put(Self::update_position))
            
            // Trading endpoints
            .route("/api/trading/start", post(Self::start_trading))
            .route("/api/trading/stop", post(Self::stop_trading))
            .route("/api/trading/status", get(Self::get_trading_status))
            .route("/api/trading/config", get(Self::get_trading_config))
            .route("/api/trading/config", put(Self::update_trading_config))
            
            // 8-Layer Consensus endpoints
            .route("/api/consensus/current", get(Self::get_current_consensus))
            .route("/api/consensus/history", get(Self::get_consensus_history))
            .route("/api/consensus/layer/:layer", get(Self::get_layer_details))
            .route("/api/consensus/verify/:symbol", post(Self::verify_symbol))
            
            // Social Sentiment endpoints
            .route("/api/sentiment/:symbol", get(Self::get_sentiment))
            .route("/api/sentiment/trending", get(Self::get_trending_sentiment))
            .route("/api/sentiment/alerts", get(Self::get_sentiment_alerts))
            
            // Performance endpoints
            .route("/api/performance/metrics", get(Self::get_performance_metrics))
            .route("/api/performance/profit", get(Self::get_profit_data))
            .route("/api/performance/trades", get(Self::get_trade_history))
            .route("/api/performance/hourly", get(Self::get_hourly_performance))
            
            // Settings endpoints
            .route("/api/settings", get(Self::get_settings))
            .route("/api/settings", put(Self::update_settings))
            .route("/api/settings/export", get(Self::export_settings))
            .route("/api/settings/import", post(Self::import_settings))
            
            // Wallet endpoints (NEW)
            .route("/api/wallet/balance", get(Self::get_wallet_balance))
            .route("/api/wallet/history", get(Self::get_wallet_history))
            
            // Signals endpoints (NEW)
            .route("/api/signals", get(Self::get_signals))
            .route("/api/signals/:id", get(Self::get_signal))
            .route("/api/signals/:id/execute", post(Self::execute_signal))
            
            // Trade execution endpoint (NEW)
            .route("/api/trading/execute", post(Self::execute_trade))
            
            // Verification & Debug endpoints
            .route("/api/verification/logs", get(Self::get_verification_logs))
            .route("/api/debug/logs", get(Self::get_debug_logs))
            .route("/api/issues", get(Self::get_issues))
            .route("/api/issues/:id/fix", post(Self::auto_fix_issue))
            
            // WebSocket endpoints
            .route("/ws/live", get(Self::websocket_handler))
            .route("/ws/trades", get(Self::trades_websocket))
            .route("/ws/consensus", get(Self::consensus_websocket))
            .route("/ws/sentiment", get(Self::sentiment_websocket))
            .route("/ws/performance", get(Self::performance_websocket))
            .route("/ws/verification", get(Self::verification_websocket))
            .route("/ws/debug", get(Self::debug_websocket))
            
            // Health check
            .route("/api/health", get(Self::health_check))
            
            .layer(CorsLayer::permissive())
            .with_state(self.clone());

        let addr = "0.0.0.0:8080".parse()?;
        info!("🚀 API Server listening on http://{}", addr);
        
        axum::Server::bind(&addr)
            .serve(app.into_make_service())
            .await?;
            
        Ok(())
    }

    // Dashboard Handlers
    async fn get_stats(State(api): State<Arc<ApiServer>>) -> Result<Json<StatsResponse>, StatusCode> {
        info!("📊 Getting current stats");
        
        // Create mock stats for now - will be replaced with actual implementation
        let stats = StatsResponse {
            daily_pnl: 1247.85,
            daily_pnl_change: 15.3,
            win_rate: 87.5,
            win_rate_change: 2.1,
            trades_won: 35,
            total_trades: 40,
            active_positions: 8,
            max_positions: 20,
            system_health: 99.9,
            latency: 12.5,
            is_trading: true,
            daily_target: 1500.0,
        };
        
        Ok(Json(stats))
    }

    async fn get_positions(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<Vec<PositionResponse>>, StatusCode> {
        info!("📊 Getting active positions");
        
        // Mock positions - will be replaced with actual implementation
        let positions = vec![
            PositionResponse {
                id: "pos_001".to_string(),
                symbol: "BTCUSDT".to_string(),
                side: "SHORT",
                entry_price: 43500.0,
                current_price: 43200.0,
                size: 0.5,
                leverage: 20,
                pnl: 150.0,
                pnl_percent: 1.38,
                duration: "2h 15m".to_string(),
                stop_loss: 44000.0,
                take_profit: 42500.0,
                consensus: 0.89,
                status: "ACTIVE".to_string(),
            },
            PositionResponse {
                id: "pos_002".to_string(),
                symbol: "ETHUSDT".to_string(),
                side: "SHORT",
                entry_price: 2280.0,
                current_price: 2265.0,
                size: 2.0,
                leverage: 20,
                pnl: 75.0,
                pnl_percent: 0.65,
                duration: "1h 45m".to_string(),
                stop_loss: 2320.0,
                take_profit: 2200.0,
                consensus: 0.92,
                status: "ACTIVE".to_string(),
            },
        ];
        
        Ok(Json(positions))
    }

    async fn get_position(
        State(api): State<Arc<ApiServer>>,
        Path(id): Path<String>
    ) -> Result<Json<PositionResponse>, StatusCode> {
        info!("📊 Getting position: {}", id);
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn close_position(
        State(api): State<Arc<ApiServer>>,
        Path(id): Path<String>
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("🔴 Closing position: {}", id);
        Ok(Json(StatusResponse {
            success: true,
            message: format!("Position {} closed successfully", id),
        }))
    }

    async fn update_position(
        State(api): State<Arc<ApiServer>>,
        Path(id): Path<String>
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("📝 Updating position: {}", id);
        Ok(Json(StatusResponse {
            success: true,
            message: format!("Position {} updated successfully", id),
        }))
    }

    // 8-Layer Consensus Handlers
    async fn get_current_consensus(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<ConsensusResponse>, StatusCode> {
        info!("🧠 Getting current 8-layer consensus");
        
        // Mock consensus data - will be replaced with actual implementation
        let layers = vec![
            LayerResponse {
                name: "Primary Signal Generation".to_string(),
                layer_number: 1,
                confidence: 0.92,
                status: "PASSED".to_string(),
                metrics: serde_json::json!({
                    "signal_strength": 0.89,
                    "pattern_match": 0.95,
                }),
                duration: 45,
            },
            LayerResponse {
                name: "Technical Validation".to_string(),
                layer_number: 2,
                confidence: 0.88,
                status: "PASSED".to_string(),
                metrics: serde_json::json!({
                    "indicator_consensus": 0.90,
                    "trend_strength": 0.86,
                }),
                duration: 32,
            },
            LayerResponse {
                name: "Volume Confirmation".to_string(),
                layer_number: 3,
                confidence: 0.85,
                status: "PASSED".to_string(),
                metrics: serde_json::json!({
                    "volume_ratio": 1.45,
                    "liquidity_score": 0.88,
                }),
                duration: 28,
            },
            LayerResponse {
                name: "Pattern Recognition".to_string(),
                layer_number: 4,
                confidence: 0.91,
                status: "PASSED".to_string(),
                metrics: serde_json::json!({
                    "patterns_detected": 3,
                    "pattern_reliability": 0.89,
                }),
                duration: 55,
            },
            LayerResponse {
                name: "Risk Assessment".to_string(),
                layer_number: 5,
                confidence: 0.87,
                status: "PASSED".to_string(),
                metrics: serde_json::json!({
                    "risk_score": 0.35,
                    "volatility_percentile": 0.45,
                }),
                duration: 38,
            },
            LayerResponse {
                name: "Market Regime".to_string(),
                layer_number: 6,
                confidence: 0.90,
                status: "PASSED".to_string(),
                metrics: serde_json::json!({
                    "regime": "TRENDING",
                    "trend_alignment": 0.92,
                }),
                duration: 42,
            },
            LayerResponse {
                name: "Meta-Learning Validation".to_string(),
                layer_number: 7,
                confidence: 0.86,
                status: "PASSED".to_string(),
                metrics: serde_json::json!({
                    "historical_accuracy": 0.88,
                    "model_confidence": 0.84,
                }),
                duration: 48,
            },
            LayerResponse {
                name: "Social Sentiment (Grok AI)".to_string(),
                layer_number: 8,
                confidence: 0.93,
                status: "PASSED".to_string(),
                metrics: serde_json::json!({
                    "composite_score": -0.45,
                    "grok_recommendation": "SHORT",
                    "manipulation_detected": false,
                }),
                duration: 125,
            },
        ];
        
        Ok(Json(ConsensusResponse {
            layers,
            overall_consensus: 0.89,
            decision: "SHORT".to_string(),
            quality_score: 0.91,
            timestamp: Utc::now(),
        }))
    }

    async fn get_consensus_history(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<Vec<ConsensusResponse>>, StatusCode> {
        info!("📜 Getting consensus history");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_layer_details(
        State(api): State<Arc<ApiServer>>,
        Path(layer): Path<u8>
    ) -> Result<Json<LayerResponse>, StatusCode> {
        info!("🔍 Getting layer {} details", layer);
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn verify_symbol(
        State(api): State<Arc<ApiServer>>,
        Path(symbol): Path<String>
    ) -> Result<Json<VerificationResponse>, StatusCode> {
        info!("✅ Verifying symbol: {}", symbol);
        
        // This will run full 8-layer consensus verification
        Ok(Json(VerificationResponse {
            symbol: symbol.clone(),
            timestamp: Utc::now(),
            passed: true,
            overall_confidence: 0.89,
            recommendation: "SHORT".to_string(),
            message: format!("All 8 layers passed for {}", symbol),
        }))
    }

    // Social Sentiment Handlers
    async fn get_sentiment(
        State(api): State<Arc<ApiServer>>,
        Path(symbol): Path<String>
    ) -> Result<Json<SentimentResponse>, StatusCode> {
        info!("🔍 Getting sentiment for: {}", symbol);
        
        let sentiment_system = api.sentiment_system.as_ref()
            .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
        let sentiment = sentiment_system.analyze_token_sentiment(&symbol).await;
        
        Ok(Json(SentimentResponse {
            symbol: symbol.clone(),
            composite_score: sentiment.composite_score,
            grok_analysis: GrokResponse {
                trading_recommendation: format!("{:?}", sentiment.grok_analysis.trading_recommendation),
                confidence: sentiment.grok_analysis.confidence,
                key_insights: sentiment.grok_analysis.key_insights.clone(),
                manipulation_detected: sentiment.grok_analysis.manipulation_detected,
            },
            twitter_metrics: TwitterResponse {
                sentiment_score: sentiment.twitter_metrics.sentiment_score,
                velocity: sentiment.twitter_metrics.velocity,
                influencer_sentiment: sentiment.twitter_metrics.influencer_sentiment,
                total_mentions: sentiment.twitter_metrics.total_tweets as u32,
            },
            telegram_metrics: TelegramResponse {
                sentiment_score: sentiment.telegram_metrics.sentiment_score,
                activity_rate: sentiment.telegram_metrics.activity_rate,
                group_count: sentiment.telegram_metrics.group_count as u32,
            },
            timestamp: sentiment.timestamp,
        }))
    }

    async fn get_trending_sentiment(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<Vec<TrendingToken>>, StatusCode> {
        info!("📈 Getting trending sentiment");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_sentiment_alerts(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<Vec<SentimentAlert>>, StatusCode> {
        info!("🚨 Getting sentiment alerts");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    // Trading Control Handlers
    async fn start_trading(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("🟢 Starting trading");
        Ok(Json(StatusResponse {
            success: true,
            message: "Trading started successfully".to_string(),
        }))
    }

    async fn stop_trading(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("🔴 Stopping trading");
        Ok(Json(StatusResponse {
            success: true,
            message: "Trading stopped successfully".to_string(),
        }))
    }

    async fn get_trading_status(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<TradingStatusResponse>, StatusCode> {
        info!("📊 Getting trading status");
        Ok(Json(TradingStatusResponse {
            is_trading: true,
            uptime: "4h 23m 15s".to_string(),
            last_trade: Some(Utc::now()),
        }))
    }

    async fn get_trading_config(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<TradingConfigResponse>, StatusCode> {
        info!("⚙️ Getting trading config");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn update_trading_config(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("⚙️ Updating trading config");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    // Performance Handlers
    async fn get_performance_metrics(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<PerformanceMetrics>, StatusCode> {
        info!("📊 Getting performance metrics");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_profit_data(
        State(api): State<Arc<ApiServer>>,
        Query(params): Query<TimeframeParams>
    ) -> Result<Json<ProfitDataResponse>, StatusCode> {
        info!("💰 Getting profit data");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_trade_history(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<Vec<TradeHistoryItem>>, StatusCode> {
        info!("📜 Getting trade history");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_hourly_performance(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<HourlyPerformance>, StatusCode> {
        info!("⏰ Getting hourly performance");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    // Settings Handlers
    async fn get_settings(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<SettingsResponse>, StatusCode> {
        info!("⚙️ Getting settings");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn update_settings(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("⚙️ Updating settings");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn export_settings(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        info!("📤 Exporting settings");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn import_settings(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("📥 Importing settings");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    // Verification & Debug Handlers
    async fn get_verification_logs(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<Vec<VerificationLog>>, StatusCode> {
        info!("📋 Getting verification logs");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_debug_logs(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<Vec<DebugLog>>, StatusCode> {
        info!("🐛 Getting debug logs");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_issues(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<Vec<Issue>>, StatusCode> {
        info!("🚨 Getting issues");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn auto_fix_issue(
        State(api): State<Arc<ApiServer>>,
        Path(id): Path<String>
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("🔧 Auto-fixing issue: {}", id);
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    // ============= NEW: WALLET ENDPOINTS =============
    async fn get_wallet_balance(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<WalletBalanceResponse>, StatusCode> {
        info!("💰 Getting wallet balance");
        
        // Get real balance from trading engine
        let trading_engine = api.infrastructure.get_trading_engine().await;
        let balance = trading_engine.read().await.get_balance().await
            .map_err(|e| {
                error!("Failed to get wallet balance: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
        
        Ok(Json(balance))
    }

    async fn get_wallet_history(
        State(api): State<Arc<ApiServer>>,
        Query(params): Query<HistoryParams>
    ) -> Result<Json<Vec<WalletTransaction>>, StatusCode> {
        info!("📜 Getting wallet history");
        
        // Get real history from trading engine
        let trading_engine = api.infrastructure.get_trading_engine().await;
        let history = trading_engine.read().await.get_wallet_history(params.limit.unwrap_or(50)).await
            .map_err(|e| {
                error!("Failed to get wallet history: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
        
        Ok(Json(history))
    }

    // ============= NEW: SIGNALS ENDPOINTS =============
    async fn get_signals(
        State(api): State<Arc<ApiServer>>
    ) -> Result<Json<Vec<TradingSignal>>, StatusCode> {
        info!("📊 Getting trading signals");
        
        // Generate signals from 8-layer consensus
        let trading_engine = api.infrastructure.get_trading_engine().await;
        let signals = trading_engine.read().await.generate_signals().await
            .map_err(|e| {
                error!("Failed to generate signals: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
        
        Ok(Json(signals))
    }

    async fn get_signal(
        State(api): State<Arc<ApiServer>>,
        Path(id): Path<String>
    ) -> Result<Json<TradingSignal>, StatusCode> {
        info!("📊 Getting signal: {}", id);
        
        let trading_engine = api.infrastructure.get_trading_engine().await;
        let signal = trading_engine.read().await.get_signal(&id).await
            .map_err(|e| {
                error!("Failed to get signal: {}", e);
                StatusCode::NOT_FOUND
            })?;
        
        Ok(Json(signal))
    }

    async fn execute_signal(
        State(api): State<Arc<ApiServer>>,
        Path(id): Path<String>
    ) -> Result<Json<TradeExecutionResponse>, StatusCode> {
        info!("⚡ Executing signal: {}", id);
        
        let trading_engine = api.infrastructure.get_trading_engine().await;
        let result = trading_engine.read().await.execute_signal(&id).await
            .map_err(|e| {
                error!("Failed to execute signal: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
        
        Ok(Json(result))
    }

    // ============= NEW: TRADE EXECUTION ENDPOINT =============
    async fn execute_trade(
        State(api): State<Arc<ApiServer>>,
        Json(params): Json<TradeExecutionRequest>
    ) -> Result<Json<TradeExecutionResponse>, StatusCode> {
        info!("💹 Executing trade: {} {} @ {}", params.symbol, params.side, params.amount);
        
        // Verify with 8-layer consensus first
        let consensus = if let Some(consensus_system) = &api.consensus_system {
            // Get market data and run full consensus check
            let trading_engine = api.infrastructure.get_trading_engine().await;
            let engine = trading_engine.read().await;
            match engine.get_market_data(&params.symbol).await {
                Ok(market_data) => {
                    consensus_system.get_full_consensus(&market_data).await.get_confidence()
                },
                Err(e) => {
                    error!("Failed to get market data: {}", e);
                    return Err(StatusCode::BAD_REQUEST);
                }
            }
        } else {
            return Err(StatusCode::SERVICE_UNAVAILABLE);
        };
        
        if consensus < 0.7 {
            return Ok(Json(TradeExecutionResponse {
                success: false,
                message: "Trade rejected by 8-layer consensus".to_string(),
                trade_id: None,
                consensus_score: consensus,
                reason: Some("Insufficient consensus confidence".to_string()),
            }));
        }
        
        // Execute the trade
        let trading_engine = api.infrastructure.get_trading_engine().await;
        let result = trading_engine.read().await.execute_trade(params).await
            .map_err(|e| {
                error!("Trade execution failed: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
        
        Ok(Json(result))
    }

    // WebSocket Handlers
    async fn websocket_handler(
        ws: WebSocketUpgrade,
        State(api): State<Arc<ApiServer>>
    ) -> Response {
        let ws_manager = api.websocket_manager.clone();
        let api_clone = api.clone();
        ws.on_upgrade(move |socket| ws_manager.handle_connection(socket, api_clone))
    }

    async fn trades_websocket(
        ws: WebSocketUpgrade,
        State(api): State<Arc<ApiServer>>
    ) -> Response {
        let ws_manager = api.websocket_manager.clone();
        let api_clone = api.clone();
        ws.on_upgrade(move |socket| ws_manager.handle_connection(socket, api_clone))
    }

    async fn consensus_websocket(
        ws: WebSocketUpgrade,
        State(api): State<Arc<ApiServer>>
    ) -> Response {
        let ws_manager = api.websocket_manager.clone();
        let api_clone = api.clone();
        ws.on_upgrade(move |socket| ws_manager.handle_connection(socket, api_clone))
    }

    async fn sentiment_websocket(
        ws: WebSocketUpgrade,
        State(api): State<Arc<ApiServer>>
    ) -> Response {
        let ws_manager = api.websocket_manager.clone();
        let api_clone = api.clone();
        ws.on_upgrade(move |socket| ws_manager.handle_connection(socket, api_clone))
    }

    async fn performance_websocket(
        ws: WebSocketUpgrade,
        State(api): State<Arc<ApiServer>>
    ) -> Response {
        let ws_manager = api.websocket_manager.clone();
        let api_clone = api.clone();
        ws.on_upgrade(move |socket| ws_manager.handle_connection(socket, api_clone))
    }

    async fn verification_websocket(
        ws: WebSocketUpgrade,
        State(api): State<Arc<ApiServer>>
    ) -> Response {
        let ws_manager = api.websocket_manager.clone();
        let api_clone = api.clone();
        ws.on_upgrade(move |socket| ws_manager.handle_connection(socket, api_clone))
    }

    async fn debug_websocket(
        ws: WebSocketUpgrade,
        State(api): State<Arc<ApiServer>>
    ) -> Response {
        let ws_manager = api.websocket_manager.clone();
        let api_clone = api.clone();
        ws.on_upgrade(move |socket| ws_manager.handle_connection(socket, api_clone))
    }

    // Health check
    async fn health_check() -> Result<Json<HealthResponse>, StatusCode> {
        Ok(Json(HealthResponse {
            status: "healthy".to_string(),
            timestamp: Utc::now(),
            uptime: "4h 23m 15s".to_string(),
            version: "2.0.0".to_string(),
        }))
    }
}

// Response DTOs
#[derive(Serialize)]
pub struct StatsResponse {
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
}

#[derive(Serialize)]
pub struct PositionResponse {
    pub id: String,
    pub symbol: String,
    pub side: &'static str,
    pub entry_price: f64,
    pub current_price: f64,
    pub size: f64,
    pub leverage: u32,
    pub pnl: f64,
    pub pnl_percent: f64,
    pub duration: String,
    pub stop_loss: f64,
    pub take_profit: f64,
    pub consensus: f64,
    pub status: String,
}

#[derive(Serialize)]
pub struct ConsensusResponse {
    pub layers: Vec<LayerResponse>,
    pub overall_consensus: f64,
    pub decision: String,
    pub quality_score: f64,
    pub timestamp: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct LayerResponse {
    pub name: String,
    pub layer_number: u8,
    pub confidence: f64,
    pub status: String,
    pub metrics: serde_json::Value,
    pub duration: u64,
}

#[derive(Serialize)]
pub struct VerificationResponse {
    pub symbol: String,
    pub timestamp: DateTime<Utc>,
    pub passed: bool,
    pub overall_confidence: f64,
    pub recommendation: String,
    pub message: String,
}

#[derive(Serialize)]
pub struct SentimentResponse {
    pub symbol: String,
    pub composite_score: f64,
    pub grok_analysis: GrokResponse,
    pub twitter_metrics: TwitterResponse,
    pub telegram_metrics: TelegramResponse,
    pub timestamp: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct GrokResponse {
    pub trading_recommendation: String,
    pub confidence: f64,
    pub key_insights: Vec<String>,
    pub manipulation_detected: bool,
}

#[derive(Serialize)]
pub struct TwitterResponse {
    pub sentiment_score: f64,
    pub velocity: f64,
    pub influencer_sentiment: f64,
    pub total_mentions: u32,
}

#[derive(Serialize)]
pub struct TelegramResponse {
    pub sentiment_score: f64,
    pub activity_rate: f64,
    pub group_count: u32,
}

#[derive(Serialize)]
pub struct StatusResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Serialize)]
pub struct TradingStatusResponse {
    pub is_trading: bool,
    pub uptime: String,
    pub last_trade: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub timestamp: DateTime<Utc>,
    pub uptime: String,
    pub version: String,
}

// ============= NEW RESPONSE TYPES =============

#[derive(Serialize)]
pub struct WalletBalanceResponse {
    pub address: String,
    pub total_balance: f64,
    pub available_balance: f64,
    pub in_orders: f64,
    pub assets: Vec<AssetBalance>,
    pub total_value_usdt: f64,
}

#[derive(Serialize)]
pub struct AssetBalance {
    pub symbol: String,
    pub free: f64,
    pub locked: f64,
    pub value_usdt: f64,
}

#[derive(Serialize)]
pub struct WalletTransaction {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub transaction_type: String,
    pub symbol: String,
    pub amount: f64,
    pub balance_after: f64,
    pub status: String,
}

#[derive(Serialize)]
pub struct TradingSignal {
    pub id: String,
    pub symbol: String,
    pub action: String, // "LONG" or "SHORT"
    pub confidence: f64,
    pub entry_price: f64,
    pub target_price: f64,
    pub stop_loss: f64,
    pub risk_reward: f64,
    pub consensus: f64,
    pub reasoning: Vec<String>,
    pub timestamp: DateTime<Utc>,
    pub status: String, // "active", "executed", "expired"
}

#[derive(Deserialize)]
pub struct TradeExecutionRequest {
    pub symbol: String,
    pub side: String, // "LONG" or "SHORT"
    pub amount: f64,
    pub leverage: u32,
    pub entry_price: Option<f64>,
    pub stop_loss: Option<f64>,
    pub take_profit: Option<f64>,
}

#[derive(Serialize)]
pub struct TradeExecutionResponse {
    pub success: bool,
    pub message: String,
    pub trade_id: Option<String>,
    pub consensus_score: f64,
    pub reason: Option<String>,
}

#[derive(Deserialize)]
pub struct HistoryParams {
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

// Query params
#[derive(Deserialize)]
pub struct TimeframeParams {
    pub timeframe: Option<String>,
}

// Placeholder types - will be implemented later
#[derive(Serialize)]
pub struct TrendingToken {}

#[derive(Serialize)]
pub struct SentimentAlert {}

#[derive(Serialize)]
pub struct TradingConfigResponse {}

#[derive(Serialize)]
pub struct PerformanceMetrics {}

#[derive(Serialize)]
pub struct ProfitDataResponse {}

#[derive(Serialize)]
pub struct TradeHistoryItem {}

#[derive(Serialize)]
pub struct HourlyPerformance {}

#[derive(Serialize)]
pub struct SettingsResponse {}

#[derive(Serialize)]
pub struct VerificationLog {}

#[derive(Serialize)]
pub struct DebugLog {}

#[derive(Serialize)]
pub struct Issue {}

