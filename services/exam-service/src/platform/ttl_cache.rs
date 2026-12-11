use std::collections::HashMap;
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

impl<K, V> Default for CacheState<K, V> {
    fn default() -> Self {
        Self {
            entries: HashMap::new(),
            next_seq: 0,
        }
    }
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
            state: Mutex::new(CacheState::default()),
        }
    }

    fn enabled(&self) -> bool {
        !self.ttl.is_zero() && self.max_entries > 0
    }

    pub async fn get(&self, key: &K) -> Option<V> {
        if !self.enabled() {
            return None;
        }
        let now = Instant::now();
        let mut guard = self.state.lock().await;
        if let Some(entry) = guard.entries.get(key) {
            if entry.expires_at > now {
                return Some(entry.value.clone());
            }
            guard.entries.remove(key);
        }
        None
    }

    pub async fn insert(&self, key: K, value: V) {
        if !self.enabled() {
            return;
        }
        let now = Instant::now();
        let mut guard = self.state.lock().await;
        guard.entries.retain(|_, entry| entry.expires_at > now);
        while !guard.entries.contains_key(&key) && guard.entries.len() >= self.max_entries {
            let oldest = guard
                .entries
                .iter()
                .min_by_key(|(_, entry)| (entry.expires_at, entry.seq))
                .map(|(k, _)| k.clone());
            let Some(oldest) = oldest else {
                break;
            };
            guard.entries.remove(&oldest);
        }
        let seq = guard.next_seq;
        guard.next_seq = guard.next_seq.wrapping_add(1);
        guard.entries.insert(
            key,
            CacheEntry {
                value,
                expires_at: now + self.ttl,
                seq,
            },
        );
    }

    pub async fn invalidate(&self, key: &K) {
        let mut guard = self.state.lock().await;
        guard.entries.remove(key);
    }

    pub async fn clear(&self) {
        let mut guard = self.state.lock().await;
        guard.entries.clear();
    }
}
