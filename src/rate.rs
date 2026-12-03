//! Simple rate limiter: N requests per second per source.

use std::time::{Duration, Instant};
use tokio::sync::Mutex;

pub struct RateLimiter {
    max_per_sec: u32,
    last: Mutex<Instant>,
    tokens: Mutex<u32>,
}

impl RateLimiter {
    pub fn new(max_per_sec: u32) -> Self {
        Self {
            max_per_sec: max_per_sec.max(1),
            last: Mutex::new(Instant::now()),
            tokens: Mutex::new(0),
        }
    }

    pub async fn acquire(&self) {
        let mut last = self.last.lock().await;
        let mut tokens = self.tokens.lock().await;

        loop {
            let now = Instant::now();
            let elapsed = now.duration_since(*last);

            if elapsed >= Duration::from_millis(1000) {
                *tokens = self.max_per_sec;
                *last = now;
            }

            if *tokens > 0 {
                *tokens -= 1;
                return;
            }

            let wait = Duration::from_millis(1000) - elapsed;
            drop(tokens);
            drop(last);
            tokio::time::sleep(wait).await;
            last = self.last.lock().await;
            tokens = self.tokens.lock().await;
        }
    }
}
