use std::collections::HashMap;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;
use uuid::Uuid;

use super::profile_lookup::ProfileSummary;

struct CacheEntry {
    profile: Option<ProfileSummary>,
    expires_at: Instant,
    seq: u64,
}

#[derive(Default)]
struct CacheState {
    entries: HashMap<Uuid, CacheEntry>,
    next_seq: u64,
}

pub(super) struct ProfileCache {
    ttl: Duration,
    max_entries: usize,
    state: Mutex<CacheState>,
}

impl ProfileCache {
    pub(super) fn new(ttl: Duration, max_entries: usize) -> Self {
        Self {
            ttl,
            max_entries,
            state: Mutex::new(CacheState::default()),
        }
    }

    fn enabled(&self) -> bool {
        !self.ttl.is_zero() && self.max_entries > 0
    }

    pub(super) async fn read_many(
        &self,
        unique: &[Uuid],
        out: &mut HashMap<Uuid, ProfileSummary>,
    ) -> Vec<Uuid> {
        if !self.enabled() {
            return unique.to_vec();
        }
        let now = Instant::now();
        let mut guard = self.state.lock().await;
        guard.entries.retain(|_, entry| entry.expires_at > now);
        let mut missing = Vec::new();
        for &id in unique {
            if let Some(entry) = guard.entries.get(&id) {
                if let Some(ref profile) = entry.profile {
                    out.insert(id, profile.clone());
                }
            } else {
                missing.push(id);
            }
        }
        missing
    }

    pub(super) async fn store_chunk(
        &self,
        chunk: &[Uuid],
        rows: Vec<ProfileSummary>,
        out: &mut HashMap<Uuid, ProfileSummary>,
    ) {
        let mut by_id: HashMap<Uuid, ProfileSummary> =
            rows.into_iter().map(|row| (row.user_id, row)).collect();
        if !self.enabled() {
            for &id in chunk {
                if let Some(profile) = by_id.remove(&id) {
                    out.insert(id, profile);
                }
            }
            return;
        }
        let now = Instant::now();
        let mut guard = self.state.lock().await;
        guard.entries.retain(|_, entry| entry.expires_at > now);
        for &id in chunk {
            let found = by_id.remove(&id);
            self.insert_locked(&mut guard, id, found.clone(), now);
            if let Some(profile) = found {
                out.insert(id, profile);
            }
        }
    }

    fn insert_locked(
        &self,
        state: &mut CacheState,
        user_id: Uuid,
        profile: Option<ProfileSummary>,
        now: Instant,
    ) {
        while !state.entries.contains_key(&user_id) && state.entries.len() >= self.max_entries {
            let oldest = state
                .entries
                .iter()
                .min_by_key(|(_, entry)| (entry.expires_at, entry.seq))
                .map(|(k, _)| *k);
            let Some(oldest) = oldest else {
                break;
            };
            state.entries.remove(&oldest);
        }
        let seq = state.next_seq;
        state.next_seq = state.next_seq.wrapping_add(1);
        state.entries.insert(
            user_id,
            CacheEntry {
                profile,
                expires_at: now + self.ttl,
                seq,
            },
        );
    }
}
