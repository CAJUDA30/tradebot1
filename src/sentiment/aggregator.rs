use chrono::Utc;
use crate::config::SentimentWeights;
use super::{SentimentAnalysis, GrokAnalysis, TwitterMetrics, TelegramMetrics};

pub struct SentimentAggregator {
    weights: SentimentWeights,
}

impl SentimentAggregator {
    pub fn new(weights: SentimentWeights) -> Self {
        Self { weights }
    }
    
    pub async fn aggregate(
        &self,
        symbol: &str,
        grok: GrokAnalysis,
        nlp_score: f64,
        twitter: TwitterMetrics,
        telegram: TelegramMetrics,
    ) -> SentimentAnalysis {
        // Calculate weighted composite score
        let composite_score = 
            grok.sentiment_score * self.weights.grok_ai +
            twitter.sentiment_score * self.weights.twitter_raw +
            telegram.sentiment_score * self.weights.telegram_raw +
            twitter.influencer_sentiment * self.weights.influencer +
            (twitter.velocity / 100.0) * self.weights.velocity;
        
        // Calculate confidence based on data availability
        let data_points = twitter.total_tweets + telegram.total_messages;
        let confidence = (data_points as f64 / 500.0).min(1.0) * grok.confidence;
        
        SentimentAnalysis {
            symbol: symbol.to_string(),
            timestamp: Utc::now(),
            composite_score: composite_score.max(-1.0).min(1.0),
            confidence,
            grok_analysis: grok,
            twitter_metrics: twitter,
            telegram_metrics: telegram,
            data_points,
        }
    }
}

