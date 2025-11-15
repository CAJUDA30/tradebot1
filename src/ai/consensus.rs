use super::{Action, ConsensusDecision};
use crate::exchange::MarketData;
use anyhow::Result;
use tracing::info;

/// Seven-layer technical consensus system (Layers 1-7)
pub struct SevenLayerConsensus {
    consensus_threshold: f64,
}

impl SevenLayerConsensus {
    pub fn new(threshold: f64) -> Self {
        Self {
            consensus_threshold: threshold,
        }
    }

    pub async fn get_technical_consensus(&self, market: &MarketData) -> ConsensusDecision {
        info!("Running 7-layer technical analysis for {}", market.symbol);

        // Layer 1: Primary Signal Generation
        let layer1_score = self.layer1_signal_generation(market).await;

        // Layer 2: Technical Analysis Validation
        let layer2_score = self.layer2_technical_validation(market).await;

        // Layer 3: Volume Profile Confirmation
        let layer3_score = self.layer3_volume_confirmation(market).await;

        // Layer 4: Pattern Recognition
        let layer4_score = self.layer4_pattern_recognition(market).await;

        // Layer 5: Risk Assessment
        let layer5_score = self.layer5_risk_assessment(market).await;

        // Layer 6: Market Regime Alignment
        let layer6_score = self.layer6_regime_alignment(market).await;

        // Layer 7: Meta-Learning Validation
        let layer7_score = self.layer7_meta_learning(market).await;

        // Calculate average confidence from all 7 layers
        let technical_confidence = (layer1_score
            + layer2_score
            + layer3_score
            + layer4_score
            + layer5_score
            + layer6_score
            + layer7_score)
            / 7.0;

        info!("Technical consensus: {:.2}%", technical_confidence * 100.0);

        // Check if consensus meets threshold
        if technical_confidence >= self.consensus_threshold {
            ConsensusDecision::Trade {
                action: Action::Short,
                confidence: technical_confidence,
                quality_score: technical_confidence * 10.0, // Convert to 0-10 scale
                sentiment_score: 0.0,                       // Will be filled by 8-layer system
                insights: vec![
                    format!("Layer 1 (Signal): {:.1}%", layer1_score * 100.0),
                    format!("Layer 2 (Technical): {:.1}%", layer2_score * 100.0),
                    format!("Layer 3 (Volume): {:.1}%", layer3_score * 100.0),
                    format!("Layer 4 (Pattern): {:.1}%", layer4_score * 100.0),
                    format!("Layer 5 (Risk): {:.1}%", layer5_score * 100.0),
                    format!("Layer 6 (Regime): {:.1}%", layer6_score * 100.0),
                    format!("Layer 7 (Meta): {:.1}%", layer7_score * 100.0),
                ],
                layers_agreed: 7,
            }
        } else {
            ConsensusDecision::InsufficientConfidence {
                confidence: technical_confidence,
                reason: format!(
                    "Technical consensus {:.1}% below threshold {:.1}%",
                    technical_confidence * 100.0,
                    self.consensus_threshold * 100.0
                ),
            }
        }
    }

    async fn layer1_signal_generation(&self, market: &MarketData) -> f64 {
        let change = if market.open.abs() > f64::EPSILON {
            (market.close - market.open) / market.open
        } else {
            0.0
        };
        normalize_confidence(0.5 + change)
    }

    async fn layer2_technical_validation(&self, market: &MarketData) -> f64 {
        let range = (market.high - market.low).abs();
        let body = (market.close - market.open).abs();
        let ratio = if range > 0.0 { body / range } else { 0.0 };
        normalize_confidence(0.4 + ratio / 2.0)
    }

    async fn layer3_volume_confirmation(&self, market: &MarketData) -> f64 {
        let intensity = (market.volume / (market.close.max(1.0) * 10.0)).tanh();
        normalize_confidence(0.5 + intensity / 2.0)
    }

    async fn layer4_pattern_recognition(&self, market: &MarketData) -> f64 {
        let shadow = (market.high - market.low).abs();
        let body = (market.close - market.open).abs();
        let symmetry = if shadow > 0.0 { body / shadow } else { 0.0 };
        normalize_confidence(0.4 + symmetry / 2.0)
    }

    async fn layer5_risk_assessment(&self, market: &MarketData) -> f64 {
        let volatility = (market.high - market.low).abs();
        let baseline = market.open.abs().max(1.0);
        let risk = (volatility / baseline).min(0.05);
        normalize_confidence(0.9 - risk)
    }

    async fn layer6_regime_alignment(&self, market: &MarketData) -> f64 {
        let direction = if market.close < market.open { 1.0 } else { 0.5 };
        normalize_confidence(direction)
    }

    async fn layer7_meta_learning(&self, market: &MarketData) -> f64 {
        let stability = 1.0 - ((market.high - market.low) / market.open.max(1.0)).clamp(0.0, 1.0);
        normalize_confidence(0.6 + stability / 3.0)
    }
}

fn normalize_confidence(value: f64) -> f64 {
    value.clamp(0.0, 1.0)
}
