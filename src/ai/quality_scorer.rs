use crate::sentiment::SentimentAnalysis;
use super::ConsensusDecision;

pub struct QualityScorer {
    // Quality scoring parameters
}

impl QualityScorer {
    pub fn new() -> Self {
        Self {}
    }
    
    pub fn calculate_score(&self, technical: &ConsensusDecision, sentiment: &SentimentAnalysis) -> f64 {
        let technical_score = match technical {
            ConsensusDecision::Trade { confidence, .. } => confidence * 10.0,
            _ => 5.0,
        };
        
        // Adjust score based on sentiment strength
        let sentiment_adjustment = if sentiment.composite_score < -0.5 {
            1.2  // Strong bearish sentiment boosts score for shorts
        } else if sentiment.composite_score < 0.0 {
            1.0  // Mild bearish is neutral
        } else {
            0.8  // Positive sentiment reduces score for shorts
        };
        
        // Adjust for data quality
        let data_quality = if sentiment.data_points > 100 {
            1.1
        } else if sentiment.data_points > 50 {
            1.0
        } else {
            0.9
        };
        
        (technical_score * sentiment_adjustment * data_quality).min(10.0)
    }
}

