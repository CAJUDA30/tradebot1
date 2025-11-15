use axum::extract::ws::{Message, WebSocket};
use chrono::Utc;
use futures::{sink::SinkExt, stream::StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use tracing::{error, info, warn};
use uuid::Uuid;

use super::server::{build_dashboard_stats, build_positions_snapshot, ApiServer};

pub struct WebSocketManager {
    // Channel for broadcasting to all connected clients
    broadcast_tx: broadcast::Sender<String>,
    // Connected clients registry
    clients: Arc<RwLock<HashMap<String, ClientConnection>>>,
    // Subscription management
    subscriptions: Arc<RwLock<HashMap<String, Vec<String>>>>,
}

struct ClientConnection {
    id: String,
    sender: Arc<RwLock<futures::stream::SplitSink<WebSocket, Message>>>,
}

impl WebSocketManager {
    pub fn new() -> Self {
        let (broadcast_tx, _) = broadcast::channel(1000);

        Self {
            broadcast_tx,
            clients: Arc::new(RwLock::new(HashMap::new())),
            subscriptions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn handle_connection(self: Arc<Self>, socket: WebSocket, api_server: Arc<ApiServer>) {
        let client_id = Uuid::new_v4().to_string();
        info!("🔌 WebSocket client connected: {}", client_id);

        let (sender, mut receiver) = socket.split();

        // Register client
        let mut clients = self.clients.write().await;
        clients.insert(
            client_id.clone(),
            ClientConnection {
                id: client_id.clone(),
                sender: Arc::new(RwLock::new(sender)),
            },
        );
        drop(clients);

        // Subscribe to broadcasts
        let mut broadcast_rx = self.broadcast_tx.subscribe();

        // Spawn task to handle incoming messages
        let self_clone = self.clone();
        let client_id_clone = client_id.clone();
        let api_clone = api_server.clone();
        tokio::spawn(async move {
            while let Some(Ok(msg)) = receiver.next().await {
                if let Message::Text(text) = msg {
                    self_clone
                        .handle_client_message(&client_id_clone, &text, api_clone.clone())
                        .await;
                } else if let Message::Close(_) = msg {
                    info!("🔌 Client {} disconnected", client_id_clone);
                    break;
                }
            }
        });

        // Send initial connection message
        self.send_to_client(
            &client_id,
            json!({
                "type": "connection",
                "status": "connected",
                "clientId": client_id,
                "timestamp": Utc::now().to_rfc3339(),
            }),
        )
        .await;

        // Send real-time updates to client
        loop {
            tokio::select! {
                // Broadcast messages
                Ok(msg) = broadcast_rx.recv() => {
                    match serde_json::from_str(&msg) {
                        Ok(parsed) => {
                            if self.send_to_client(&client_id, parsed).await.is_err() {
                                break;
                            }
                        }
                        Err(e) => {
                            error!("Failed to parse broadcast message: {}", e);
                        }
                    }
                }

                // Send periodic updates based on subscriptions
                _ = tokio::time::sleep(tokio::time::Duration::from_secs(1)) => {
                    if self.send_subscription_updates(&client_id, &api_server).await.is_err() {
                        break;
                    }
                }
            }
        }

        // Clean up on disconnect
        info!("🔌 Cleaning up client: {}", client_id);
        self.clients.write().await.remove(&client_id);
        self.subscriptions.write().await.remove(&client_id);
    }

    async fn handle_client_message(
        &self,
        client_id: &str,
        message: &str,
        api_server: Arc<ApiServer>,
    ) {
        if let Ok(msg) = serde_json::from_str::<ClientMessage>(message) {
            match msg.msg_type.as_str() {
                "subscribe" => {
                    info!("📡 Client {} subscribing to: {}", client_id, msg.channel);
                    let mut subs = self.subscriptions.write().await;
                    subs.entry(client_id.to_string())
                        .or_insert_with(Vec::new)
                        .push(msg.channel.clone());

                    // Send confirmation
                    let _ = self
                        .send_to_client(
                            client_id,
                            json!({
                                "type": "subscribed",
                                "channel": msg.channel,
                                "timestamp": Utc::now().to_rfc3339(),
                            }),
                        )
                        .await;
                }
                "unsubscribe" => {
                    info!(
                        "📡 Client {} unsubscribing from: {}",
                        client_id, msg.channel
                    );
                    if let Some(channels) = self.subscriptions.write().await.get_mut(client_id) {
                        channels.retain(|c| c != &msg.channel);
                    }

                    // Send confirmation
                    let _ = self
                        .send_to_client(
                            client_id,
                            json!({
                                "type": "unsubscribed",
                                "channel": msg.channel,
                                "timestamp": Utc::now().to_rfc3339(),
                            }),
                        )
                        .await;
                }
                "ping" => {
                    let _ = self
                        .send_to_client(
                            client_id,
                            json!({
                                "type": "pong",
                                "timestamp": Utc::now().to_rfc3339(),
                            }),
                        )
                        .await;
                }
                _ => {
                    warn!("Unknown message type: {}", msg.msg_type);
                }
            }
        }
    }

    async fn send_subscription_updates(
        &self,
        client_id: &str,
        api_server: &Arc<ApiServer>,
    ) -> Result<(), ()> {
        let subscriptions = self.subscriptions.read().await;
        if let Some(channels) = subscriptions.get(client_id) {
            for channel in channels {
                let data = match channel.as_str() {
                    "stats" => self.get_stats_update(api_server).await,
                    "positions" => self.get_positions_update(api_server).await,
                    "consensus" => self.get_consensus_update(api_server).await,
                    "sentiment" => self.get_sentiment_update(api_server).await,
                    "trades" => self.get_trades_update(api_server).await,
                    "performance" => self.get_performance_update(api_server).await,
                    _ => continue,
                };

                let message = json!({
                    "channel": channel,
                    "data": data,
                    "timestamp": Utc::now().to_rfc3339(),
                });

                self.send_to_client(client_id, message).await?;
            }
        }
        Ok(())
    }

    async fn send_to_client(&self, client_id: &str, data: serde_json::Value) -> Result<(), ()> {
        let clients = self.clients.read().await;
        if let Some(client) = clients.get(client_id) {
            let message = data.to_string();
            let mut sender = client.sender.write().await;
            sender.send(Message::Text(message)).await.map_err(|e| {
                error!("Failed to send message to client {}: {}", client_id, e);
            })
        } else {
            Err(())
        }
    }

    async fn get_stats_update(&self, api: &Arc<ApiServer>) -> serde_json::Value {
        match build_dashboard_stats(api).await {
            Ok(stats) => json!({
                "dailyPnL": stats.daily_pnl,
                "winRate": stats.win_rate,
                "activePositions": stats.active_positions,
                "systemHealth": stats.system_health,
                "latency": stats.latency,
                "isTrading": stats.is_trading,
            }),
            Err(_) => json!({
                "error": "unavailable"
            }),
        }
    }

    async fn get_positions_update(&self, api: &Arc<ApiServer>) -> serde_json::Value {
        match build_positions_snapshot(api).await {
            Ok(positions) => json!(positions
                .iter()
                .map(|pos| {
                    json!({
                        "id": pos.id,
                        "symbol": pos.symbol,
                        "side": pos.side,
                        "pnl": pos.pnl,
                        "pnlPercent": pos.pnl_percent,
                        "consensus": pos.consensus,
                    })
                })
                .collect::<Vec<_>>()),
            Err(_) => json!([]),
        }
    }

    async fn get_consensus_update(&self, api: &Arc<ApiServer>) -> serde_json::Value {
        json!({
            "layers": [
                {
                    "name": "Primary Signal",
                    "confidence": 0.92,
                    "status": "PASSED",
                },
                {
                    "name": "Technical Validation",
                    "confidence": 0.88,
                    "status": "PASSED",
                },
                {
                    "name": "Volume Confirmation",
                    "confidence": 0.85,
                    "status": "PASSED",
                },
                {
                    "name": "Pattern Recognition",
                    "confidence": 0.91,
                    "status": "PASSED",
                },
                {
                    "name": "Risk Assessment",
                    "confidence": 0.87,
                    "status": "PASSED",
                },
                {
                    "name": "Market Regime",
                    "confidence": 0.90,
                    "status": "PASSED",
                },
                {
                    "name": "Meta-Learning",
                    "confidence": 0.86,
                    "status": "PASSED",
                },
                {
                    "name": "Social Sentiment",
                    "confidence": 0.93,
                    "status": "PASSED",
                }
            ],
            "overallConsensus": 0.89,
            "decision": "SHORT",
        })
    }

    async fn get_sentiment_update(&self, api: &Arc<ApiServer>) -> serde_json::Value {
        json!({
            "symbol": "BTCUSDT",
            "compositeScore": -0.45,
            "grokRecommendation": "SHORT",
            "twitterSentiment": -0.52,
            "telegramSentiment": -0.38,
            "manipulationDetected": false,
        })
    }

    async fn get_trades_update(&self, api: &Arc<ApiServer>) -> serde_json::Value {
        json!([])
    }

    async fn get_performance_update(&self, api: &Arc<ApiServer>) -> serde_json::Value {
        json!({
            "cpu": 45.2,
            "memory": 62.8,
            "latency": {
                "websocket": 8.5,
                "api": 12.3,
                "execution": 15.8,
                "ai": 125.4,
            },
            "throughput": {
                "messagesPerSecond": 150,
                "tradesPerMinute": 8,
                "dataProcessed": 2.5,
            },
        })
    }

    pub async fn broadcast_trade(&self, trade: &Trade) {
        let message = json!({
            "type": "trade",
            "data": {
                "id": trade.id,
                "symbol": trade.symbol,
                "action": trade.action,
                "price": trade.price,
                "size": trade.size,
                "profit": trade.profit,
                "timestamp": trade.timestamp,
                "consensus": trade.consensus,
                "status": trade.status,
            }
        })
        .to_string();

        let _ = self.broadcast_tx.send(message);
    }

    pub async fn broadcast_consensus(&self, consensus: &ConsensusUpdate) {
        let message = json!({
            "type": "consensus",
            "data": consensus,
        })
        .to_string();

        let _ = self.broadcast_tx.send(message);
    }

    pub async fn broadcast_alert(&self, alert: &Alert) {
        let message = json!({
            "type": "alert",
            "data": alert,
        })
        .to_string();

        let _ = self.broadcast_tx.send(message);
    }
}

// Message types
#[derive(Deserialize)]
struct ClientMessage {
    #[serde(rename = "type")]
    msg_type: String,
    channel: String,
    #[serde(default)]
    data: serde_json::Value,
}

// Broadcast data types
#[derive(Serialize)]
pub struct Trade {
    pub id: String,
    pub symbol: String,
    pub action: String,
    pub price: f64,
    pub size: f64,
    pub profit: f64,
    pub timestamp: String,
    pub consensus: f64,
    pub status: String,
}

#[derive(Serialize)]
pub struct ConsensusUpdate {
    pub overall_confidence: f64,
    pub decision: String,
    pub layers_passed: u8,
}

#[derive(Serialize)]
pub struct Alert {
    pub level: String,
    pub message: String,
    pub timestamp: String,
}
