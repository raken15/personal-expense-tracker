use std::{
    collections::HashMap,
    net::IpAddr,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use uuid::Uuid;

const WINDOW: Duration = Duration::from_secs(60);
const MAX_TRACKED_KEYS: usize = 10_000;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum BucketKind {
    Requests,
    Writes,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
enum Key {
    Ip(IpAddr, BucketKind),
    User(Uuid, BucketKind),
}

#[derive(Clone, Copy)]
struct Bucket {
    started_at: Instant,
    count: u32,
}

#[derive(Default)]
struct State {
    buckets: HashMap<Key, Bucket>,
    last_cleanup: Option<Instant>,
}

#[derive(Clone, Default)]
pub struct RateLimiter {
    state: Arc<Mutex<State>>,
}

impl RateLimiter {
    pub fn check_ip(
        &self,
        peer: IpAddr,
        is_write: bool,
        request_limit: u32,
        write_limit: u32,
    ) -> Option<u64> {
        self.check(Key::Ip(peer, BucketKind::Requests), request_limit)
            .or_else(|| {
                is_write
                    .then(|| self.check(Key::Ip(peer, BucketKind::Writes), write_limit))
                    .flatten()
            })
    }

    pub fn check_user(
        &self,
        user_id: Uuid,
        is_write: bool,
        request_limit: u32,
        write_limit: u32,
    ) -> Option<u64> {
        self.check(Key::User(user_id, BucketKind::Requests), request_limit)
            .or_else(|| {
                is_write
                    .then(|| self.check(Key::User(user_id, BucketKind::Writes), write_limit))
                    .flatten()
            })
    }

    fn check(&self, key: Key, limit: u32) -> Option<u64> {
        let now = Instant::now();
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if state
            .last_cleanup
            .is_none_or(|last| now.duration_since(last) >= WINDOW)
        {
            state
                .buckets
                .retain(|_, bucket| now.duration_since(bucket.started_at) < WINDOW);
            state.last_cleanup = Some(now);
        }
        if !state.buckets.contains_key(&key) && state.buckets.len() >= MAX_TRACKED_KEYS {
            return Some(WINDOW.as_secs());
        }
        let bucket = state.buckets.entry(key).or_insert(Bucket {
            started_at: now,
            count: 0,
        });
        if now.duration_since(bucket.started_at) >= WINDOW {
            bucket.started_at = now;
            bucket.count = 0;
        }
        if bucket.count >= limit {
            let remaining = WINDOW.saturating_sub(now.duration_since(bucket.started_at));
            return Some(remaining.as_secs().max(1));
        }
        bucket.count += 1;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_separate_ip_and_account_quotas() {
        let limiter = RateLimiter::default();
        let peer = "127.0.0.1".parse().unwrap();
        let user = Uuid::new_v4();
        assert_eq!(limiter.check_ip(peer, false, 1, 1), None);
        assert!(limiter.check_ip(peer, false, 1, 1).is_some());
        assert_eq!(limiter.check_user(user, false, 1, 1), None);
        assert!(limiter.check_user(user, false, 1, 1).is_some());
        let other_peer = "127.0.0.2".parse().unwrap();
        assert_eq!(limiter.check_ip(other_peer, true, 1, 1), None);
    }

    #[test]
    fn enforces_the_separate_write_quota() {
        let limiter = RateLimiter::default();
        let user = Uuid::new_v4();
        assert_eq!(limiter.check_user(user, false, 5, 1), None);
        assert_eq!(limiter.check_user(user, true, 5, 1), None);
        assert!(limiter.check_user(user, true, 5, 1).is_some());
    }
}
