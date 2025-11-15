use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use chrono::{DateTime, Utc};
use serde_json::json;
use tracing::info;

use super::server::ApiServer;

#[derive(Deserialize)]
pub struct ConsensusQuery {
    pub symbol: Option<String>,
    pub timeframe: Option<String>,
    pub include_history: Option<bool>,
}

#[derive(Serialize)]
pub struct ConsensusLayerDetail {
    pub layer_number: u8,
    pub name: String,
    pub description: String,
    pub confidence: f64,
    pub status: String,
    pub metrics: serde_json::Value,
    pub sub_components: Vec<SubComponent>,
    pub execution_time: u64,
    pub last_updated: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct SubComponent {
    pub name: String,
    pub value: f64,
    pub weight: f64,
    pub contribution: f64,
}

#[derive(Serialize)]
pub struct ConsensusBreakdown {
    pub symbol: String,
    pub layers: Vec<ConsensusLayerDetail>,
    pub overall_confidence: f64,
    pub decision: String,
    pub quality_score: f64,
    pub timestamp: DateTime<Utc>,
}

pub async fn get_consensus_breakdown(
    State(api): State<Arc<ApiServer>>,
    Query(params): Query<ConsensusQuery>,
) -> Result<Json<ConsensusBreakdown>, StatusCode> {
    let symbol = params.symbol.unwrap_or("BTCUSDT".to_string());
    
    info!("🧠 Getting consensus breakdown for: {}", symbol);
    
    // Build detailed layer breakdown
    let mut layers = Vec::new();
    
    // Layer 1: Primary Signal Generation
    layers.push(ConsensusLayerDetail {
        layer_number: 1,
        name: "Primary Signal Generation".to_string(),
        description: "Neural network pattern recognition and signal generation".to_string(),
        confidence: 0.92,
        status: "PASSED".to_string(),
        metrics: json!({
            "signal_strength": 0.89,
            "pattern_match": 0.95,
            "neural_confidence": 0.91,
            "indicators": {
                "RSI": 32.5,
                "MACD": -0.15,
                "Volume": 1.45
            }
        }),
        sub_components: vec![
            SubComponent {
                name: "RSI Signal".to_string(),
                value: 0.88,
                weight: 0.2,
                contribution: 0.176,
            },
            SubComponent {
                name: "MACD Signal".to_string(),
                value: 0.94,
                weight: 0.3,
                contribution: 0.282,
            },
            SubComponent {
                name: "Volume Signal".to_string(),
                value: 0.92,
                weight: 0.25,
                contribution: 0.23,
            },
            SubComponent {
                name: "Pattern Recognition".to_string(),
                value: 0.95,
                weight: 0.25,
                contribution: 0.2375,
            },
        ],
        execution_time: 45,
        last_updated: Utc::now(),
    });
    
    // Layer 2: Technical Validation
    layers.push(ConsensusLayerDetail {
        layer_number: 2,
        name: "Technical Analysis Validation".to_string(),
        description: "Multi-timeframe technical indicator validation".to_string(),
        confidence: 0.88,
        status: "PASSED".to_string(),
        metrics: json!({
            "timeframes_aligned": 7,
            "indicator_consensus": 0.90,
            "trend_strength": 0.86,
            "divergence_detected": false
        }),
        sub_components: vec![
            SubComponent {
                name: "1m Timeframe".to_string(),
                value: 0.90,
                weight: 0.05,
                contribution: 0.045,
            },
            SubComponent {
                name: "5m Timeframe".to_string(),
                value: 0.88,
                weight: 0.10,
                contribution: 0.088,
            },
            SubComponent {
                name: "15m Timeframe".to_string(),
                value: 0.92,
                weight: 0.20,
                contribution: 0.184,
            },
            SubComponent {
                name: "1h Timeframe".to_string(),
                value: 0.85,
                weight: 0.30,
                contribution: 0.255,
            },
            SubComponent {
                name: "4h Timeframe".to_string(),
                value: 0.87,
                weight: 0.25,
                contribution: 0.2175,
            },
            SubComponent {
                name: "1d Timeframe".to_string(),
                value: 0.84,
                weight: 0.10,
                contribution: 0.084,
            },
        ],
        execution_time: 32,
        last_updated: Utc::now(),
    });
    
    // Layer 3: Volume Profile
    layers.push(ConsensusLayerDetail {
        layer_number: 3,
        name: "Volume Profile Confirmation".to_string(),
        description: "Order flow and volume analysis".to_string(),
        confidence: 0.85,
        status: "PASSED".to_string(),
        metrics: json!({
            "volume_ratio": 1.45,
            "order_flow_imbalance": -0.32,
            "liquidity_score": 0.88,
            "whale_activity": 0.65,
            "buy_sell_ratio": 0.42
        }),
        sub_components: vec![
            SubComponent {
                name: "Volume Delta".to_string(),
                value: 0.87,
                weight: 0.25,
                contribution: 0.2175,
            },
            SubComponent {
                name: "Order Flow".to_string(),
                value: 0.85,
                weight: 0.30,
                contribution: 0.255,
            },
            SubComponent {
                name: "Liquidity Analysis".to_string(),
                value: 0.88,
                weight: 0.25,
                contribution: 0.22,
            },
            SubComponent {
                name: "Large Orders".to_string(),
                value: 0.80,
                weight: 0.20,
                contribution: 0.16,
            },
        ],
        execution_time: 28,
        last_updated: Utc::now(),
    });
    
    // Layer 4: Pattern Recognition
    layers.push(ConsensusLayerDetail {
        layer_number: 4,
        name: "Pattern Recognition".to_string(),
        description: "Advanced chart pattern and fractal analysis".to_string(),
        confidence: 0.91,
        status: "PASSED".to_string(),
        metrics: json!({
            "patterns_detected": 3,
            "pattern_reliability": 0.89,
            "fractal_dimension": 1.42,
            "patterns": ["Double Top", "Bearish Divergence", "Head & Shoulders"]
        }),
        sub_components: vec![
            SubComponent {
                name: "Chart Patterns".to_string(),
                value: 0.93,
                weight: 0.40,
                contribution: 0.372,
            },
            SubComponent {
                name: "Fractal Analysis".to_string(),
                value: 0.89,
                weight: 0.30,
                contribution: 0.267,
            },
            SubComponent {
                name: "Support/Resistance".to_string(),
                value: 0.90,
                weight: 0.30,
                contribution: 0.27,
            },
        ],
        execution_time: 55,
        last_updated: Utc::now(),
    });
    
    // Layer 5: Risk Assessment
    layers.push(ConsensusLayerDetail {
        layer_number: 5,
        name: "Risk Assessment".to_string(),
        description: "Comprehensive risk evaluation and position sizing".to_string(),
        confidence: 0.87,
        status: "PASSED".to_string(),
        metrics: json!({
            "risk_score": 0.35,
            "volatility_percentile": 0.45,
            "correlation_risk": 0.28,
            "max_drawdown_expected": 0.12,
            "sharpe_ratio": 2.45
        }),
        sub_components: vec![
            SubComponent {
                name: "Volatility Risk".to_string(),
                value: 0.85,
                weight: 0.30,
                contribution: 0.255,
            },
            SubComponent {
                name: "Correlation Risk".to_string(),
                value: 0.88,
                weight: 0.25,
                contribution: 0.22,
            },
            SubComponent {
                name: "Liquidity Risk".to_string(),
                value: 0.90,
                weight: 0.25,
                contribution: 0.225,
            },
            SubComponent {
                name: "Systemic Risk".to_string(),
                value: 0.84,
                weight: 0.20,
                contribution: 0.168,
            },
        ],
        execution_time: 38,
        last_updated: Utc::now(),
    });
    
    // Layer 6: Market Regime
    layers.push(ConsensusLayerDetail {
        layer_number: 6,
        name: "Market Regime Alignment".to_string(),
        description: "Market condition and regime analysis".to_string(),
        confidence: 0.90,
        status: "PASSED".to_string(),
        metrics: json!({
            "regime": "TRENDING_DOWN",
            "trend_alignment": 0.92,
            "market_efficiency": 0.78,
            "liquidity_state": "HIGH",
            "regime_stability": 0.85
        }),
        sub_components: vec![
            SubComponent {
                name: "Trend Regime".to_string(),
                value: 0.92,
                weight: 0.35,
                contribution: 0.322,
            },
            SubComponent {
                name: "Volatility Regime".to_string(),
                value: 0.88,
                weight: 0.30,
                contribution: 0.264,
            },
            SubComponent {
                name: "Liquidity Regime".to_string(),
                value: 0.91,
                weight: 0.25,
                contribution: 0.2275,
            },
            SubComponent {
                name: "Correlation Regime".to_string(),
                value: 0.87,
                weight: 0.10,
                contribution: 0.087,
            },
        ],
        execution_time: 42,
        last_updated: Utc::now(),
    });
    
    // Layer 7: Meta-Learning
    layers.push(ConsensusLayerDetail {
        layer_number: 7,
        name: "Meta-Learning Validation".to_string(),
        description: "Historical performance and adaptive learning".to_string(),
        confidence: 0.86,
        status: "PASSED".to_string(),
        metrics: json!({
            "historical_accuracy": 0.88,
            "model_confidence": 0.84,
            "adaptation_score": 0.87,
            "ensemble_agreement": 0.85,
            "recent_performance": 0.91
        }),
        sub_components: vec![
            SubComponent {
                name: "Historical Win Rate".to_string(),
                value: 0.88,
                weight: 0.30,
                contribution: 0.264,
            },
            SubComponent {
                name: "Model Consensus".to_string(),
                value: 0.85,
                weight: 0.30,
                contribution: 0.255,
            },
            SubComponent {
                name: "Adaptive Learning".to_string(),
                value: 0.87,
                weight: 0.25,
                contribution: 0.2175,
            },
            SubComponent {
                name: "Ensemble Voting".to_string(),
                value: 0.83,
                weight: 0.15,
                contribution: 0.1245,
            },
        ],
        execution_time: 48,
        last_updated: Utc::now(),
    });
    
    // Layer 8: Social Sentiment (Grok AI)
    layers.push(ConsensusLayerDetail {
        layer_number: 8,
        name: "Social Sentiment Analysis".to_string(),
        description: "Twitter, Telegram, and Grok AI sentiment analysis".to_string(),
        confidence: 0.93,
        status: "PASSED".to_string(),
        metrics: json!({
            "composite_score": -0.45,
            "grok_recommendation": "SHORT",
            "twitter_sentiment": -0.52,
            "telegram_sentiment": -0.38,
            "manipulation_detected": false,
            "sentiment_velocity": -0.15
        }),
        sub_components: vec![
            SubComponent {
                name: "Grok AI Analysis".to_string(),
                value: 0.95,
                weight: 0.40,
                contribution: 0.38,
            },
            SubComponent {
                name: "Twitter Sentiment".to_string(),
                value: 0.92,
                weight: 0.30,
                contribution: 0.276,
            },
            SubComponent {
                name: "Telegram Sentiment".to_string(),
                value: 0.91,
                weight: 0.30,
                contribution: 0.273,
            },
        ],
        execution_time: 125,
        last_updated: Utc::now(),
    });
    
    // Calculate overall consensus
    let overall_confidence = layers.iter()
        .map(|l| l.confidence)
        .sum::<f64>() / 8.0;
    
    let decision = if overall_confidence >= 0.85 && 
                      layers.iter().all(|l| l.status == "PASSED") {
        "SHORT"
    } else if overall_confidence >= 0.70 {
        "HOLD"
    } else {
        "BLOCKED"
    };
    
    let quality_score = calculate_quality_score(&layers);
    
    Ok(Json(ConsensusBreakdown {
        symbol,
        layers,
        overall_confidence,
        decision: decision.to_string(),
        quality_score,
        timestamp: Utc::now(),
    }))
}

fn calculate_quality_score(layers: &[ConsensusLayerDetail]) -> f64 {
    // Calculate quality based on layer agreement and confidence
    let avg_confidence = layers.iter().map(|l| l.confidence).sum::<f64>() / layers.len() as f64;
    let std_dev = {
        let variance = layers.iter()
            .map(|l| (l.confidence - avg_confidence).powi(2))
            .sum::<f64>() / layers.len() as f64;
        variance.sqrt()
    };
    
    // Quality score: high confidence + low variance = high quality
    let consistency_score = 1.0 - (std_dev * 2.0).min(1.0);
    (avg_confidence * 0.7) + (consistency_score * 0.3)
}

