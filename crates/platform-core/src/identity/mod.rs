mod parse;

use crate::config::PlatformConfig;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use tokio::sync::{Mutex, watch};
use uuid::Uuid;

use crate::error::AppError;
use crate::profiles::{ProfileBatchClient, ProfileName, ProfileView};
use crate::service_client::ServiceClient;

const NAMES_TTL: Duration = Duration::from_mins(10);
const NAMES_TIMEOUT: Duration = Duration::from_secs(1);
const NAMES_MAX_ENTRIES: usize = 2_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub user_id: String,
    pub username: String,
    pub session_id: String,
    pub roles: Vec<String>,
    pub permissions: Vec<String>,
}

#[async_trait]
pub trait IdentityPort: Send + Sync {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError>;

    async fn names(&self, _user_ids: &[Uuid]) -> HashMap<Uuid, String> {
        HashMap::new()
    }
}

#[derive(Debug, Clone)]
pub struct IdentityCacheConfig {
    pub ttl: Duration,
    pub timeout: Duration,
    pub max_entries: usize,
    pub max_concurrent: usize,
}

impl From<&PlatformConfig> for IdentityCacheConfig {
    fn from(platform: &PlatformConfig) -> Self {
        Self {
            ttl: platform.identity_cache_ttl,
            timeout: platform.identity_timeout,
            max_entries: platform.identity_cache_max_entries,
            max_concurrent: platform.identity_max_concurrent,
        }
    }
}

impl Default for IdentityCacheConfig {
    fn default() -> Self {
        Self {
            ttl: Duration::from_secs(30),
            timeout: Duration::from_secs(3),
            max_entries: 1_000,
            max_concurrent: 100,
        }
    }
}

type IdentityFetchResult = Result<Option<Identity>, AppError>;
type IdentityWatchRx = watch::Receiver<Option<IdentityFetchResult>>;
type IdentityWatchTx = watch::Sender<Option<IdentityFetchResult>>;

#[derive(Clone)]
struct CacheEntry {
    identity: Option<Identity>,
    expires_at: Instant,
}

#[derive(Default)]
struct InFlightState {
    cache: HashMap<String, CacheEntry>,
    in_flight: HashMap<String, IdentityWatchRx>,
}

struct IdentityInner {
    http: reqwest::Client,
    base_url: String,
    provisioning_token: String,
    config: IdentityCacheConfig,
    state: Mutex<InFlightState>,
}

pub struct HttpIdentityClient {
    inner: Arc<IdentityInner>,
    names: ProfileBatchClient<ProfileName>,
}

impl HttpIdentityClient {
    pub fn new(
        http: reqwest::Client,
        base_url: &str,
        provisioning_token: String,
        config: IdentityCacheConfig,
    ) -> Self {
        let names = ProfileBatchClient::new(
            ServiceClient::new(http.clone(), provisioning_token.clone(), NAMES_TIMEOUT),
            base_url.to_owned(),
            ProfileView::Names,
            NAMES_TTL,
            NAMES_MAX_ENTRIES,
        );
        Self {
            names,
            inner: Arc::new(IdentityInner {
                http,
                base_url: base_url.trim_end_matches('/').to_owned(),
                provisioning_token,
                config,
                state: Mutex::new(InFlightState::default()),
            }),
        }
    }
}

impl IdentityInner {
    async fn fetch_remote(&self, access_token: &str) -> IdentityFetchResult {
        parse::fetch_introspect(
            &self.http,
            &self.base_url,
            &self.provisioning_token,
            self.config.timeout,
            access_token,
        )
        .await
    }

    fn store_cache(&self, state: &mut InFlightState, key: String, identity: Option<Identity>) {
        if self.config.ttl.is_zero() || self.config.max_entries == 0 {
            return;
        }
        let now = Instant::now();
        state.cache.retain(|_, entry| entry.expires_at > now);
        while state.cache.len() >= self.config.max_entries {
            let oldest = state
                .cache
                .iter()
                .min_by_key(|(_, entry)| entry.expires_at)
                .map(|(k, _)| k.clone());
            let Some(oldest) = oldest else {
                break;
            };
            state.cache.remove(&oldest);
        }
        state.cache.insert(
            key,
            CacheEntry {
                identity,
                expires_at: now + self.config.ttl,
            },
        );
    }

    async fn complete_fetch(&self, key: String, access_token: String, tx: IdentityWatchTx) {
        let remote_result = self.fetch_remote(&access_token).await;
        {
            let mut guard = self.state.lock().await;
            if let Ok(ref identity) = remote_result {
                self.store_cache(&mut guard, key.clone(), identity.clone());
            }
            guard.in_flight.remove(&key);
        }
        let _ = tx.send(Some(remote_result));
    }

    async fn begin_lookup(
        self: &Arc<Self>,
        key: &str,
        access_token: &str,
    ) -> Result<LookupDecision, AppError> {
        let mut guard = self.state.lock().await;
        let now = Instant::now();
        if let Some(entry) = guard.cache.get(key)
            && entry.expires_at > now
        {
            return Ok(LookupDecision::Cached(entry.identity.clone()));
        }
        guard.cache.remove(key);
        if let Some(existing) = guard.in_flight.get(key) {
            return Ok(LookupDecision::Wait(existing.clone()));
        }
        if guard.in_flight.len() >= self.config.max_concurrent {
            return Err(AppError::service_unavailable("ACCESS_CHECK_BUSY"));
        }
        let (tx, rx) = watch::channel(None);
        guard.in_flight.insert(key.to_owned(), rx.clone());
        let inner = Arc::clone(self);
        let owned_key = key.to_owned();
        let owned_token = access_token.to_owned();
        tokio::spawn(async move {
            inner.complete_fetch(owned_key, owned_token, tx).await;
        });
        Ok(LookupDecision::Wait(rx))
    }
}

enum LookupDecision {
    Cached(Option<Identity>),
    Wait(IdentityWatchRx),
}

async fn wait_for_result(mut rx: IdentityWatchRx) -> IdentityFetchResult {
    loop {
        if let Some(res) = rx.borrow_and_update().clone() {
            return res;
        }
        if rx.changed().await.is_err() {
            return Err(AppError::service_unavailable("ACCESS_CHECK_FAILED"));
        }
    }
}

#[async_trait]
impl IdentityPort for HttpIdentityClient {
    async fn resolve(&self, access_token: &str) -> Result<Option<Identity>, AppError> {
        let key = parse::hash_token(access_token);
        match self.inner.begin_lookup(&key, access_token).await? {
            LookupDecision::Cached(identity) => Ok(identity),
            LookupDecision::Wait(rx) => wait_for_result(rx).await,
        }
    }

    async fn names(&self, user_ids: &[Uuid]) -> HashMap<Uuid, String> {
        let (found, failure) = self.names.find_available(user_ids).await;
        if let Some(failure) = failure {
            tracing::warn!(error = %failure.error, "names of people could not be loaded");
        }
        found.into_iter().map(|(id, row)| (id, row.name)).collect()
    }
}
