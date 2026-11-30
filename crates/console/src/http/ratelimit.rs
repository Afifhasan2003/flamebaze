use std::collections::HashMap;
use std::time::{Duration, Instant};

pub struct RateLimiter {
    attempts: HashMap<String, (u32, Instant)>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            attempts: HashMap::new(),
        }
    }

    pub fn is_locked(&mut self, ip: &str) -> bool {
        if let Some((count, last_attempt)) = self.attempts.get(ip) {
            if *count >= 5 {
                if last_attempt.elapsed() < Duration::from_secs(60) {
                    return true;
                } else {
                    self.attempts.remove(ip);
                }
            }
        }
        false
    }

    pub fn record_failure(&mut self, ip: &str) {
        let entry = self
            .attempts
            .entry(ip.to_string())
            .or_insert((0, Instant::now()));
        entry.0 += 1;
        entry.1 = Instant::now();
    }

    pub fn reset(&mut self, ip: &str) {
        self.attempts.remove(ip);
    }
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}
