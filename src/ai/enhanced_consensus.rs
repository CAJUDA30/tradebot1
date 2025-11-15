use anyhow::Result;
use std::sync::Arc;
use tracing::{info, warn};

use super::{Action, ConsensusDecision, QualityScorer, SevenLayerConsensus};
use crate::exchange::MarketData;
use crate::sentiment::{SentimentAnalysis, SocialSentimentSystem, TradingRecommendation};

/// Enhanced 8-layer consensus system that combines technical analysis with social sentiment
pub struct EnhancedEightLayerConsensus {
    // Original 7 technical layers
    technical_consensus: Arc<SevenLayerConsensus>,

    // 8th layer - Social Sentiment
    sentiment_system: Arc<SocialSentimentSystem>,

    // Configuration
    consensus_threshold: f64, // 0.85
    sentiment_weight: f64,    // 0.2 (20% of decision)
    quality_scorer: Arc<QualityScorer>,
}

impl EnhancedEightLayerConsensus {
    pub fn new(
        consensus_threshold: f64,
        sentiment_weight: f64,
        sentiment_system: Arc<SocialSentimentSystem>,
    ) -> Self {
        Self {
            technical_consensus: Arc::new(SevenLayerConsensus::new(consensus_threshold)),
            sentiment_system,
            consensus_threshold,
            sentiment_weight,
            quality_scorer: Arc::new(QualityScorer::new()),
        }
    }

    pub async fn get_full_consensus(&self, market: &MarketData) -> ConsensusDecision {
        info!(
            "🔍 Starting 8-layer consensus analysis for {}",
            market.symbol
        );

        // Layer 1-7: Technical Analysis
        let technical_consensus = self
            .technical_consensus
            .get_technical_consensus(market)
            .await;

        // Only proceed if technical analysis suggests shorting
        if !matches!(
            technical_consensus,
            ConsensusDecision::Trade {
                action: Action::Short,
                ..
            }
        ) {
            info!("❌ Technical consensus does not support shorting");
            return ConsensusDecision::NoTrade {
                reason: "Technical consensus does not support shorting".to_string(),
            };
        }

        let technical_confidence = technical_consensus.get_confidence();
        info!(
            "✅ Technical analysis passed: {:.1}%",
            technical_confidence * 100.0
        );

        // Layer 8: Social Sentiment Analysis
        info!(
            "🧠 Analyzing social sentiment (Layer 8) for {}...",
            market.symbol
        );

        let sentiment_analysis = self
            .sentiment_system
            .analyze_token_sentiment(&market.symbol)
            .await;

        // Log sentiment results
        info!(
            "📊 Sentiment analysis: Score={:.2}, Grok={:?}, Twitter={:.2}, Telegram={:.2}",
            sentiment_analysis.composite_score,
            sentiment_analysis.grok_analysis.trading_recommendation,
            sentiment_analysis.twitter_metrics.sentiment_score,
            sentiment_analysis.telegram_metrics.sentiment_score
        );

        // Combine all 8 layers
        self.combine_eight_layer_consensus(technical_consensus, sentiment_analysis)
    }

    fn combine_eight_layer_consensus(
        &self,
        technical: ConsensusDecision,
        sentiment: SentimentAnalysis,
    ) -> ConsensusDecision {
        let technical_confidence = technical.get_confidence();

        // Calculate combined confidence
        let technical_weight = 1.0 - self.sentiment_weight;
        let combined_confidence =
            technical_confidence * technical_weight + sentiment.confidence * self.sentiment_weight;

        // Check if sentiment blocks the trade
        if sentiment.grok_analysis.trading_recommendation == TradingRecommendation::Avoid {
            warn!("🚫 Sentiment blocks trade: Grok recommends AVOID");
            return ConsensusDecision::Blocked {
                reason: format!(
                    "Social sentiment strongly opposes shorting (Grok: AVOID, Score: {:.2})",
                    sentiment.composite_score
                ),
                technical_score: technical_confidence,
                sentiment_score: sentiment.composite_score,
            };
        }

        // Check for positive sentiment (bad for shorting)
        if sentiment.composite_score > 0.3 {
            warn!(
                "🚫 Positive sentiment detected: {:.2}",
                sentiment.composite_score
            );
            return ConsensusDecision::Blocked {
                reason: format!(
                    "Positive social sentiment detected ({:.2}), shorting not recommended",
                    sentiment.composite_score
                ),
                technical_score: technical_confidence,
                sentiment_score: sentiment.composite_score,
            };
        }

        // Check for manipulation
        if sentiment.grok_analysis.manipulation_detected {
            warn!("⚠️  Market manipulation detected!");
            return ConsensusDecision::ConditionalTrade {
                action: Action::Short,
                confidence: combined_confidence * 0.8, // Reduce confidence
                conditions: vec![
                    "Market manipulation detected - reduce position size by 50%".to_string(),
                    "Use tighter stop loss (0.5% instead of 1%)".to_string(),
                    "Monitor closely for pump and dump".to_string(),
                ],
                quality_score: self.quality_scorer.calculate_score(&technical, &sentiment) * 0.9,
            };
        }

        // Check consensus threshold with all 8 layers
        if combined_confidence < self.consensus_threshold {
            info!(
                "❌ 8-layer consensus below threshold: {:.1}% < {:.1}%",
                combined_confidence * 100.0,
                self.consensus_threshold * 100.0
            );
            return ConsensusDecision::InsufficientConfidence {
                confidence: combined_confidence,
                reason: format!(
                    "8-layer consensus below threshold: {:.2}% < {:.2}%",
                    combined_confidence * 100.0,
                    self.consensus_threshold * 100.0
                ),
            };
        }

        // Strong alignment across all 8 layers - proceed with trade
        info!(
            "✅ All 8 layers aligned! Confidence: {:.1}%",
            combined_confidence * 100.0
        );

        let mut insights = if let ConsensusDecision::Trade { ref insights, .. } = technical {
            insights.clone()
        } else {
            vec![]
        };

        // Add sentiment insights
        insights.push(format!(
            "Layer 8 (Sentiment): {:.1}%",
            sentiment.confidence * 100.0
        ));
        insights.push(format!("Sentiment score: {:.2}", sentiment.composite_score));
        insights.push(format!(
            "Grok recommendation: {:?}",
            sentiment.grok_analysis.trading_recommendation
        ));

        ConsensusDecision::Trade {
            action: Action::Short,
            confidence: combined_confidence,
            quality_score: self.quality_scorer.calculate_score(&technical, &sentiment),
            sentiment_score: sentiment.composite_score,
            insights,
            layers_agreed: 8, // All 8 layers in agreement
        }
    }
}
