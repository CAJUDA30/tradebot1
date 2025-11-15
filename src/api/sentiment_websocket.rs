use axum::extract::ws::{WebSocket, Message};
use futures::{sink::SinkExt, stream::StreamExt};
use std::sync::Arc;
use tokio::time::Duration;
use serde::{Deserialize, Serialize};
use serde_json::json;
use chrono::Utc;
use tracing::{info, error};

use super::server::ApiServer;

#[derive(Deserialize)]
struct SentimentRequest {
    symbol: String,
}

pub async fn handle_sentiment_stream(
    socket: WebSocket,
    api: Arc<ApiServer>,
) {
    info!("🔌 Sentiment WebSocket stream connected");
    
    let (mut sender, mut receiver) = socket.split();
    
    // Send sentiment updates every 30 seconds
    let mut interval = tokio::time::interval(Duration::from_secs(30));
    
    loop {
        tokio::select! {
            _ = interval.tick() => {
                // Get trending symbols for sentiment analysis
                let trending_symbols = vec!["BTCUSDT", "ETHUSDT", "BNBUSDT", "SOLUSDT", "XRPUSDT"];
                
                for symbol in trending_symbols.iter().take(5) {
                    // Get real sentiment analysis
                    let sentiment_system = match api.sentiment_system.as_ref() {
                        Some(sys) => sys,
                        None => {
                            error!("Sentiment system not available");
                            return;
                        }
                    };
                    let sentiment = sentiment_system
                        .analyze_token_sentiment(symbol).await;
                    
                    let message = json!({
                        "type": "sentiment_update",
                        "symbol": symbol,
                        "data": {
                            "composite_score": sentiment.composite_score,
                            "grok": {
                                "recommendation": format!("{:?}", sentiment.grok_analysis.trading_recommendation),
                                "confidence": sentiment.grok_analysis.confidence,
                                "insights": sentiment.grok_analysis.key_insights,
                                "manipulation_detected": sentiment.grok_analysis.manipulation_detected,
                            },
                            "twitter": {
                                "score": sentiment.twitter_metrics.sentiment_score,
                                "velocity": sentiment.twitter_metrics.velocity,
                                "mentions": sentiment.twitter_metrics.total_tweets,
                                "influencer_sentiment": sentiment.twitter_metrics.influencer_sentiment,
                            },
                            "telegram": {
                                "score": sentiment.telegram_metrics.sentiment_score,
                                "activity": sentiment.telegram_metrics.activity_rate,
                                "groups": sentiment.telegram_metrics.group_count,
                            },
                            "timestamp": Utc::now().to_rfc3339(),
                        }
                    }).to_string();
                    
                    if sender.send(Message::Text(message)).await.is_err() {
                        info!("🔌 Sentiment WebSocket client disconnected");
                        return;
                    }
                }
            }
            
            Some(Ok(msg)) = receiver.next() => {
                match msg {
                    Message::Text(text) => {
                        // Handle client requests for specific symbols
                        if let Ok(request) = serde_json::from_str::<SentimentRequest>(&text) {
                            info!("📊 Sentiment request for: {}", request.symbol);
                            
                            let sentiment_system = match api.sentiment_system.as_ref() {
                                Some(sys) => sys,
                                None => {
                                    error!("Sentiment system not available");
                                    continue;
                                }
                            };
                            let sentiment = sentiment_system
                                .analyze_token_sentiment(&request.symbol).await;
                            
                            let response = json!({
                                "type": "sentiment_response",
                                "symbol": request.symbol,
                                "data": {
                                    "composite_score": sentiment.composite_score,
                                    "confidence": sentiment.confidence,
                                    "grok_analysis": {
                                        "recommendation": format!("{:?}", sentiment.grok_analysis.trading_recommendation),
                                        "confidence": sentiment.grok_analysis.confidence,
                                        "key_insights": sentiment.grok_analysis.key_insights,
                                        "manipulation_detected": sentiment.grok_analysis.manipulation_detected,
                                    },
                                    "twitter_metrics": {
                                        "sentiment_score": sentiment.twitter_metrics.sentiment_score,
                                        "velocity": sentiment.twitter_metrics.velocity,
                                        "total_mentions": sentiment.twitter_metrics.total_tweets,
                                        "influencer_sentiment": sentiment.twitter_metrics.influencer_sentiment,
                                    },
                                    "telegram_metrics": {
                                        "sentiment_score": sentiment.telegram_metrics.sentiment_score,
                                        "activity_rate": sentiment.telegram_metrics.activity_rate,
                                        "group_count": sentiment.telegram_metrics.group_count,
                                    },
                                    "timestamp": sentiment.timestamp.to_rfc3339(),
                                }
                            }).to_string();
                            
                            if sender.send(Message::Text(response)).await.is_err() {
                                info!("🔌 Sentiment WebSocket client disconnected");
                                break;
                            }
                        } else if text == "ping" {
                            // Handle ping
                            if sender.send(Message::Text("pong".to_string())).await.is_err() {
                                break;
                            }
                        }
                    }
                    Message::Close(_) => {
                        info!("🔌 Sentiment WebSocket client disconnected");
                        break;
                    }
                    _ => {}
                }
            }
        }
    }
}

#[derive(Serialize)]
pub struct SentimentUpdate {
    pub symbol: String,
    pub composite_score: f64,
    pub grok_recommendation: String,
    pub twitter_sentiment: f64,
    pub telegram_sentiment: f64,
    pub manipulation_detected: bool,
    pub timestamp: String,
}

#[derive(Serialize)]
pub struct SentimentAlert {
    pub level: String,
    pub symbol: String,
    pub message: String,
    pub sentiment_score: f64,
    pub timestamp: String,
}

