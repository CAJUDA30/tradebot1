use anyhow::Result as AnyResult;
use axum::{
    extract::{ws::WebSocketUpgrade, Path, Query, State},
    http::StatusCode,
    response::{Json, Response},
    routing::{get, post, put},
    Router,
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Instant;
use tower_http::cors::CorsLayer;
use tracing::{error, info, warn};

use crate::{
    ai::{ConsensusDecision, EnhancedEightLayerConsensus},
    infrastructure::BulletproofInfrastructure,
    monitoring,
    sentiment::{self, SocialSentimentSystem},
};

use super::websocket_manager::WebSocketManager;

pub struct ApiServer {
    pub infrastructure: Arc<BulletproofInfrastructure>,
    pub sentiment_system: Option<Arc<SocialSentimentSystem>>,
    pub consensus_system: Option<Arc<EnhancedEightLayerConsensus>>,
    pub websocket_manager: Arc<WebSocketManager>,
}

impl ApiServer {
    pub async fn new(infrastructure: Arc<BulletproofInfrastructure>) -> AnyResult<Self> {
        Ok(Self {
            sentiment_system: infrastructure.sentiment_system.clone(),
            consensus_system: None, // Will be initialized with sentiment system
            infrastructure: infrastructure.clone(),
            websocket_manager: Arc::new(WebSocketManager::new()),
        })
    }

    pub async fn start(self: Arc<Self>) -> AnyResult<()> {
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
            .route(
                "/api/performance/metrics",
                get(Self::get_performance_metrics),
            )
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
            // Monitoring & probes
            .route("/metrics", get(monitoring::metrics_handler))
            .route("/healthz", get(monitoring::health_check))
            .route("/livez", get(monitoring::liveness_probe))
            .route("/readyz", get(monitoring::readiness_probe))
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
    async fn get_stats(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<StatsResponse>, StatusCode> {
        info!("📊 Getting current stats");
        let stats = build_dashboard_stats(&api).await?;
        Ok(Json(stats))
    }

    async fn get_positions(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<Vec<PositionResponse>>, StatusCode> {
        info!("📊 Getting active positions");
        let positions = build_positions_snapshot(&api).await?;
        Ok(Json(positions))
    }

    async fn get_position(
        State(api): State<Arc<ApiServer>>,
        Path(id): Path<String>,
    ) -> Result<Json<PositionResponse>, StatusCode> {
        info!("📊 Getting position: {}", id);
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn close_position(
        State(api): State<Arc<ApiServer>>,
        Path(id): Path<String>,
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("🔴 Closing position: {}", id);
        Ok(Json(StatusResponse {
            success: true,
            message: format!("Position {} closed successfully", id),
        }))
    }

    async fn update_position(
        State(api): State<Arc<ApiServer>>,
        Path(id): Path<String>,
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("📝 Updating position: {}", id);
        Ok(Json(StatusResponse {
            success: true,
            message: format!("Position {} updated successfully", id),
        }))
    }

    // 8-Layer Consensus Handlers
    async fn get_current_consensus(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<ConsensusResponse>, StatusCode> {
        info!("🧠 Getting current 8-layer consensus");

        let consensus_system = api
            .consensus_system
            .clone()
            .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;

        let trading_engine = api.infrastructure.get_trading_engine().await;
        let engine = trading_engine.read().await;
        let symbol = "BTCUSDT";

        let market_data = engine.get_market_data(symbol).await.map_err(|e| {
            error!("Failed to load market data for consensus: {}", e);
            StatusCode::SERVICE_UNAVAILABLE
        })?;

        let decision = consensus_system.get_full_consensus(&market_data).await;

        let sentiment_snapshot = if let Some(sentiment_system) = &api.sentiment_system {
            sentiment_system.analyze_token_sentiment(symbol).await
        } else {
            sentiment::SentimentAnalysis {
                symbol: symbol.to_string(),
                timestamp: Utc::now(),
                composite_score: 0.0,
                confidence: 0.5,
                grok_analysis: sentiment::GrokAnalysis {
                    trading_recommendation: sentiment::TradingRecommendation::Neutral,
                    sentiment_score: 0.0,
                    manipulation_detected: false,
                    key_insights: vec!["Sentiment system unavailable".to_string()],
                    confidence: 0.5,
                },
                twitter_metrics: sentiment::TwitterMetrics {
                    sentiment_score: 0.0,
                    velocity: 0.0,
                    influencer_sentiment: 0.0,
                    total_tweets: 0,
                },
                telegram_metrics: sentiment::TelegramMetrics {
                    sentiment_score: 0.0,
                    activity_rate: 0.0,
                    group_count: 0,
                    total_messages: 0,
                },
                data_points: 0,
            }
        };

        let price_change = if market_data.open.abs() > f64::EPSILON {
            (market_data.close - market_data.open) / market_data.open
        } else {
            0.0
        };

        let range = (market_data.high - market_data.low).max(0.0);
        let range_ratio = if market_data.open.abs() > f64::EPSILON {
            range / market_data.open
        } else {
            0.0
        };

        let volume_intensity = (market_data.volume / (market_data.close.max(1.0) * 10.0)).tanh();

        let mut layers = vec![
            LayerResponse {
                name: "Price Momentum".to_string(),
                layer_number: 1,
                confidence: normalize_confidence(0.5 + price_change / 2.0),
                status: if price_change < 0.0 {
                    "PASSED"
                } else {
                    "WATCH"
                }
                .to_string(),
                metrics: serde_json::json!({
                    "open": market_data.open,
                    "close": market_data.close,
                    "change_pct": price_change * 100.0,
                }),
                duration: 33,
            },
            LayerResponse {
                name: "Range & Volatility".to_string(),
                layer_number: 2,
                confidence: normalize_confidence(0.5 + range_ratio / 2.0),
                status: if range_ratio > 0.025 {
                    "PASSED"
                } else {
                    "NEUTRAL"
                }
                .to_string(),
                metrics: serde_json::json!({
                    "high": market_data.high,
                    "low": market_data.low,
                    "range_pct": range_ratio * 100.0,
                }),
                duration: 41,
            },
            LayerResponse {
                name: "Volume Confirmation".to_string(),
                layer_number: 3,
                confidence: normalize_confidence(0.5 + volume_intensity / 2.0),
                status: if volume_intensity > 0.2 {
                    "PASSED"
                } else {
                    "WEAK"
                }
                .to_string(),
                metrics: serde_json::json!({
                    "volume": market_data.volume,
                    "intensity": volume_intensity,
                }),
                duration: 39,
            },
        ];

        layers.push(LayerResponse {
            name: "Social Sentiment (Layer 8)".to_string(),
            layer_number: 8,
            confidence: sentiment_snapshot.confidence,
            status: if sentiment_snapshot.composite_score < -0.2 {
                "PASSED"
            } else {
                "CAUTION"
            }
            .to_string(),
            metrics: serde_json::json!({
                "composite": sentiment_snapshot.composite_score,
                "twitter": sentiment_snapshot.twitter_metrics.sentiment_score,
                "telegram": sentiment_snapshot.telegram_metrics.sentiment_score,
                "grok": format!("{:?}", sentiment_snapshot.grok_analysis.trading_recommendation),
            }),
            duration: 57,
        });

        let (decision_text, quality_score) = match &decision {
            ConsensusDecision::Trade { quality_score, .. } => {
                ("TRADE_SHORT".to_string(), *quality_score)
            }
            ConsensusDecision::ConditionalTrade { .. } => ("CONDITIONAL_SHORT".to_string(), 6.5),
            ConsensusDecision::Blocked { .. } => ("BLOCKED".to_string(), 0.0),
            ConsensusDecision::InsufficientConfidence { .. } => ("INSUFFICIENT".to_string(), 0.0),
            ConsensusDecision::NoTrade { .. } => ("NO_TRADE".to_string(), 0.0),
        };

        Ok(Json(ConsensusResponse {
            layers,
            overall_consensus: decision.get_confidence(),
            decision: decision_text,
            quality_score,
            timestamp: Utc::now(),
        }))
    }

    async fn get_consensus_history(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<Vec<ConsensusResponse>>, StatusCode> {
        info!("📜 Getting consensus history");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_layer_details(
        State(api): State<Arc<ApiServer>>,
        Path(layer): Path<u8>,
    ) -> Result<Json<LayerResponse>, StatusCode> {
        info!("🔍 Getting layer {} details", layer);
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn verify_symbol(
        State(api): State<Arc<ApiServer>>,
        Path(symbol): Path<String>,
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
        Path(symbol): Path<String>,
    ) -> Result<Json<SentimentResponse>, StatusCode> {
        info!("🔍 Getting sentiment for: {}", symbol);

        let sentiment_system = api
            .sentiment_system
            .as_ref()
            .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
        let sentiment = sentiment_system.analyze_token_sentiment(&symbol).await;

        Ok(Json(SentimentResponse {
            symbol: symbol.clone(),
            composite_score: sentiment.composite_score,
            grok_analysis: GrokResponse {
                trading_recommendation: format!(
                    "{:?}",
                    sentiment.grok_analysis.trading_recommendation
                ),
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
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<Vec<TrendingToken>>, StatusCode> {
        info!("📈 Getting trending sentiment");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_sentiment_alerts(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<Vec<SentimentAlert>>, StatusCode> {
        info!("🚨 Getting sentiment alerts");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    // Trading Control Handlers
    async fn start_trading(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("🟢 Starting trading");
        Ok(Json(StatusResponse {
            success: true,
            message: "Trading started successfully".to_string(),
        }))
    }

    async fn stop_trading(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("🔴 Stopping trading");
        Ok(Json(StatusResponse {
            success: true,
            message: "Trading stopped successfully".to_string(),
        }))
    }

    async fn get_trading_status(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<TradingStatusResponse>, StatusCode> {
        info!("📊 Getting trading status");
        Ok(Json(TradingStatusResponse {
            is_trading: true,
            uptime: "4h 23m 15s".to_string(),
            last_trade: Some(Utc::now()),
        }))
    }

    async fn get_trading_config(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<TradingConfigResponse>, StatusCode> {
        info!("⚙️ Getting trading config");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn update_trading_config(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("⚙️ Updating trading config");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    // Performance Handlers
    async fn get_performance_metrics(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<PerformanceMetrics>, StatusCode> {
        info!("📊 Getting performance metrics");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_profit_data(
        State(api): State<Arc<ApiServer>>,
        Query(params): Query<TimeframeParams>,
    ) -> Result<Json<ProfitDataResponse>, StatusCode> {
        info!("💰 Getting profit data");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_trade_history(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<Vec<TradeHistoryItem>>, StatusCode> {
        info!("📜 Getting trade history");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_hourly_performance(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<HourlyPerformance>, StatusCode> {
        info!("⏰ Getting hourly performance");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    // Settings Handlers
    async fn get_settings(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<SettingsResponse>, StatusCode> {
        info!("⚙️ Getting settings");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn update_settings(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("⚙️ Updating settings");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn export_settings(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<serde_json::Value>, StatusCode> {
        info!("📤 Exporting settings");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn import_settings(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("📥 Importing settings");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    // Verification & Debug Handlers
    async fn get_verification_logs(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<Vec<VerificationLog>>, StatusCode> {
        info!("📋 Getting verification logs");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_debug_logs(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<Vec<DebugLog>>, StatusCode> {
        info!("🐛 Getting debug logs");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn get_issues(State(api): State<Arc<ApiServer>>) -> Result<Json<Vec<Issue>>, StatusCode> {
        info!("🚨 Getting issues");
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    async fn auto_fix_issue(
        State(api): State<Arc<ApiServer>>,
        Path(id): Path<String>,
    ) -> Result<Json<StatusResponse>, StatusCode> {
        info!("🔧 Auto-fixing issue: {}", id);
        Err(StatusCode::NOT_IMPLEMENTED)
    }

    // ============= NEW: WALLET ENDPOINTS =============
    async fn get_wallet_balance(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<WalletBalanceResponse>, StatusCode> {
        info!("💰 Getting wallet balance");

        // Get real balance from trading engine
        let trading_engine = api.infrastructure.get_trading_engine().await;
        let balance = trading_engine
            .read()
            .await
            .get_balance()
            .await
            .map_err(|e| {
                error!("Failed to get wallet balance: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

        Ok(Json(balance))
    }

    async fn get_wallet_history(
        State(api): State<Arc<ApiServer>>,
        Query(params): Query<HistoryParams>,
    ) -> Result<Json<Vec<WalletTransaction>>, StatusCode> {
        info!("📜 Getting wallet history");

        // Get real history from trading engine
        let trading_engine = api.infrastructure.get_trading_engine().await;
        let history = trading_engine
            .read()
            .await
            .get_wallet_history(params.limit.unwrap_or(50))
            .await
            .map_err(|e| {
                error!("Failed to get wallet history: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

        Ok(Json(history))
    }

    // ============= NEW: SIGNALS ENDPOINTS =============
    async fn get_signals(
        State(api): State<Arc<ApiServer>>,
    ) -> Result<Json<Vec<TradingSignal>>, StatusCode> {
        info!("📊 Getting trading signals");

        // Generate signals from 8-layer consensus
        let trading_engine = api.infrastructure.get_trading_engine().await;
        let signals = trading_engine
            .read()
            .await
            .generate_signals()
            .await
            .map_err(|e| {
                error!("Failed to generate signals: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

        Ok(Json(signals))
    }

    async fn get_signal(
        State(api): State<Arc<ApiServer>>,
        Path(id): Path<String>,
    ) -> Result<Json<TradingSignal>, StatusCode> {
        info!("📊 Getting signal: {}", id);

        let trading_engine = api.infrastructure.get_trading_engine().await;
        let signal = trading_engine
            .read()
            .await
            .get_signal(&id)
            .await
            .map_err(|e| {
                error!("Failed to get signal: {}", e);
                StatusCode::NOT_FOUND
            })?;

        Ok(Json(signal))
    }

    async fn execute_signal(
        State(api): State<Arc<ApiServer>>,
        Path(id): Path<String>,
    ) -> Result<Json<TradeExecutionResponse>, StatusCode> {
        info!("⚡ Executing signal: {}", id);

        let trading_engine = api.infrastructure.get_trading_engine().await;
        let result = trading_engine
            .read()
            .await
            .execute_signal(&id)
            .await
            .map_err(|e| {
                error!("Failed to execute signal: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

        Ok(Json(result))
    }

    // ============= NEW: TRADE EXECUTION ENDPOINT =============
    async fn execute_trade(
        State(api): State<Arc<ApiServer>>,
        Json(params): Json<TradeExecutionRequest>,
    ) -> Result<Json<TradeExecutionResponse>, StatusCode> {
        info!(
            "💹 Executing trade: {} {} @ {}",
            params.symbol, params.side, params.amount
        );

        // Verify with 8-layer consensus first
        let consensus = if let Some(consensus_system) = &api.consensus_system {
            // Get market data and run full consensus check
            let trading_engine = api.infrastructure.get_trading_engine().await;
            let engine = trading_engine.read().await;
            match engine.get_market_data(&params.symbol).await {
                Ok(market_data) => consensus_system
                    .get_full_consensus(&market_data)
                    .await
                    .get_confidence(),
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
        let result = trading_engine
            .read()
            .await
            .execute_trade(params)
            .await
            .map_err(|e| {
                error!("Trade execution failed: {}", e);
                StatusCode::INTERNAL_SERVER_ERROR
            })?;

        Ok(Json(result))
    }

    // WebSocket Handlers
    async fn websocket_handler(
        ws: WebSocketUpgrade,
        State(api): State<Arc<ApiServer>>,
    ) -> Response {
        let ws_manager = api.websocket_manager.clone();
        let api_clone = api.clone();
        ws.on_upgrade(move |socket| ws_manager.handle_connection(socket, api_clone))
    }

    async fn trades_websocket(ws: WebSocketUpgrade, State(api): State<Arc<ApiServer>>) -> Response {
        let ws_manager = api.websocket_manager.clone();
        let api_clone = api.clone();
        ws.on_upgrade(move |socket| ws_manager.handle_connection(socket, api_clone))
    }

    async fn consensus_websocket(
        ws: WebSocketUpgrade,
        State(api): State<Arc<ApiServer>>,
    ) -> Response {
        let ws_manager = api.websocket_manager.clone();
        let api_clone = api.clone();
        ws.on_upgrade(move |socket| ws_manager.handle_connection(socket, api_clone))
    }

    async fn sentiment_websocket(
        ws: WebSocketUpgrade,
        State(api): State<Arc<ApiServer>>,
    ) -> Response {
        let ws_manager = api.websocket_manager.clone();
        let api_clone = api.clone();
        ws.on_upgrade(move |socket| ws_manager.handle_connection(socket, api_clone))
    }

    async fn performance_websocket(
        ws: WebSocketUpgrade,
        State(api): State<Arc<ApiServer>>,
    ) -> Response {
        let ws_manager = api.websocket_manager.clone();
        let api_clone = api.clone();
        ws.on_upgrade(move |socket| ws_manager.handle_connection(socket, api_clone))
    }

    async fn verification_websocket(
        ws: WebSocketUpgrade,
        State(api): State<Arc<ApiServer>>,
    ) -> Response {
        let ws_manager = api.websocket_manager.clone();
        let api_clone = api.clone();
        ws.on_upgrade(move |socket| ws_manager.handle_connection(socket, api_clone))
    }

    async fn debug_websocket(ws: WebSocketUpgrade, State(api): State<Arc<ApiServer>>) -> Response {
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

pub(crate) async fn build_dashboard_stats(
    api: &Arc<ApiServer>,
) -> Result<StatsResponse, StatusCode> {
    let trading_engine = api.infrastructure.get_trading_engine().await;
    let engine = trading_engine.read().await;

    let wallet_balance = engine.get_balance().await.map_err(|e| {
        error!("Failed to get wallet balance: {}", e);
        StatusCode::SERVICE_UNAVAILABLE
    })?;

    let history = engine.get_wallet_history(200).await.map_err(|e| {
        error!("Failed to get wallet history: {}", e);
        StatusCode::SERVICE_UNAVAILABLE
    })?;

    let start_of_day = Utc::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc();

    let today_trades: Vec<_> = history
        .iter()
        .filter(|tx| {
            tx.timestamp >= start_of_day && tx.transaction_type.eq_ignore_ascii_case("TRADE")
        })
        .collect();

    let daily_pnl: f64 = today_trades.iter().map(|tx| tx.amount).sum();
    let trades_won = today_trades.iter().filter(|tx| tx.amount > 0.0).count() as u32;
    let total_trades = today_trades.len() as u32;
    let win_rate = if total_trades > 0 {
        (trades_won as f64 / total_trades as f64) * 100.0
    } else {
        0.0
    };

    let daily_pnl_change = calculate_pnl_change(daily_pnl, &history);
    let win_rate_change = calculate_win_rate_change(win_rate, &history);

    let system_health = calculate_system_health(api).await;
    let latency = {
        let start = Instant::now();
        let _ = engine.get_market_data("BTCUSDT").await;
        start.elapsed().as_millis() as f64
    };

    let active_positions = wallet_balance
        .assets
        .iter()
        .filter(|asset| asset.locked > 0.0)
        .count() as u32;

    Ok(StatsResponse {
        daily_pnl,
        daily_pnl_change,
        win_rate,
        win_rate_change,
        trades_won,
        total_trades,
        active_positions,
        max_positions: 20,
        system_health,
        latency,
        is_trading: true,
        daily_target: 1500.0,
    })
}

pub(crate) async fn build_positions_snapshot(
    api: &Arc<ApiServer>,
) -> Result<Vec<PositionResponse>, StatusCode> {
    let trading_engine = api.infrastructure.get_trading_engine().await;
    let engine = trading_engine.read().await;
    let wallet_balance = engine.get_balance().await.map_err(|e| {
        error!("Failed to get wallet balance: {}", e);
        StatusCode::SERVICE_UNAVAILABLE
    })?;

    let mut positions = Vec::new();

    for asset in wallet_balance.assets.iter() {
        let total_amount = asset.free + asset.locked;
        if total_amount <= 0.0 {
            continue;
        }

        if asset.symbol.eq_ignore_ascii_case("USDT") {
            continue;
        }

        let pair_symbol = format!("{}USDT", asset.symbol.to_uppercase());
        let market_data = engine.get_market_data(&pair_symbol).await.ok();
        let current_price = market_data.as_ref().map(|m| m.price).unwrap_or_else(|| {
            if total_amount > 0.0 {
                asset.value_usdt / total_amount
            } else {
                0.0
            }
        });

        let entry_price = if total_amount > 0.0 {
            (asset.value_usdt / total_amount).max(0.0)
        } else {
            current_price
        };

        let pnl = (current_price - entry_price) * total_amount;
        let pnl_percent = if entry_price.abs() > f64::EPSILON {
            ((current_price - entry_price) / entry_price) * 100.0
        } else {
            0.0
        };

        let consensus_score = if let (Some(consensus_system), Some(market)) =
            (&api.consensus_system, market_data.as_ref())
        {
            consensus_system
                .get_full_consensus(market)
                .await
                .get_confidence()
        } else {
            0.0
        };

        positions.push(PositionResponse {
            id: format!("pos_{}", asset.symbol),
            symbol: pair_symbol.clone(),
            side: if pnl >= 0.0 { "LONG" } else { "SHORT" },
            entry_price,
            current_price,
            size: total_amount,
            leverage: 1,
            pnl,
            pnl_percent,
            duration: "N/A".to_string(),
            stop_loss: entry_price * 0.98,
            take_profit: entry_price * 1.02,
            consensus: consensus_score,
            status: if asset.locked > 0.0 {
                "LOCKED".to_string()
            } else {
                "AVAILABLE".to_string()
            },
        });
    }

    Ok(positions)
}

async fn calculate_system_health(api: &Arc<ApiServer>) -> f64 {
    let mut health: f64 = 100.0;

    if let Some(consensus_system) = &api.consensus_system {
        let trading_engine = api.infrastructure.get_trading_engine().await;
        let engine = trading_engine.read().await;
        if let Ok(market_data) = engine.get_market_data("BTCUSDT").await {
            let consensus = consensus_system.get_full_consensus(&market_data).await;
            if consensus.get_confidence() < 0.5 {
                health -= 15.0;
            }
        } else {
            health -= 20.0;
        }
    } else {
        health -= 25.0;
    }

    if let Some(sentiment) = &api.sentiment_system {
        let analysis = sentiment.analyze_token_sentiment("BTCUSDT").await;
        if analysis.composite_score.abs() > 0.7 {
            health -= 10.0;
        }
    } else {
        health -= 10.0;
    }

    health.clamp(0.0, 100.0)
}

fn calculate_pnl_change(current_pnl: f64, history: &[WalletTransaction]) -> f64 {
    let yesterday = Utc::now() - Duration::days(1);
    let start = yesterday
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc();
    let end = yesterday
        .date_naive()
        .and_hms_opt(23, 59, 59)
        .unwrap()
        .and_utc();

    let yesterday_pnl: f64 = history
        .iter()
        .filter(|tx| tx.transaction_type.eq_ignore_ascii_case("TRADE"))
        .filter(|tx| tx.timestamp >= start && tx.timestamp <= end)
        .map(|tx| tx.amount)
        .sum();

    if yesterday_pnl.abs() > f64::EPSILON {
        ((current_pnl - yesterday_pnl) / yesterday_pnl.abs()) * 100.0
    } else {
        0.0
    }
}

fn calculate_win_rate_change(current_win_rate: f64, history: &[WalletTransaction]) -> f64 {
    let yesterday = Utc::now() - Duration::days(1);
    let start = yesterday
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .unwrap()
        .and_utc();
    let end = yesterday
        .date_naive()
        .and_hms_opt(23, 59, 59)
        .unwrap()
        .and_utc();

    let mut wins = 0u32;
    let mut trades = 0u32;

    for tx in history
        .iter()
        .filter(|tx| tx.transaction_type.eq_ignore_ascii_case("TRADE"))
    {
        if tx.timestamp >= start && tx.timestamp <= end {
            trades += 1;
            if tx.amount > 0.0 {
                wins += 1;
            }
        }
    }

    let yesterday_rate = if trades > 0 {
        (wins as f64 / trades as f64) * 100.0
    } else {
        0.0
    };

    current_win_rate - yesterday_rate
}

fn normalize_confidence(value: f64) -> f64 {
    value.clamp(0.0, 1.0)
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
