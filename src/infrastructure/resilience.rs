// Circuit Breaker and Resilience Patterns for Production
// Provides fallback mechanisms and automatic recovery

use anyhow::Result;
use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use parking_lot::RwLock;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CircuitState {
    Closed,   // Normal operation
    Open,     // Failing, reject requests
    HalfOpen, // Testing recovery
}

#[derive(Debug, Clone)]
pub struct CircuitBreaker {
    state: Arc<RwLock<CircuitState>>,
    failure_count: Arc<RwLock<u32>>,
    last_failure_time: Arc<RwLock<Option<DateTime<Utc>>>>,
    config: CircuitConfig,
}

#[derive(Debug, Clone)]
pub struct CircuitConfig {
    pub failure_threshold: u32, // Number of failures before opening
    pub timeout: Duration,      // How long to stay open
    pub success_threshold: u32, // Successes needed in half-open to close
}

impl Default for CircuitConfig {
    fn default() -> Self {
        Self {
            failure_threshold: 5,
            timeout: Duration::seconds(60),
            success_threshold: 3,
        }
    }
}

impl CircuitBreaker {
    pub fn new(config: CircuitConfig) -> Self {
        Self {
            state: Arc::new(RwLock::new(CircuitState::Closed)),
            failure_count: Arc::new(RwLock::new(0)),
            last_failure_time: Arc::new(RwLock::new(None)),
            config,
        }
    }

    pub async fn call<F, T, E>(&self, f: F) -> Result<T>
    where
        F: FnOnce() -> futures::future::BoxFuture<'static, Result<T, E>>,
        E: std::fmt::Display,
    {
        self.update_state();

        let state = *self.state.read();

        match state {
            CircuitState::Open => {
                anyhow::bail!("Circuit breaker is open, service unavailable");
            }
            CircuitState::Closed | CircuitState::HalfOpen => match f().await {
                Ok(result) => {
                    self.on_success();
                    Ok(result)
                }
                Err(e) => {
                    self.on_failure();
                    anyhow::bail!("Circuit breaker call failed: {}", e);
                }
            },
        }
    }

    fn update_state(&self) {
        let mut state = self.state.write();

        if *state == CircuitState::Open {
            if let Some(last_failure) = *self.last_failure_time.read() {
                if Utc::now() - last_failure > self.config.timeout {
                    *state = CircuitState::HalfOpen;
                    *self.failure_count.write() = 0;
                }
            }
        }
    }

    fn on_success(&self) {
        let mut state = self.state.write();
        let mut failure_count = self.failure_count.write();

        match *state {
            CircuitState::HalfOpen => {
                *failure_count = 0;
                *state = CircuitState::Closed;
            }
            _ => {
                *failure_count = 0;
            }
        }
    }

    fn on_failure(&self) {
        let mut state = self.state.write();
        let mut failure_count = self.failure_count.write();
        let mut last_failure = self.last_failure_time.write();

        *failure_count += 1;
        *last_failure = Some(Utc::now());

        if *failure_count >= self.config.failure_threshold {
            *state = CircuitState::Open;
        }
    }

    pub fn get_state(&self) -> CircuitState {
        *self.state.read()
    }
}

// Retry mechanism with exponential backoff
pub struct RetryPolicy {
    pub max_retries: u32,
    pub initial_delay: Duration,
    pub max_delay: Duration,
    pub exponential_base: f64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 5,
            initial_delay: Duration::milliseconds(1000),
            max_delay: Duration::seconds(60),
            exponential_base: 2.0,
        }
    }
}

pub struct RetryExecutor {
    policy: RetryPolicy,
}

impl RetryExecutor {
    pub fn new(policy: RetryPolicy) -> Self {
        Self { policy }
    }

    pub async fn execute<F, T, E>(&self, mut f: F) -> Result<T>
    where
        F: FnMut() -> futures::future::BoxFuture<'static, Result<T, E>>,
        E: std::fmt::Display,
    {
        let mut attempt = 0;
        let mut delay = self.policy.initial_delay;

        loop {
            match f().await {
                Ok(result) => return Ok(result),
                Err(e) => {
                    attempt += 1;

                    if attempt >= self.policy.max_retries {
                        anyhow::bail!("Max retries exceeded: {}", e);
                    }

                    tracing::warn!("Attempt {} failed: {}, retrying in {:?}", attempt, e, delay);

                    tokio::time::sleep(delay.to_std().unwrap()).await;

                    // Calculate next delay with exponential backoff
                    delay = Duration::milliseconds(
                        (delay.num_milliseconds() as f64 * self.policy.exponential_base) as i64,
                    );

                    if delay > self.policy.max_delay {
                        delay = self.policy.max_delay;
                    }
                }
            }
        }
    }
}

// Fallback cache for when APIs are unavailable
pub struct FallbackCache<T: Clone> {
    cache: Arc<RwLock<Option<CachedValue<T>>>>,
    ttl: Duration,
}

#[derive(Clone)]
struct CachedValue<T: Clone> {
    value: T,
    timestamp: DateTime<Utc>,
}

impl<T: Clone> FallbackCache<T> {
    pub fn new(ttl: Duration) -> Self {
        Self {
            cache: Arc::new(RwLock::new(None)),
            ttl,
        }
    }

    pub fn get(&self) -> Option<T> {
        let cache = self.cache.read();

        if let Some(cached) = &*cache {
            if Utc::now() - cached.timestamp < self.ttl {
                return Some(cached.value.clone());
            }
        }

        None
    }

    pub fn set(&self, value: T) {
        let mut cache = self.cache.write();
        *cache = Some(CachedValue {
            value,
            timestamp: Utc::now(),
        });
    }

    pub async fn get_or_fetch<F, E>(&self, fetch_fn: F) -> Result<T>
    where
        F: FnOnce() -> futures::future::BoxFuture<'static, Result<T, E>>,
        E: std::fmt::Display,
    {
        // Try cache first
        if let Some(cached) = self.get() {
            tracing::debug!("Using cached value");
            return Ok(cached);
        }

        // Fetch new value
        match fetch_fn().await {
            Ok(value) => {
                self.set(value.clone());
                Ok(value)
            }
            Err(e) => {
                // If fetch fails, try stale cache
                if let Some(stale) = self.cache.read().as_ref().map(|c| c.value.clone()) {
                    tracing::warn!("Using stale cache due to fetch error: {}", e);
                    Ok(stale)
                } else {
                    anyhow::bail!("No cached value and fetch failed: {}", e);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures::FutureExt;

    #[tokio::test]
    async fn test_circuit_breaker() {
        let cb = CircuitBreaker::new(CircuitConfig {
            failure_threshold: 2,
            timeout: Duration::seconds(1),
            success_threshold: 1,
        });

        // Should start closed
        assert_eq!(cb.get_state(), CircuitState::Closed);

        // Simulate failures
        for _ in 0..2 {
            let _ = cb.call(|| async { Err::<(), _>("error") }.boxed()).await;
        }

        // Should be open after threshold
        assert_eq!(cb.get_state(), CircuitState::Open);

        // Wait for timeout
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
        cb.update_state();

        // Should be half-open
        assert_eq!(cb.get_state(), CircuitState::HalfOpen);
    }

    #[tokio::test]
    async fn test_retry_executor() {
        let retry = RetryExecutor::new(RetryPolicy {
            max_retries: 3,
            initial_delay: Duration::milliseconds(10),
            max_delay: Duration::seconds(1),
            exponential_base: 2.0,
        });

        let counter = Arc::new(RwLock::new(0));
        let counter_clone = counter.clone();

        let result = retry
            .execute(move || {
                let counter = counter_clone.clone();
                async move {
                    let mut count = counter.write();
                    *count += 1;
                    if *count < 3 {
                        Err("fail")
                    } else {
                        Ok(42)
                    }
                }
                .boxed()
            })
            .await;

        assert!(result.is_ok());
        assert_eq!(result.unwrap(), 42);
        assert_eq!(*counter.read(), 3);
    }
}
