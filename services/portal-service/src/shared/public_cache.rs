use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::Value;
use tokio::sync::Mutex;

pub const DEFAULT_PUBLIC_CACHE_MAX_ENTRIES: usize = 512;

struct CacheEntry {
    value: Value,
    expires_at: Instant,
    seq: u64,
}

struct CacheState {
    entries: HashMap<String, CacheEntry>,
    next_seq: u64,
}

#[derive(Clone)]
pub struct PublicCache {
    ttl: Duration,
    max_entries: usize,
    state: Arc<Mutex<CacheState>>,
}

impl PublicCache {
    pub fn new(ttl: Duration, max_entries: usize) -> Self {
        Self {
            ttl,
            max_entries,
            state: Arc::new(Mutex::new(CacheState {
                entries: HashMap::new(),
                next_seq: 0,
            })),
        }
    }

    pub async fn get_json(&self, key: &str) -> Option<Value> {
        if self.ttl.is_zero() || self.max_entries == 0 {
            return None;
        }
        let now = Instant::now();
        let mut state = self.state.lock().await;
        if let Some(entry) = state.entries.get(key) {
            if entry.expires_at > now {
                return Some(entry.value.clone());
            }
            state.entries.remove(key);
        }
        None
    }

    pub async fn insert_json(&self, key: String, value: Value) {
        if self.ttl.is_zero() || self.max_entries == 0 {
            return;
        }
        let now = Instant::now();
        let mut state = self.state.lock().await;
        state.entries.retain(|_, entry| entry.expires_at > now);
        while !state.entries.contains_key(&key) && state.entries.len() >= self.max_entries {
            let oldest = state
                .entries
                .iter()
                .min_by_key(|(_, entry)| (entry.expires_at, entry.seq))
                .map(|(k, _)| k.clone());
            let Some(oldest) = oldest else {
                break;
            };
            state.entries.remove(&oldest);
        }
        let seq = state.next_seq;
        state.next_seq = state.next_seq.wrapping_add(1);
        state.entries.insert(
            key,
            CacheEntry {
                value,
                expires_at: now + self.ttl,
                seq,
            },
        );
    }

    pub async fn invalidate(&self) {
        let mut state = self.state.lock().await;
        state.entries.clear();
    }
}
