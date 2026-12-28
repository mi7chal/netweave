use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

type RateLimitMap = HashMap<(IpAddr, String), Vec<Instant>>;

/// Sliding-window rate limiter keyed by (client_ip, username).
#[derive(Clone)]
pub struct LoginRateLimiter {
    inner: std::sync::Arc<Mutex<RateLimitMap>>,
    max_requests: usize,
    window: Duration,
}

impl LoginRateLimiter {
    pub fn new(max_requests: usize, window: Duration) -> Self {
        Self {
            inner: std::sync::Arc::new(Mutex::new(HashMap::new())),
            max_requests,
            window,
        }
    }

    /// Returns `true` if the request is allowed, `false` if rate-limited.
    pub async fn check(&self, client_ip: IpAddr, username: &str) -> bool {
        let mut map = self.inner.lock().await;
        let now = Instant::now();

        // Periodic cleanup to prevent unbounded growth
        if map.len() > 1000 {
            let window = self.window;
            map.retain(|_, timestamps| {
                timestamps.retain(|t| now.duration_since(*t) < window);
                !timestamps.is_empty()
            });
        }

        let key = (client_ip, username.to_string());
        let timestamps = map.entry(key).or_default();
        timestamps.retain(|t| now.duration_since(*t) < self.window);

        if timestamps.len() < self.max_requests {
            timestamps.push(now);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LoginRateLimiter;
    use std::net::{IpAddr, Ipv4Addr};
    use std::time::Duration;

    const IP1: IpAddr = IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1));
    const IP2: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 168, 1, 100));

    #[tokio::test]
    async fn allows_requests_below_limit_and_blocks_after() {
        let limiter = LoginRateLimiter::new(2, Duration::from_secs(60));

        assert!(limiter.check(IP1, "alice").await);
        assert!(limiter.check(IP1, "alice").await);
        assert!(!limiter.check(IP1, "alice").await);
    }

    #[tokio::test]
    async fn tracks_limits_per_user_and_ip() {
        let limiter = LoginRateLimiter::new(1, Duration::from_secs(60));

        assert!(limiter.check(IP1, "alice").await);
        assert!(!limiter.check(IP1, "alice").await);
        // Different user on same IP
        assert!(limiter.check(IP1, "bob").await);
        // Same user from different IP
        assert!(limiter.check(IP2, "alice").await);
    }

    #[tokio::test]
    async fn allows_again_after_window_expires() {
        let limiter = LoginRateLimiter::new(1, Duration::from_millis(20));

        assert!(limiter.check(IP1, "alice").await);
        assert!(!limiter.check(IP1, "alice").await);

        tokio::time::sleep(Duration::from_millis(30)).await;
        assert!(limiter.check(IP1, "alice").await);
    }
}
