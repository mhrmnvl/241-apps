use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde::de::DeserializeOwned;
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
    generation: u64,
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
                generation: 0,
            })),
        }
    }

    const fn enabled(&self) -> bool {
        !self.ttl.is_zero() && self.max_entries > 0
    }

    async fn get_raw_with_generation(&self, key: &str) -> (Option<Value>, u64) {
        let now = Instant::now();
        let mut state = self.state.lock().await;
        let generation = state.generation;
        if !self.enabled() {
            return (None, generation);
        }
        if let Some(entry) = state.entries.get(key) {
            if entry.expires_at > now {
                return (Some(entry.value.clone()), generation);
            }
            state.entries.remove(key);
        }
        (None, generation)
    }

    async fn insert_raw_if_generation(
        &self,
        key: String,
        value: Value,
        expected_generation: Option<u64>,
    ) {
        if !self.enabled() {
            return;
        }
        let now = Instant::now();
        let Some(expires_at) = now.checked_add(self.ttl) else {
            return;
        };
        let mut state = self.state.lock().await;
        if let Some(expected) = expected_generation
            && state.generation != expected
        {
            return;
        }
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
                expires_at,
                seq,
            },
        );
    }

    pub async fn get_json(&self, key: &str) -> Option<Value> {
        self.get_raw_with_generation(key).await.0
    }

    pub async fn insert_json(&self, key: String, value: Value) {
        self.insert_raw_if_generation(key, value, None).await;
    }

    pub async fn get_json_with_generation<T: DeserializeOwned>(
        &self,
        key: &str,
    ) -> (Option<T>, u64) {
        let (raw, generation) = self.get_raw_with_generation(key).await;
        let parsed = raw.and_then(|val| serde_json::from_value(val).ok());
        (parsed, generation)
    }

    pub async fn insert_json_if_generation<T: Serialize>(
        &self,
        key: String,
        value: &T,
        expected_generation: u64,
    ) {
        if let Ok(json) = serde_json::to_value(value) {
            self.insert_raw_if_generation(key, json, Some(expected_generation))
                .await;
        }
    }

    pub async fn get_or_load<T, E, F, Fut>(&self, key: String, loader: F) -> Result<T, E>
    where
        T: Serialize + DeserializeOwned,
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<T, E>>,
    {
        let (cached, generation) = self.get_json_with_generation::<T>(&key).await;
        if let Some(hit) = cached {
            return Ok(hit);
        }
        let value = loader().await?;
        self.insert_json_if_generation(key, &value, generation)
            .await;
        Ok(value)
    }

    pub async fn invalidate(&self) {
        let mut state = self.state.lock().await;
        state.entries.clear();
        state.generation = state.generation.wrapping_add(1);
    }
}
