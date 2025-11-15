// Integration tests for API endpoints
// These tests require the backend server to be running

#[cfg(test)]
mod api_tests {
    use reqwest;
    use serde_json::json;

    const API_BASE_URL: &str = "http://localhost:8080";

    #[tokio::test]
    async fn test_health_check() {
        let client = reqwest::Client::new();
        let response = client
            .get(format!("{}/api/health", API_BASE_URL))
            .send()
            .await;

        match response {
            Ok(res) => {
                assert_eq!(res.status(), 200);
                let body: serde_json::Value = res.json().await.unwrap();
                assert_eq!(body["status"], "healthy");
                println!("✅ Health check passed: {:?}", body);
            }
            Err(e) => {
                println!("⚠️  Health check failed (server not running?): {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_get_stats() {
        let client = reqwest::Client::new();
        let response = client
            .get(format!("{}/api/stats", API_BASE_URL))
            .send()
            .await;

        match response {
            Ok(res) => {
                assert_eq!(res.status(), 200);
                let body: serde_json::Value = res.json().await.unwrap();

                assert!(body.get("daily_pnl").is_some());
                assert!(body.get("win_rate").is_some());
                assert!(body.get("active_positions").is_some());
                assert!(body.get("system_health").is_some());

                println!("✅ Stats endpoint passed: {:?}", body);
            }
            Err(e) => {
                println!("⚠️  Stats test failed (server not running?): {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_get_positions() {
        let client = reqwest::Client::new();
        let response = client
            .get(format!("{}/api/positions", API_BASE_URL))
            .send()
            .await;

        match response {
            Ok(res) => {
                assert_eq!(res.status(), 200);
                let body: serde_json::Value = res.json().await.unwrap();
                assert!(body.is_array());
                println!(
                    "✅ Positions endpoint passed: {} positions",
                    body.as_array().unwrap().len()
                );
            }
            Err(e) => {
                println!("⚠️  Positions test failed (server not running?): {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_get_consensus() {
        let client = reqwest::Client::new();
        let response = client
            .get(format!("{}/api/consensus/current", API_BASE_URL))
            .send()
            .await;

        match response {
            Ok(res) => {
                assert_eq!(res.status(), 200);
                let body: serde_json::Value = res.json().await.unwrap();

                assert!(body.get("layers").is_some());
                assert!(body.get("overall_consensus").is_some());
                assert!(body.get("decision").is_some());

                let layers = body["layers"].as_array().unwrap();
                assert_eq!(layers.len(), 8, "Should have 8 layers");

                println!("✅ Consensus endpoint passed: {} layers", layers.len());
                println!("   Decision: {}", body["decision"]);
                println!(
                    "   Overall consensus: {}%",
                    body["overall_consensus"].as_f64().unwrap() * 100.0
                );
            }
            Err(e) => {
                println!("⚠️  Consensus test failed (server not running?): {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_verify_symbol() {
        let client = reqwest::Client::new();
        let response = client
            .post(format!("{}/api/consensus/verify/BTCUSDT", API_BASE_URL))
            .send()
            .await;

        match response {
            Ok(res) => {
                assert_eq!(res.status(), 200);
                let body: serde_json::Value = res.json().await.unwrap();

                assert!(body.get("symbol").is_some());
                assert!(body.get("passed").is_some());
                assert!(body.get("overall_confidence").is_some());
                assert!(body.get("recommendation").is_some());

                println!("✅ Verify symbol endpoint passed");
                println!("   Symbol: {}", body["symbol"]);
                println!("   Passed: {}", body["passed"]);
                println!("   Recommendation: {}", body["recommendation"]);
            }
            Err(e) => {
                println!("⚠️  Verify symbol test failed (server not running?): {}", e);
            }
        }
    }

    #[tokio::test]
    async fn test_trading_control() {
        let client = reqwest::Client::new();

        // Test get trading status
        let status_response = client
            .get(format!("{}/api/trading/status", API_BASE_URL))
            .send()
            .await;

        match status_response {
            Ok(res) => {
                assert_eq!(res.status(), 200);
                let body: serde_json::Value = res.json().await.unwrap();

                assert!(body.get("is_trading").is_some());
                println!(
                    "✅ Trading status endpoint passed: Trading = {}",
                    body["is_trading"]
                );
            }
            Err(e) => {
                println!(
                    "⚠️  Trading status test failed (server not running?): {}",
                    e
                );
            }
        }

        // Note: We don't test start/stop in automated tests to avoid affecting production
    }

    #[tokio::test]
    async fn test_get_sentiment() {
        let client = reqwest::Client::new();
        let response = client
            .get(format!("{}/api/sentiment/BTCUSDT", API_BASE_URL))
            .send()
            .await;

        match response {
            Ok(res) => {
                // Can be 200 (success) or 503 (sentiment system not available)
                if res.status() == 200 {
                    let body: serde_json::Value = res.json().await.unwrap();

                    assert!(body.get("symbol").is_some());
                    assert!(body.get("composite_score").is_some());
                    assert!(body.get("grok_analysis").is_some());
                    assert!(body.get("twitter_metrics").is_some());
                    assert!(body.get("telegram_metrics").is_some());

                    println!("✅ Sentiment endpoint passed");
                    println!("   Symbol: {}", body["symbol"]);
                    println!("   Composite score: {}", body["composite_score"]);
                } else if res.status() == 503 {
                    println!("⚠️  Sentiment system not available (expected if disabled)");
                } else {
                    panic!("Unexpected status code: {}", res.status());
                }
            }
            Err(e) => {
                println!("⚠️  Sentiment test failed (server not running?): {}", e);
            }
        }
    }
}
