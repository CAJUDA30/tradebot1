// Integration Tests for Trading Bot
// Tests the complete system with real API interactions

#[cfg(test)]
mod integration_tests {
    use anyhow::Result;
    use std::sync::Arc;

    use kucoin_ultimate_trading_bot::{
        ai::EnhancedEightLayerConsensus,
        config,
        exchange::{self, MarketData, OrderRequest, OrderSide, OrderType},
        infrastructure::BulletproofInfrastructure,
        sentiment::SocialSentimentSystem,
        validation::{self, DataValidator, PriceData},
    };

    fn get_test_config() -> config::Config {
        let mut cfg = config::Config::load_from_env().expect("Failed to load test config");
        cfg.exchange.sandbox = true;
        cfg
    }

    #[tokio::test]
    async fn test_market_data_retrieval() -> Result<()> {
        let config = get_test_config();
        let client = exchange::KuCoinClient::new(
            config.exchange.api_key.clone(),
            config.exchange.api_secret.clone(),
            config.exchange.api_passphrase.clone(),
            config.exchange.sandbox,
        );

        let market_data = client.get_market_data("BTCUSDT").await?;

        assert!(market_data.price > 0.0, "Price should be positive");
        assert!(market_data.volume >= 0.0, "Volume should be non-negative");
        assert_eq!(market_data.symbol, "BTCUSDT");

        Ok(())
    }

    #[tokio::test]
    async fn test_consensus_system() -> Result<()> {
        let config = get_test_config();
        let sentiment = Arc::new(SocialSentimentSystem::new(config.sentiment.clone()).await?);

        let consensus = EnhancedEightLayerConsensus::new(
            config.ai.consensus_threshold,
            config.ai.sentiment_weight,
            sentiment,
        );

        let market = MarketData {
            symbol: "BTCUSDT".to_string(),
            price: 50000.0,
            volume: 250000.0,
            timestamp: chrono::Utc::now().timestamp_millis(),
            open: 49500.0,
            high: 50500.0,
            low: 49200.0,
            close: 50100.0,
        };

        let decision = consensus.get_full_consensus(&market).await;
        assert!(
            (0.0..=1.0).contains(&decision.get_confidence()),
            "Consensus confidence should be normalized"
        );

        Ok(())
    }

    #[tokio::test]
    async fn test_validation_and_order_flow() -> Result<()> {
        let mut validator = DataValidator::new(validation::ValidationConfig::default());

        let fresh_price = PriceData {
            symbol: "BTCUSDT".to_string(),
            price: 48000.0,
            volume: 750000.0,
            timestamp: chrono::Utc::now(),
        };
        validator.validate_price(&fresh_price)?;

        let mut order = OrderRequest {
            symbol: "BTCUSDT".to_string(),
            side: OrderSide::Buy,
            order_type: OrderType::Limit,
            size: 150.0,
            price: Some(48000.0),
            leverage: 5,
            client_oid: None,
            remark: Some("integration-test".into()),
        };
        validator.validate_order(&order.symbol, &order)?;

        order.size = -1.0;
        assert!(
            validator.validate_order(&order.symbol, &order).is_err(),
            "Negative order size should be rejected"
        );

        Ok(())
    }

    #[tokio::test]
    async fn test_infrastructure_initialization() -> Result<()> {
        let config = get_test_config();
        let mut infrastructure = BulletproofInfrastructure::new(config.clone()).await?;
        infrastructure.initialize().await?;

        assert!(
            infrastructure.is_operational().await,
            "Infrastructure should report operational after init"
        );

        Ok(())
    }
}
