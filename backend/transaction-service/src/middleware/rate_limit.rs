use crate::error::AppError;
use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Clone)]
pub struct RateLimiter {
    buckets: Arc<RwLock<HashMap<Uuid, TokenBucket>>>,
    capacity: u32,
    refill_rate: Duration,
}

struct TokenBucket {
    tokens: u32,
    last_refill: Instant,
}

impl RateLimiter {
    pub fn new(capacity: u32, refill_per_second: u32) -> Self {
        Self {
            buckets: Arc::new(RwLock::new(HashMap::new())),
            capacity,
            refill_rate: Duration::from_millis(1000 / refill_per_second as u64),
        }
    }

    pub async fn check_rate_limit(&self, account_id: Uuid) -> Result<(), AppError> {
        let mut buckets = self.buckets.write().await;

        let bucket = buckets.entry(account_id).or_insert(TokenBucket {
            tokens: self.capacity,
            last_refill: Instant::now(),
        });

        let now = Instant::now();
        let elapsed = now.duration_since(bucket.last_refill);
        let tokens_to_add = (elapsed.as_millis() / self.refill_rate.as_millis()) as u32;

        if tokens_to_add > 0 {
            bucket.tokens = (bucket.tokens + tokens_to_add).min(self.capacity);
            bucket.last_refill = now;
        }

        if bucket.tokens > 0 {
            bucket.tokens -=1;
            Ok(())
        } else {
            Err(AppError::TooManyRequests(
                "Rate limit exceeded. Please try again later.".to_string(),
            ))
        }
    }

    pub async fn cleanup_old_entries(&self) {
        let mut buckets = self.buckets.write().await;
        let now = Instant::now();

        buckets.retain(|_, bucket| {
            now.duration_since(bucket.last_refill) < Duration::from_secs(3600)
        });
    }
}

pub async fn rate_limit_middleware(
    State(limiter): State<RateLimiter>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let account_id = request
        .extensions()
        .get::<Uuid>()
        .copied()
        .ok_or_else(|| AppError::Unauthorized("Account ID not found".to_string()))?;

    limiter.check_rate_limit(account_id).await?;

    Ok(next.run(request).await)
}

pub fn spawn_cleanup_task(limiter: RateLimiter) {
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(Duration::from_secs(300)); // 5 minutes
        loop {
            interval.tick().await;
            limiter.cleanup_old_entries().await;
        }
    });
}