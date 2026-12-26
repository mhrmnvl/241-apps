use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;

struct CacheEntry<V> {
    value: V,
    expires_at: Instant,
    seq: u64,
}

struct CacheState<K, V> {
    entries: HashMap<K, CacheEntry<V>>,
    next_seq: u64,
}

pub struct TtlCache<K, V> {
    ttl: Duration,
    max_entries: usize,
    state: Mutex<CacheState<K, V>>,
}

impl<K, V> TtlCache<K, V>
where
    K: Eq + Hash + Clone,
    V: Clone,
{
    pub fn new(ttl: Duration, max_entries: usize) -> Self {
        Self {
            ttl,
            max_entries,
            state: Mutex::new(CacheState {
                entries: HashMap::new(),
                next_seq: 0,
            }),
        }
    }

    const fn enabled(&self) -> bool {
        !self.ttl.is_zero() && self.max_entries > 0
    }

    pub async fn get(&self, key: &K) -> Option<V> {
        if !self.enabled() {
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

    pub async fn get_or_fetch<E>(
        &self,
        key: K,
        fetch: impl Future<Output = Result<V, E>>,
    ) -> Result<V, E> {
        if let Some(kept) = self.get(&key).await {
            return Ok(kept);
        }
        let fetched = fetch.await?;
        self.insert(key, fetched.clone()).await;
        Ok(fetched)
    }

    pub async fn get_many(&self, keys: &[K]) -> (HashMap<K, V>, Vec<K>) {
        let mut seen = HashSet::with_capacity(keys.len());
        if !self.enabled() {
            let missing = keys
                .iter()
                .filter(|key| seen.insert(*key))
                .cloned()
                .collect();
            return (HashMap::new(), missing);
        }
        let mut hits = HashMap::new();
        let mut missing = Vec::new();
        let now = Instant::now();
        let mut state = self.state.lock().await;
        state.entries.retain(|_, entry| entry.expires_at > now);
        for key in keys {
            if !seen.insert(key) {
                continue;
            }
            if let Some(entry) = state.entries.get(key) {
                hits.insert(key.clone(), entry.value.clone());
            } else {
                missing.push(key.clone());
            }
        }
        drop(state);
        (hits, missing)
    }

    pub async fn insert(&self, key: K, value: V) {
        if !self.enabled() {
            return;
        }
        let now = Instant::now();
        let Some(expires_at) = now.checked_add(self.ttl) else {
            return;
        };
        let mut state = self.state.lock().await;
        state.entries.retain(|_, entry| entry.expires_at > now);
        self.insert_locked(&mut state, key, value, expires_at);
    }

    pub async fn insert_many(&self, items: Vec<(K, V)>) {
        if !self.enabled() || items.is_empty() {
            return;
        }
        let now = Instant::now();
        let Some(expires_at) = now.checked_add(self.ttl) else {
            return;
        };
        let mut state = self.state.lock().await;
        state.entries.retain(|_, entry| entry.expires_at > now);
        for (key, value) in items {
            self.insert_locked(&mut state, key, value, expires_at);
        }
    }

    pub async fn invalidate(&self, key: &K) {
        self.state.lock().await.entries.remove(key);
    }

    pub async fn clear(&self) {
        self.state.lock().await.entries.clear();
    }

    fn insert_locked(&self, state: &mut CacheState<K, V>, key: K, value: V, expires_at: Instant) {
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
}
