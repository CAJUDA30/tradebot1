// Real KuCoin API Implementation for Production
// Replaces all mock data with actual API calls

use anyhow::Result;
use base64::engine::general_purpose;
use base64::Engine;
use chrono::{DateTime, NaiveDateTime, Utc};
use hmac::{Hmac, Mac};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Sha256;
use std::collections::HashMap;
use tracing::{debug, error, info, warn};
use tokio::sync::Mutex;

use super::{
    Account, AccountTransaction, MarketData, Order, OrderRequest, OrderSide, OrderStatus, OrderType,
};

pub struct RealKuCoinClient {
    client: Client,
    api_key: String,
    api_secret: String,
    api_passphrase: String,
    base_url: String,
    rate_limiter: super::RateLimiter,
    circuit_breaker: crate::infrastructure::resilience::CircuitBreaker,
    retry_executor: crate::infrastructure::resilience::RetryExecutor,
    data_validator: Mutex<crate::validation::DataValidator>,
}

impl RealKuCoinClient {
    pub fn new(api_key: String, api_secret: String, api_passphrase: String, sandbox: bool) -> Self {
        let base_url = if sandbox {
            "https://openapi-sandbox.kucoin.com".to_string()
        } else {
            "https://api.kucoin.com".to_string()
        };

        Self {
            client: Client::new(),
            api_key,
            api_secret,
            api_passphrase,
            base_url,
            rate_limiter: super::RateLimiter::new(10), // 10 requests per second
            circuit_breaker: crate::infrastructure::resilience::CircuitBreaker::new(
                crate::infrastructure::resilience::CircuitConfig::default(),
            ),
            retry_executor: crate::infrastructure::resilience::RetryExecutor::new(
                crate::infrastructure::resilience::RetryPolicy::default(),
            ),
            data_validator: Mutex::new(crate::validation::DataValidator::new(
                crate::validation::ValidationConfig::default(),
            )),
        }
    }

    /// Create HMAC-SHA256 signature for KuCoin API
    fn sign(message: &str, secret: &str) -> String {
        let secret_bytes = general_purpose::STANDARD.decode(secret).unwrap_or_default();

        let mut mac =
            Hmac::<Sha256>::new_from_slice(&secret_bytes).expect("HMAC can take key of any size");
        mac.update(message.as_bytes());

        general_purpose::STANDARD.encode(mac.finalize().into_bytes())
    }

    /// Build authenticated headers for private endpoints
    fn build_auth_headers(
        &self,
        method: &str,
        endpoint: &str,
        body: &str,
    ) -> HashMap<String, String> {
        let timestamp = Utc::now().timestamp_millis().to_string();
        let sign_string = format!("{}{}{}{}", timestamp, method, endpoint, body);
        let signature = Self::sign(&sign_string, &self.api_secret);

        let mut headers = HashMap::new();
        headers.insert("KC-API-KEY".to_string(), self.api_key.clone());
        headers.insert("KC-API-SIGN".to_string(), signature);
        headers.insert("KC-API-TIMESTAMP".to_string(), timestamp);
        headers.insert("KC-API-PASSPHRASE".to_string(), self.api_passphrase.clone());
        headers.insert("KC-API-KEY-VERSION".to_string(), "2".to_string());
        headers
    }

    /// Get real-time market data from KuCoin
    pub async fn get_market_data(&self, symbol: &str) -> Result<MarketData> {
        info!("Fetching real market data for {}", symbol);

        // Rate limiting
        self.rate_limiter.acquire().await?;

        // Execute with retry and circuit breaker
        let result = self
            .circuit_breaker
            .call(|| {
                let url = format!("{}/api/v1/market/stats", self.base_url);
                let symbol_clone = symbol.to_string();
                let client_clone = self.client.clone();

                Box::pin(async move {
                    let params = [("symbol", &symbol_clone)];
                    let response = client_clone
                        .get(&url)
                        .query(&params)
                        .timeout(std::time::Duration::from_secs(10))
                        .send()
                        .await
                        .map_err(|e| anyhow::anyhow!("Request failed: {}", e))?;

                    if !response.status().is_success() {
                        let error_text = response.text().await.unwrap_or_default();
                        return Err(anyhow::anyhow!("API error: {}", error_text));
                    }

                    let data: Value = response.json().await?;

                    let stats = data["data"]
                        .as_object()
                        .ok_or_else(|| anyhow::anyhow!("Invalid response format"))?;

                    // Also fetch ticker data for more complete information
                    let ticker_url = format!("{}/api/v1/market/orderbook/level1", url);
                    let ticker_response = client_clone
                        .get(&ticker_url)
                        .query(&[("symbol", &symbol_clone)])
                        .send()
                        .await?;

                    let ticker_data: Value = ticker_response.json().await?;
                    let ticker = ticker_data["data"]
                        .as_object()
                        .ok_or_else(|| anyhow::anyhow!("Invalid ticker format"))?;

                    Ok(MarketData {
                        symbol: symbol_clone,
                        price: stats["last"]
                            .as_str()
                            .and_then(|s| s.parse::<f64>().ok())
                            .ok_or_else(|| anyhow::anyhow!("Invalid price"))?,
                        volume: stats["vol"]
                            .as_str()
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(0.0),
                        timestamp: ticker["time"]
                            .as_i64()
                            .unwrap_or_else(|| Utc::now().timestamp_millis()),
                        open: stats["open"]
                            .as_str()
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(0.0),
                        high: stats["high"]
                            .as_str()
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(0.0),
                        low: stats["low"]
                            .as_str()
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(0.0),
                        close: stats["last"]
                            .as_str()
                            .and_then(|s| s.parse::<f64>().ok())
                            .unwrap_or(0.0),
                    })
                })
            })
            .await?;

        // Validate the data
        {
            let mut validator = self.data_validator.lock().await;
            validator
                .validate_price(&crate::validation::PriceData {
                    symbol: result.symbol.clone(),
                    price: result.price,
                    volume: result.volume,
                    timestamp: datetime_from_millis(result.timestamp),
                })?;
        }

        debug!(
            "Market data validated: {} @ ${}",
            result.symbol, result.price
        );
        Ok(result)
    }

    /// Get real account balances from KuCoin
    pub async fn get_accounts(&self) -> Result<Vec<Account>> {
        info!("Fetching real trading accounts");

        self.rate_limiter.acquire().await?;

        let endpoint = "/api/v1/accounts";
        let headers = self.build_auth_headers("GET", endpoint, "");

        let result = self
            .retry_executor
            .execute(|| {
                let url = format!("{}{}", self.base_url, endpoint);
                let client_clone = self.client.clone();
                let headers_clone = headers.clone();

                Box::pin(async move {
                    let mut request = client_clone.get(&url);
                    for (key, value) in headers_clone {
                        request = request.header(&key, value);
                    }

                    let response = request
                        .timeout(std::time::Duration::from_secs(10))
                        .send()
                        .await
                        .map_err(|e| format!("Request failed: {}", e))?;

                    if !response.status().is_success() {
                        let error_text = response.text().await.unwrap_or_default();
                        return Err(format!("API error: {}", error_text));
                    }

                    let data: Value = response
                        .json()
                        .await
                        .map_err(|e| format!("Failed to parse: {}", e))?;

                    let accounts_data = data["data"]
                        .as_array()
                        .ok_or_else(|| "Invalid response format".to_string())?;

                    let mut accounts = Vec::new();
                    for account in accounts_data {
                        // Only include trade accounts with balance
                        if account["type"].as_str() == Some("trade") {
                            let balance = account["balance"]
                                .as_str()
                                .and_then(|s| s.parse::<f64>().ok())
                                .unwrap_or(0.0);

                            if balance > 0.0 {
                                accounts.push(Account {
                                    id: account["id"].as_str().unwrap_or("").to_string(),
                                    currency: account["currency"]
                                        .as_str()
                                        .unwrap_or("")
                                        .to_string(),
                                    balance,
                                    available: account["available"]
                                        .as_str()
                                        .and_then(|s| s.parse::<f64>().ok())
                                        .unwrap_or(0.0),
                                    holds: account["holds"]
                                        .as_str()
                                        .and_then(|s| s.parse::<f64>().ok())
                                        .unwrap_or(0.0),
                                });
                            }
                        }
                    }

                    Ok(accounts)
                })
            })
            .await?;

        info!("Found {} accounts with balance", result.len());
        Ok(result)
    }

    /// Get real transaction history from KuCoin
    pub async fn get_account_history(&self, limit: usize) -> Result<Vec<AccountTransaction>> {
        info!("Fetching real account history (limit: {})", limit);

        self.rate_limiter.acquire().await?;

        let endpoint = format!("/api/v1/accounts/ledgers?pageSize={}", limit);
        let headers = self.build_auth_headers("GET", &endpoint, "");

        let result = self
            .retry_executor
            .execute(|| {
                let url = format!("{}/api/v1/accounts/ledgers", self.base_url);
                let client_clone = self.client.clone();
                let headers_clone = headers.clone();
                let limit_clone = limit;

                Box::pin(async move {
                    let mut request = client_clone
                        .get(&url)
                        .query(&[("pageSize", limit_clone.to_string())]);

                    for (key, value) in headers_clone {
                        request = request.header(&key, value);
                    }

                    let response = request
                        .timeout(std::time::Duration::from_secs(10))
                        .send()
                        .await
                        .map_err(|e| format!("Request failed: {}", e))?;

                    if !response.status().is_success() {
                        let error_text = response.text().await.unwrap_or_default();
                        return Err(format!("API error: {}", error_text));
                    }

                    let data: Value = response
                        .json()
                        .await
                        .map_err(|e| format!("Failed to parse: {}", e))?;

                    let items = data["data"]["items"]
                        .as_array()
                        .ok_or_else(|| "Invalid response format".to_string())?;

                    let mut transactions = Vec::new();
                    for item in items {
                        transactions.push(AccountTransaction {
                            id: item["id"].as_str().unwrap_or("").to_string(),
                            currency: item["currency"].as_str().unwrap_or("").to_string(),
                            amount: item["amount"]
                                .as_str()
                                .and_then(|s| s.parse::<f64>().ok())
                                .unwrap_or(0.0),
                            fee: item["fee"]
                                .as_str()
                                .and_then(|s| s.parse::<f64>().ok())
                                .unwrap_or(0.0),
                            balance: item["accountEquity"]
                                .as_str()
                                .and_then(|s| s.parse::<f64>().ok())
                                .unwrap_or(0.0),
                            account_type: item["accountType"]
                                .as_str()
                                .unwrap_or("trade")
                                .to_string(),
                            biz_type: item["bizType"].as_str().unwrap_or("").to_string(),
                            direction: item["direction"].as_str().unwrap_or("").to_string(),
                            created_at: item["createdAt"].as_i64().unwrap_or(0),
                            context: item["context"].as_str().unwrap_or("").to_string(),
                        });
                    }

                    Ok(transactions)
                })
            })
            .await?;

        info!("Retrieved {} transactions", result.len());
        Ok(result)
    }

    /// Place a real order on KuCoin
    pub async fn place_order(&self, request: OrderRequest) -> Result<Order> {
        info!("Placing real order: {:?}", request);

        {
            let validator = self.data_validator.lock().await;
            validator.validate_order(&request.symbol, &request)?;
        }

        self.rate_limiter.acquire().await?;

        let endpoint = "/api/v1/orders";

        let symbol_for_order = request.symbol.clone();
        let side_for_order = request.side.clone();
        let order_type_for_order = request.order_type.clone();
        let size_for_order = request.size;
        let price_for_order = request.price;

        let mut payload = serde_json::json!({
            "clientOid": request
                .client_oid
                .clone()
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
            "symbol": symbol_for_order.clone(),
            "side": match side_for_order {
                OrderSide::Buy => "buy",
                OrderSide::Sell => "sell",
            },
            "size": size_for_order.to_string(),
        });

        match order_type_for_order {
            OrderType::Market => {
                payload["type"] = serde_json::json!("market");
            }
            OrderType::Limit => {
                payload["type"] = serde_json::json!("limit");
                let price = price_for_order.unwrap_or(0.0);
                payload["price"] = serde_json::json!(price.to_string());
                payload["timeInForce"] = serde_json::json!("GTC");
            }
            OrderType::StopLoss => {
                payload["type"] = serde_json::json!("limit");
                payload["stop"] = serde_json::json!("loss");
                let price = price_for_order.unwrap_or(0.0);
                payload["stopPrice"] = serde_json::json!(price.to_string());
                payload["price"] = serde_json::json!(price.to_string());
            }
            OrderType::TakeProfit => {
                payload["type"] = serde_json::json!("limit");
                payload["stop"] = serde_json::json!("entry");
                let price = price_for_order.unwrap_or(0.0);
                payload["stopPrice"] = serde_json::json!(price.to_string());
                payload["price"] = serde_json::json!(price.to_string());
            }
        }

        let body = serde_json::to_string(&payload)?;
        let headers = self.build_auth_headers("POST", endpoint, &body);

        let order_id = self
            .retry_executor
            .execute(|| {
                let url = format!("{}{}", self.base_url, endpoint);
                let client_clone = self.client.clone();
                let headers_clone = headers.clone();
                let body_clone = body.clone();

                Box::pin(async move {
                    let mut http_request = client_clone
                        .post(&url)
                        .header("Content-Type", "application/json")
                        .body(body_clone);

                    for (key, value) in headers_clone {
                        http_request = http_request.header(&key, value);
                    }

                    let response = http_request
                        .timeout(std::time::Duration::from_secs(10))
                        .send()
                        .await
                        .map_err(|e| format!("Request failed: {}", e))?;

                    if !response.status().is_success() {
                        let error_text = response.text().await.unwrap_or_default();
                        return Err(format!("Order failed: {}", error_text));
                    }

                    let data: Value = response
                        .json()
                        .await
                        .map_err(|e| format!("Failed to parse: {}", e))?;

                    let order_id = data["data"]["orderId"]
                        .as_str()
                        .ok_or_else(|| "No order ID in response".to_string())?;

                    Ok(order_id.to_string())
                })
            })
            .await?;

        info!("Order placed successfully: {}", order_id);
        Ok(Order {
            id: order_id,
            symbol: symbol_for_order,
            side: side_for_order,
            order_type: order_type_for_order,
            price: price_for_order.unwrap_or(0.0),
            size: size_for_order,
            status: OrderStatus::New,
            filled_size: 0.0,
            executed_value: 0.0,
            fee: 0.0,
            created_at: Utc::now().timestamp_millis(),
        })
    }

    /// Cancel an order
    pub async fn cancel_order(&self, order_id: &str) -> Result<()> {
        info!("Cancelling order: {}", order_id);

        self.rate_limiter.acquire().await?;

        let endpoint = format!("/api/v1/orders/{}", order_id);
        let headers = self.build_auth_headers("DELETE", &endpoint, "");

        let url = format!("{}{}", self.base_url, endpoint);
        let mut request = self.client.delete(&url);

        for (key, value) in headers {
            request = request.header(&key, value);
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Failed to cancel order: {}", error_text);
        }

        info!("Order cancelled: {}", order_id);
        Ok(())
    }

    /// Get order status
    pub async fn get_order(&self, order_id: &str) -> Result<Order> {
        self.rate_limiter.acquire().await?;

        let endpoint = format!("/api/v1/orders/{}", order_id);
        let headers = self.build_auth_headers("GET", &endpoint, "");

        let url = format!("{}{}", self.base_url, endpoint);
        let mut request = self.client.get(&url);

        for (key, value) in headers {
            request = request.header(&key, value);
        }

        let response = request.send().await?;

        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("Failed to get order: {}", error_text);
        }

        let data: Value = response.json().await?;
        let order_data = &data["data"];

        let status = match order_data["isActive"].as_bool() {
            Some(true) => OrderStatus::New,
            Some(false) if order_data["cancelExist"].as_bool() == Some(true) => {
                OrderStatus::Cancelled
            }
            Some(false) => OrderStatus::Filled,
            None => OrderStatus::New,
        };

        Ok(Order {
            id: order_data["id"].as_str().unwrap_or("").to_string(),
            symbol: order_data["symbol"].as_str().unwrap_or("").to_string(),
            side: if order_data["side"].as_str() == Some("buy") {
                OrderSide::Buy
            } else {
                OrderSide::Sell
            },
            order_type: OrderType::Limit,
            price: order_data["price"]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0),
            size: order_data["size"]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0),
            status,
            created_at: order_data["createdAt"].as_i64().unwrap_or(0),
            filled_size: order_data["dealSize"]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0),
            executed_value: order_data["dealFunds"]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0),
            fee: order_data["fee"]
                .as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(0.0),
        })
    }
}

fn datetime_from_millis(millis: i64) -> DateTime<Utc> {
    let secs = millis / 1000;
    let nanos = ((millis % 1000) * 1_000_000) as u32;
    DateTime::<Utc>::from_utc(
        NaiveDateTime::from_timestamp_opt(secs, nanos)
            .unwrap_or_else(|| NaiveDateTime::from_timestamp(0, 0)),
        Utc,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_signature_generation() {
        let message = "1234567890GET/api/v1/accounts";
        let secret = "base64secret";
        let signature = RealKuCoinClient::sign(message, secret);
        assert!(!signature.is_empty());
    }
}
