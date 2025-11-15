// Data Validation Module for Production Trading
// Ensures all incoming data meets safety and sanity requirements

use crate::exchange::OrderRequest;
use anyhow::{bail, Result};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceData {
    pub symbol: String,
    pub price: f64,
    pub volume: f64,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct ValidationConfig {
    pub max_price_deviation: f64, // Maximum % deviation from last known price
    pub min_volume: f64,          // Minimum acceptable volume
    pub max_data_age: Duration,   // Maximum age of data in seconds
    pub max_order_size: f64,      // Maximum order size in base currency
    pub min_order_size: f64,      // Minimum order size in base currency
}

impl Default for ValidationConfig {
    fn default() -> Self {
        Self {
            max_price_deviation: 0.5, // 50%
            min_volume: 0.0001,
            max_data_age: Duration::seconds(60),
            max_order_size: 100000.0,
            min_order_size: 10.0,
        }
    }
}

pub struct DataValidator {
    config: ValidationConfig,
    last_prices: std::collections::HashMap<String, f64>,
}

impl DataValidator {
    pub fn new(config: ValidationConfig) -> Self {
        Self {
            config,
            last_prices: std::collections::HashMap::new(),
        }
    }

    /// Validate incoming price data
    pub fn validate_price(&mut self, data: &PriceData) -> Result<()> {
        // Check data age
        let age = Utc::now() - data.timestamp;
        if age > self.config.max_data_age {
            bail!("Price data too old: {} seconds", age.num_seconds());
        }

        // Check for negative or zero prices
        if data.price <= 0.0 {
            bail!("Invalid price: {}", data.price);
        }

        // Check for negative volume
        if data.volume < 0.0 {
            bail!("Invalid volume: {}", data.volume);
        }

        // Check volume threshold
        if data.volume < self.config.min_volume {
            bail!("Volume too low: {}", data.volume);
        }

        // Check price deviation if we have historical data
        if let Some(&last_price) = self.last_prices.get(&data.symbol) {
            let deviation = (data.price - last_price).abs() / last_price;
            if deviation > self.config.max_price_deviation {
                bail!(
                    "Price deviation too high: {:.2}% for {}",
                    deviation * 100.0,
                    data.symbol
                );
            }
        }

        // Update last known price
        self.last_prices.insert(data.symbol.clone(), data.price);

        Ok(())
    }

    /// Validate order parameters
    pub fn validate_order(&self, _symbol: &str, order: &OrderRequest) -> Result<()> {
        let amount = order.size;
        // Check amount bounds
        if amount <= 0.0 {
            bail!("Invalid order amount: {}", amount);
        }

        if amount < self.config.min_order_size {
            bail!("Order amount too small: {}", amount);
        }

        if amount > self.config.max_order_size {
            bail!("Order amount too large: {}", amount);
        }

        // Check price validity
        if let Some(price) = order.price {
            if price <= 0.0 {
                bail!("Invalid order price: {}", price);
            }

            if price.is_nan() || price.is_infinite() {
                bail!("Invalid price value: NaN or Infinite");
            }
        }

        if amount.is_nan() || amount.is_infinite() {
            bail!("Invalid amount value: NaN or Infinite");
        }

        Ok(())
    }

    /// Sanitize string inputs to prevent injection attacks
    pub fn sanitize_symbol(symbol: &str) -> Result<String> {
        // Only allow alphanumeric and common trading pair separators
        let cleaned: String = symbol
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '-' || *c == '_' || *c == '/')
            .collect();

        if cleaned.is_empty() {
            bail!("Invalid symbol after sanitization");
        }

        if cleaned.len() > 20 {
            bail!("Symbol too long");
        }

        Ok(cleaned.to_uppercase())
    }

    /// Validate consensus score
    pub fn validate_consensus(score: f64, min_threshold: f64) -> Result<()> {
        if score < 0.0 || score > 1.0 {
            bail!("Invalid consensus score: {}", score);
        }

        if score < min_threshold {
            bail!(
                "Consensus score below threshold: {} < {}",
                score,
                min_threshold
            );
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_price_validation() {
        let mut validator = DataValidator::new(ValidationConfig::default());

        let valid_data = PriceData {
            symbol: "BTCUSDT".to_string(),
            price: 50000.0,
            volume: 100.0,
            timestamp: Utc::now(),
        };

        assert!(validator.validate_price(&valid_data).is_ok());

        let invalid_data = PriceData {
            symbol: "BTCUSDT".to_string(),
            price: -100.0,
            volume: 100.0,
            timestamp: Utc::now(),
        };

        assert!(validator.validate_price(&invalid_data).is_err());
    }

    #[test]
    fn test_order_validation() {
        let validator = DataValidator::new(ValidationConfig::default());

        let mut order = OrderRequest {
            symbol: "BTCUSDT".to_string(),
            side: crate::exchange::OrderSide::Buy,
            order_type: crate::exchange::OrderType::Market,
            size: 100.0,
            price: Some(50000.0),
            leverage: 1,
            client_oid: None,
            remark: None,
        };

        assert!(validator.validate_order(&order.symbol, &order).is_ok());

        order.size = -100.0;
        assert!(validator.validate_order(&order.symbol, &order).is_err());

        order.size = 100.0;
        order.price = Some(0.0);
        assert!(validator.validate_order(&order.symbol, &order).is_err());
    }

    #[test]
    fn test_symbol_sanitization() {
        assert_eq!(
            DataValidator::sanitize_symbol("BTC-USDT").unwrap(),
            "BTC-USDT"
        );

        assert_eq!(
            DataValidator::sanitize_symbol("btc/usdt").unwrap(),
            "BTC/USDT"
        );

        assert!(DataValidator::sanitize_symbol("BTC<script>").is_err());
    }
}
