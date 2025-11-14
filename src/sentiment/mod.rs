use anyhow::Result;
use std::sync::Arc;
use tokio::sync::RwLock;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{info, warn};

pub mod twitter;
pub mod telegram;
pub mod grok;
pub mod processor;
pub mod aggregator;

use crate::config::SentimentConfig;
use self::twitter::TwitterCollector;
use self::telegram::TelegramCollector;
use self::grok::GrokAIAnalyzer;
use self::processor::NLPProcessor;
use self::aggregator::SentimentAggregator;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SentimentAnalysis {
    pub symbol: String,
    pub timestamp: DateTime<Utc>,
    pub composite_score: f64,  // -1.0 to 1.0
    pub confidence: f64,        // 0.0 to 1.0
    pub grok_analysis: GrokAnalysis,
    pub twitter_metrics: TwitterMetrics,
    pub telegram_metrics: TelegramMetrics,
    pub data_points: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrokAnalysis {
    pub trading_recommendation: TradingRecommendation,
    pub sentiment_score: f64,
    pub manipulation_detected: bool,
    pub key_insights: Vec<String>,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TradingRecommendation {
    StrongShort,
    Short,
    Neutral,
    Avoid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TwitterMetrics {
    pub sentiment_score: f64,
    pub velocity: f64,  // tweets per hour
    pub influencer_sentiment: f64,
    pub total_tweets: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelegramMetrics {
    pub sentiment_score: f64,
    pub activity_rate: f64,  // messages per minute
    pub group_count: usize,
    pub total_messages: usize,
}

pub struct SocialSentimentSystem {
    // Data collectors
    twitter_collector: Option<Arc<TwitterCollector>>,
    telegram_collector: Option<Arc<TelegramCollector>>,
    
    // Sentiment analyzers
    grok_analyzer: Option<Arc<GrokAIAnalyzer>>,
    nlp_processor: Arc<NLPProcessor>,
    
    // Data aggregator
    sentiment_aggregator: Arc<SentimentAggregator>,
    
    // Cache system
    sentiment_cache: Arc<RwLock<dashmap::DashMap<String, CachedSentiment>>>,
    
    // Configuration
    config: Arc<SentimentConfig>,
}

#[derive(Clone)]
struct CachedSentiment {
    analysis: SentimentAnalysis,
    cached_at: DateTime<Utc>,
}

impl CachedSentiment {
    fn is_fresh(&self, cache_duration: u64) -> bool {
        let age = Utc::now().signed_duration_since(self.cached_at);
        age.num_seconds() < cache_duration as i64
    }
}

impl SocialSentimentSystem {
    pub async fn new(config: SentimentConfig) -> Result<Self> {
        info!("🧠 Initializing Social Sentiment System (Layer 8)");
        
        // Initialize Twitter collector if credentials available
        let twitter_collector = if !config.twitter.bearer_token.is_empty() {
            info!("  ✓ Twitter collector enabled");
            Some(Arc::new(TwitterCollector::new(&config).await?))
        } else {
            warn!("  ✗ Twitter collector disabled (no credentials)");
            None
        };
        
        // Initialize Telegram collector if credentials available
        let telegram_collector = if !config.telegram.bot_token.is_empty() {
            info!("  ✓ Telegram collector enabled");
            Some(Arc::new(TelegramCollector::new(&config).await?))
        } else {
            warn!("  ✗ Telegram collector disabled (no credentials)");
            None
        };
        
        // Initialize Grok AI analyzer if API key available
        let grok_analyzer = if !config.grok.api_key.is_empty() {
            info!("  ✓ Grok AI analyzer enabled");
            Some(Arc::new(GrokAIAnalyzer::new(&config).await?))
        } else {
            warn!("  ✗ Grok AI analyzer disabled (no API key)");
            None
        };
        
        Ok(Self {
            twitter_collector,
            telegram_collector,
            grok_analyzer,
            nlp_processor: Arc::new(NLPProcessor::new().await?),
            sentiment_aggregator: Arc::new(SentimentAggregator::new(config.weights.clone())),
            sentiment_cache: Arc::new(RwLock::new(dashmap::DashMap::new())),
            config: Arc::new(config),
        })
    }
    
    pub async fn analyze_token_sentiment(&self, symbol: &str) -> SentimentAnalysis {
        // Check cache first
        {
            let cache = self.sentiment_cache.read().await;
            if let Some(cached) = cache.get(symbol).map(|c| c.clone()) {
                if cached.is_fresh(self.config.cache_duration_seconds) {
                    info!("Using cached sentiment for {}", symbol);
                    return cached.analysis.clone();
                }
            }
        }
        
        info!("Analyzing fresh sentiment for {}", symbol);
        
        // Collect data in parallel from Twitter and Telegram
        let (twitter_data, telegram_data) = tokio::join!(
            self.collect_twitter_data(symbol),
            self.collect_telegram_data(symbol)
        );
        
        // Analyze with Grok AI if available
        let grok_analysis = self.analyze_with_grok(symbol, &twitter_data, &telegram_data).await;
        
        // Additional NLP processing
        let nlp_sentiment = self.nlp_processor.analyze(&twitter_data, &telegram_data).await;
        
        // Aggregate all results
        let final_sentiment = self.sentiment_aggregator.aggregate(
            symbol,
            grok_analysis,
            nlp_sentiment,
            twitter_data,
            telegram_data,
        ).await;
        
        // Cache results
        {
            let cache = self.sentiment_cache.write().await;
            cache.insert(
                symbol.to_string(),
                CachedSentiment {
                    analysis: final_sentiment.clone(),
                    cached_at: Utc::now(),
                },
            );
        }
        
        final_sentiment
    }
    
    async fn collect_twitter_data(&self, symbol: &str) -> TwitterMetrics {
        if let Some(collector) = &self.twitter_collector {
            match collector.collect_for_token(symbol).await {
                Ok(data) => return data,
                Err(e) => warn!("Twitter collection failed: {}", e),
            }
        }
        
        // Return empty metrics if collector not available or failed
        TwitterMetrics {
            sentiment_score: 0.0,
            velocity: 0.0,
            influencer_sentiment: 0.0,
            total_tweets: 0,
        }
    }
    
    async fn collect_telegram_data(&self, symbol: &str) -> TelegramMetrics {
        if let Some(collector) = &self.telegram_collector {
            match collector.collect_for_token(symbol).await {
                Ok(data) => return data,
                Err(e) => warn!("Telegram collection failed: {}", e),
            }
        }
        
        // Return empty metrics if collector not available or failed
        TelegramMetrics {
            sentiment_score: 0.0,
            activity_rate: 0.0,
            group_count: 0,
            total_messages: 0,
        }
    }
    
    async fn analyze_with_grok(
        &self,
        symbol: &str,
        twitter: &TwitterMetrics,
        telegram: &TelegramMetrics,
    ) -> GrokAnalysis {
        if let Some(analyzer) = &self.grok_analyzer {
            match analyzer.analyze(symbol, twitter, telegram).await {
                Ok(analysis) => return analysis,
                Err(e) => warn!("Grok AI analysis failed: {}", e),
            }
        }
        
        // Return neutral analysis if Grok not available or failed
        GrokAnalysis {
            trading_recommendation: TradingRecommendation::Neutral,
            sentiment_score: 0.0,
            manipulation_detected: false,
            key_insights: vec![],
            confidence: 0.5,
        }
    }
    
    pub async fn continuous_monitoring(self: Arc<Self>) {
        info!("Starting continuous sentiment monitoring");
        
        loop {
            // Monitor trending tokens
            let trending = self.get_trending_tokens().await;
            
            for token in trending {
                let sentiment = self.analyze_token_sentiment(&token).await;
                
                // Alert if significant sentiment shift
                if self.requires_alert(&sentiment) {
                    self.send_sentiment_alert(&token, &sentiment).await;
                }
            }
            
            tokio::time::sleep(Duration::from_secs(60)).await;
        }
    }
    
    async fn get_trending_tokens(&self) -> Vec<String> {
        // TODO: Implement trending token detection
        vec!["BTCUSDT".to_string(), "ETHUSDT".to_string()]
    }
    
    fn requires_alert(&self, sentiment: &SentimentAnalysis) -> bool {
        sentiment.composite_score.abs() > 0.7 || sentiment.grok_analysis.manipulation_detected
    }
    
    async fn send_sentiment_alert(&self, token: &str, sentiment: &SentimentAnalysis) {
        warn!("🚨 Sentiment alert for {}: score={:.2}, manipulation={}", 
              token, sentiment.composite_score, sentiment.grok_analysis.manipulation_detected);
    }
}

impl SentimentAnalysis {
    pub fn is_fresh(&self) -> bool {
        let age = Utc::now().signed_duration_since(self.timestamp);
        age.num_seconds() < 300  // 5 minutes
    }
}

