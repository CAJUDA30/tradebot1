// Unit Tests for Trading Bot Components
// Tests individual components in isolation

#[cfg(test)]
mod unit_tests {
    use kucoin_ultimate_trading_bot::{
        api,
        config,
        exchange::{self, OrderRequest, OrderSide, OrderType},
        infrastructure::resilience,
        sentiment,
        validation::{self, DataValidator},
    };

    #[test]
    fn test_config_loading() {
        // Test that configuration loads with defaults
        let config = config::Config::load_from_env().expect("Should load config");

        assert_eq!(config.infrastructure.num_redundant_systems, 3);
        assert!(config.exchange.sandbox, "Should default to sandbox mode");
        assert_eq!(config.ai.consensus_threshold, 0.85);
    }

    #[test]
    fn test_symbol_sanitization() {
        let validator = DataValidator::new(validation::ValidationConfig::default());

        // Test valid symbols
        assert_eq!(DataValidator::sanitize_symbol("BTCUSDT").unwrap(), "BTCUSDT");
        assert_eq!(DataValidator::sanitize_symbol("ETH-USD").unwrap(), "ETH-USD");

        // Test sanitization of invalid characters
        assert_eq!(DataValidator::sanitize_symbol("BTC/USDT").unwrap(), "BTCUSDT");
        assert_eq!(DataValidator::sanitize_symbol("BTC$USDT").unwrap(), "BTCUSDT");
        assert_eq!(DataValidator::sanitize_symbol("BTC USDT").unwrap(), "BTCUSDT");

        // Test length limits
        let long_symbol = "A".repeat(30);
        assert!(DataValidator::sanitize_symbol(&long_symbol).unwrap().len() <= 20);
    }

    #[test]
    fn test_consensus_scoring() {
        // Test consensus score validation
        let validator = DataValidator::new(validation::ValidationConfig::default());

        assert!(DataValidator::validate_consensus(0.5, 0.3).is_ok());
        assert!(DataValidator::validate_consensus(0.9, 0.8).is_ok());
        assert!(DataValidator::validate_consensus(-0.1, 0.2).is_err());
        assert!(DataValidator::validate_consensus(1.1, 0.2).is_err());
    }

    #[test]
    fn test_order_validation_bounds() {
        let validator = DataValidator::new(validation::ValidationConfig {
                max_price_deviation: 0.5,
                min_volume: 0.0001,
                max_data_age: chrono::Duration::seconds(60),
                max_order_size: 10000.0,
                min_order_size: 10.0,
            });

        let mut order = OrderRequest {
            symbol: "BTCUSDT".to_string(),
            side: OrderSide::Buy,
            order_type: OrderType::Limit,
            size: 100.0,
            price: Some(50000.0),
            leverage: 10,
            client_oid: None,
            remark: None,
        };

        assert!(validator.validate_order(&order.symbol, &order).is_ok());

        order.size = 5.0;
        assert!(validator.validate_order(&order.symbol, &order).is_err());

        order.size = 10001.0;
        assert!(validator.validate_order(&order.symbol, &order).is_err());

        order.size = 100.0;
        order.price = Some(-50000.0);
        assert!(validator.validate_order(&order.symbol, &order).is_err());
    }

    #[test]
    fn test_retry_policy() {
        let policy = resilience::RetryPolicy {
            max_retries: 3,
            initial_delay: chrono::Duration::milliseconds(100),
            max_delay: chrono::Duration::seconds(10),
            exponential_base: 2.0,
        };

        assert_eq!(policy.max_retries, 3);
        assert_eq!(policy.initial_delay.num_milliseconds(), 100);
        assert_eq!(policy.max_delay.num_seconds(), 10);
    }

    #[test]
    fn test_circuit_config() {
        let config = resilience::CircuitConfig::default();

        assert_eq!(config.failure_threshold, 5);
        assert_eq!(config.timeout.num_seconds(), 30);
        assert_eq!(config.success_threshold, 3);
    }

    #[test]
    fn test_market_data_structure() {
        let market_data = exchange::MarketData {
            symbol: "BTCUSDT".to_string(),
            price: 50000.0,
            volume: 1000000.0,
            timestamp: chrono::Utc::now().timestamp_millis(),
            open: 49000.0,
            high: 51000.0,
            low: 48500.0,
            close: 50000.0,
        };

        assert_eq!(market_data.symbol, "BTCUSDT");
        assert_eq!(market_data.price, 50000.0);
        assert!(market_data.volume > 0.0);
        assert!(market_data.high >= market_data.low);
    }

    #[test]
    fn test_order_types() {
        let order = exchange::OrderRequest {
            symbol: "BTCUSDT".to_string(),
            side: exchange::OrderSide::Buy,
            order_type: exchange::OrderType::Market,
            size: 0.001,
            price: None,
            leverage: 5,
            client_oid: Some("test-order-123".to_string()),
            remark: Some("unit-test".to_string()),
        };

        assert_eq!(order.symbol, "BTCUSDT");
        assert!(matches!(order.side, exchange::OrderSide::Buy));
        assert!(matches!(order.order_type, exchange::OrderType::Market));
        assert_eq!(order.size, 0.001);
        assert!(order.price.is_none()); // Market orders don't have price
    }

    #[test]
    fn test_wallet_balance_calculation() {
        let balance = api::server::WalletBalanceResponse {
            address: "test".to_string(),
            total_balance: 10000.0,
            available_balance: 8000.0,
            in_orders: 2000.0,
            assets: vec![api::server::AssetBalance {
                symbol: "USDT".to_string(),
                free: 8000.0,
                locked: 2000.0,
                value_usdt: 10000.0,
            }],
            total_value_usdt: 10000.0,
        };

        assert_eq!(balance.total_balance, 10000.0);
        assert_eq!(balance.available_balance, 8000.0);
        assert_eq!(balance.in_orders, 2000.0);
        assert_eq!(
            balance.total_balance,
            balance.available_balance + balance.in_orders
        );
    }

    #[test]
    fn test_trade_signal_structure() {
        let signal = api::server::TradingSignal {
            id: uuid::Uuid::new_v4().to_string(),
            symbol: "BTCUSDT".to_string(),
            action: "LONG".to_string(),
            confidence: 0.87,
            entry_price: 50000.0,
            target_price: 52000.0,
            stop_loss: 49000.0,
            risk_reward: 2.5,
            consensus: 0.9,
            reasoning: vec!["Strong upward momentum".to_string()],
            timestamp: chrono::Utc::now(),
            status: "active".to_string(),
        };

        assert!(!signal.id.is_empty());
        assert_eq!(signal.symbol, "BTCUSDT");
        assert_eq!(signal.action, "LONG");
        assert!(signal.entry_price > 0.0);

        // Stop loss should be below entry for long
        assert!(signal.stop_loss < signal.entry_price);
        assert!(signal.target_price > signal.entry_price);
        assert!((0.0..=1.0).contains(&signal.confidence));
    }

    #[test]
    fn test_sentiment_metrics() {
        let metrics = sentiment::TwitterMetrics {
            sentiment_score: -0.2,
            velocity: 45.0,
            influencer_sentiment: -0.1,
            total_tweets: 120,
        };

        assert!(metrics.sentiment_score >= -1.0 && metrics.sentiment_score <= 1.0);
        assert!(metrics.influencer_sentiment >= -1.0 && metrics.influencer_sentiment <= 1.0);
        assert!(metrics.velocity >= 0.0);
        assert!(metrics.total_tweets >= 0);
    }
}
