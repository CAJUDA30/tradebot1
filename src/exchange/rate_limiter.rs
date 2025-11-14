use std::time::{Duration, Instant};
use tokio::sync::Semaphore;
use std::sync::Arc;

/// Rate limiter to stay within KuCoin API limits
/// KuCoin Futures: 30 connections, 100 messages per 10 seconds
pub struct RateLimiter {
    semaphore: Arc<Semaphore>,
    last_request: Arc<parking_lot::Mutex<Instant>>,
    min_interval: Duration,
}

impl RateLimiter {
    pub fn new(requests_per_second: usize) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(requests_per_second)),
            last_request: Arc::new(parking_lot::Mutex::new(Instant::now())),
            min_interval: Duration::from_millis(1000 / requests_per_second as u64),
        }
    }
    
    pub async fn acquire(&self) {
        let _permit = self.semaphore.acquire().await.unwrap();
        
        let mut last = self.last_request.lock();
        let elapsed = last.elapsed();
        
        if elapsed < self.min_interval {
            tokio::time::sleep(self.min_interval - elapsed).await;
        }
        
        *last = Instant::now();
    }
}

