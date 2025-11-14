use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing::{info, warn};

mod consensus;
mod enhanced_consensus;
mod models;
mod quality_scorer;

pub use consensus::SevenLayerConsensus;
pub use enhanced_consensus::EnhancedEightLayerConsensus;
pub use quality_scorer::QualityScorer;

use crate::exchange::MarketData;
use crate::sentiment::SentimentAnalysis;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConsensusDecision {
    Trade {
        action: Action,
        confidence: f64,
        quality_score: f64,
        sentiment_score: f64,
        insights: Vec<String>,
        layers_agreed: usize,
    },
    NoTrade {
        reason: String,
    },
    Blocked {
        reason: String,
        technical_score: f64,
        sentiment_score: f64,
    },
    InsufficientConfidence {
        confidence: f64,
        reason: String,
    },
    ConditionalTrade {
        action: Action,
        confidence: f64,
        conditions: Vec<String>,
        quality_score: f64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Action {
    Short,
    Long,
    Hold,
}

impl ConsensusDecision {
    pub fn should_trade(&self) -> bool {
        matches!(self, ConsensusDecision::Trade { .. })
    }
    
    pub fn get_confidence(&self) -> f64 {
        match self {
            ConsensusDecision::Trade { confidence, .. } => *confidence,
            ConsensusDecision::ConditionalTrade { confidence, .. } => *confidence,
            _ => 0.0,
        }
    }
}

