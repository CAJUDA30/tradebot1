use anyhow::Result;
use chrono::{DateTime, NaiveDateTime, Utc};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;
use uuid::Uuid;

use crate::ai::EnhancedEightLayerConsensus;
use crate::config::Config;
use crate::exchange::KuCoinClient;
use crate::sentiment::SocialSentimentSystem;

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
        let client = Arc::new(KuCoinClient::new(
            config.exchange.api_key.clone(),
            config.exchange.api_secret.clone(),
            config.exchange.api_passphrase.clone(),
            config.exchange.sandbox,
        ));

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
                    }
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

    /// Get market data (public accessor to client method)
    pub async fn get_market_data(&self, symbol: &str) -> Result<crate::exchange::MarketData> {
        self.client.get_market_data(symbol).await
    }

    // ============= NEW: WALLET METHODS =============

    pub async fn get_balance(&self) -> Result<crate::api::server::WalletBalanceResponse> {
        use crate::api::server::{AssetBalance, WalletBalanceResponse};

        info!("[{}] Getting wallet balance from KuCoin", self.id);

        // Get account balance from KuCoin
        let accounts = self.client.get_accounts().await?;

        let mut total_balance = 0.0;
        let mut available_balance = 0.0;
        let mut in_orders = 0.0;
        let mut assets = Vec::new();

        for account in accounts {
            let balance = account.balance;
            let available = account.available;
            let holds = account.holds;

            if balance > 0.0 {
                total_balance += balance;
                available_balance += available;
                in_orders += holds;

                assets.push(AssetBalance {
                    symbol: account.currency.clone(),
                    free: available,
                    locked: holds,
                    value_usdt: balance,
                });
            }
        }

        Ok(WalletBalanceResponse {
            address: "KuCoin Account".to_string(),
            total_balance,
            available_balance,
            in_orders,
            assets,
            total_value_usdt: total_balance,
        })
    }

    pub async fn get_wallet_history(
        &self,
        limit: usize,
    ) -> Result<Vec<crate::api::server::WalletTransaction>> {
        use crate::api::server::WalletTransaction;

        info!("[{}] Getting wallet history (limit: {})", self.id, limit);

        // Get account history from KuCoin
        let history = self.client.get_account_history(limit).await?;

        Ok(history
            .into_iter()
            .map(|h| WalletTransaction {
                id: h.id,
                timestamp: datetime_from_millis(h.created_at),
                transaction_type: h.biz_type,
                symbol: h.currency,
                amount: h.amount,
                balance_after: h.balance,
                status: "completed".to_string(),
            })
            .collect())
    }

    // ============= NEW: SIGNALS METHODS =============

    pub async fn generate_signals(&self) -> Result<Vec<crate::api::server::TradingSignal>> {
        use crate::api::server::TradingSignal;
        use chrono::Utc;

        info!("[{}] Generating trading signals", self.id);

        let consensus_guard = self.consensus.read().await;
        let consensus_system = consensus_guard
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Consensus system not initialized"))?;

        let symbols = vec!["BTCUSDT", "ETHUSDT", "BNBUSDT", "SOLUSDT", "XRPUSDT"];
        let mut signals = Vec::new();

        for symbol in symbols {
            // Get market data for the symbol
            match self.client.get_market_data(symbol).await {
                Ok(market_data) => {
                    // Analyze with 8-layer consensus
                    let decision = consensus_system.get_full_consensus(&market_data).await;

                    // Extract data from the enum variant
                    if let crate::ai::ConsensusDecision::Trade {
                        action,
                        confidence,
                        insights,
                        ..
                    } = decision
                    {
                        if confidence > 0.75 {
                            let (action_str, direction_multiplier) = match action {
                                crate::ai::Action::Long => ("LONG", 1.0),
                                crate::ai::Action::Short => ("SHORT", -1.0),
                                crate::ai::Action::Hold => continue, // Skip if hold
                            };

                            let current_price = market_data.price;
                            let target_price = current_price * (1.0 + direction_multiplier * 0.02); // 2% target
                            let stop_loss = current_price * (1.0 - direction_multiplier * 0.01); // 1% stop

                            signals.push(TradingSignal {
                                id: format!("sig_{}_{}", symbol, Utc::now().timestamp()),
                                symbol: symbol.to_string(),
                                action: action_str.to_string(),
                                confidence,
                                entry_price: current_price,
                                target_price,
                                stop_loss,
                                risk_reward: 2.0,
                                consensus: confidence,
                                reasoning: insights.clone(),
                                timestamp: Utc::now(),
                                status: "active".to_string(),
                            });
                        }
                    }
                }
                Err(e) => {
                    info!(
                        "[{}] Failed to get market data for {}: {}",
                        self.id, symbol, e
                    );
                }
            }
        }

        Ok(signals)
    }

    pub async fn get_signal(&self, id: &str) -> Result<crate::api::server::TradingSignal> {
        Err(anyhow::anyhow!("Signal {} not found", id))
    }

    pub async fn execute_signal(
        &self,
        id: &str,
    ) -> Result<crate::api::server::TradeExecutionResponse> {
        use crate::api::server::TradeExecutionResponse;

        info!("[{}] Executing signal: {}", self.id, id);

        Ok(TradeExecutionResponse {
            success: false,
            message: "Signal execution not yet implemented".to_string(),
            trade_id: None,
            consensus_score: 0.0,
            reason: Some("Signal caching not implemented".to_string()),
        })
    }

    // ============= NEW: TRADE EXECUTION =============

    pub async fn execute_trade(
        &self,
        params: crate::api::server::TradeExecutionRequest,
    ) -> Result<crate::api::server::TradeExecutionResponse> {
        use crate::api::server::TradeExecutionResponse;

        info!(
            "[{}] Executing trade: {} {} @ {}",
            self.id, params.symbol, params.side, params.amount
        );

        // Create order request
        let order_request = crate::exchange::OrderRequest {
            symbol: params.symbol.clone(),
            side: if params.side == "LONG" {
                crate::exchange::OrderSide::Buy
            } else {
                crate::exchange::OrderSide::Sell
            },
            order_type: crate::exchange::OrderType::Limit,
            size: params.amount,
            price: params.entry_price,
            leverage: params.leverage,
            client_oid: Some(Uuid::new_v4().to_string()),
            remark: Some("trade-execution".to_string()),
        };

        let order_result = self.client.place_order(order_request).await?;

        Ok(TradeExecutionResponse {
            success: true,
            message: format!("Trade executed successfully"),
            trade_id: Some(order_result.id),
            consensus_score: 0.85,
            reason: None,
        })
    }
}

fn datetime_from_millis(millis: i64) -> DateTime<Utc> {
    let secs = millis / 1000;
    let nanos = ((millis % 1000) * 1_000_000) as u32;
    DateTime::<Utc>::from_utc(
        NaiveDateTime::from_timestamp_opt(secs, nanos)
            .unwrap_or_else(|| NaiveDateTime::from_timestamp(0, 0)),
        Utc,
    )
}
