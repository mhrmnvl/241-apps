use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use jiff::Timestamp;
use platform_core::service_client::ServiceClient;
use tokio::sync::{Mutex, watch};

use crate::platform::profile_lookup::ProfileLookupPort;
use crate::platform::school_snapshot::SchoolSnapshotPort;
use crate::platform::school_snapshot::fetch::{
    fetch_academic, fetch_employee, fetch_identity, fetch_student,
};
use crate::platform::school_snapshot::models::SchoolSnapshot;
use crate::platform::school_snapshot::store::SnapshotStore;
use crate::platform::{normalize_optional_url, normalize_required_url};

const DEFAULT_STALE_IF_ERROR_TTL: Duration = Duration::from_secs(3_600);

struct SnapshotInner {
    client: ServiceClient,
    identity_url: String,
    academic_url: Option<String>,
    employee_url: Option<String>,
    student_url: Option<String>,
    profile_lookup: Arc<dyn ProfileLookupPort>,
    ttl: Duration,
    stale_ttl: Duration,
    state: Mutex<SnapshotStore>,
}

enum LookupAction {
    Cached(Box<SchoolSnapshot>),
    Wait(watch::Receiver<Option<SchoolSnapshot>>),
}

impl SnapshotInner {
    async fn begin_or_join(self: &Arc<Self>) -> LookupAction {
        let mut guard = self.state.lock().await;
        let now = Instant::now();
        if let Some(until) = guard.fresh_until
            && until > now
            && let Some(ref cached) = guard.last_snapshot
        {
            return LookupAction::Cached(Box::new(cached.clone()));
        }
        if let Some(ref rx) = guard.in_flight {
            return LookupAction::Wait(rx.clone());
        }
        let (tx, rx) = watch::channel(None);
        guard.in_flight = Some(rx.clone());
        drop(guard);
        let inner = Arc::clone(self);
        tokio::spawn(async move {
            inner.complete_refresh(tx).await;
        });
        LookupAction::Wait(rx)
    }

    async fn complete_refresh(&self, tx: watch::Sender<Option<SchoolSnapshot>>) {
        let outcomes = tokio::join!(
            fetch_identity(&self.client, &self.identity_url),
            fetch_academic(&self.client, self.academic_url.as_deref()),
            fetch_employee(
                &self.client,
                self.employee_url.as_deref(),
                self.profile_lookup.as_ref()
            ),
            fetch_student(&self.client, self.student_url.as_deref()),
        );
        let now_mono = Instant::now();
        let now_utc = Timestamp::now();
        let mut guard = self.state.lock().await;
        let snapshot = guard.apply_refresh(outcomes, now_mono, now_utc, self.ttl, self.stale_ttl);
        guard.in_flight = None;
        let _ = tx.send(Some(snapshot));
    }

    async fn fallback_snapshot(
        &self,
        rx: &watch::Receiver<Option<SchoolSnapshot>>,
    ) -> SchoolSnapshot {
        let mut guard = self.state.lock().await;
        if guard
            .in_flight
            .as_ref()
            .is_some_and(|current| current.same_channel(rx))
        {
            guard.in_flight = None;
        }
        guard
            .last_snapshot
            .clone()
            .unwrap_or_else(|| SchoolSnapshot {
                identity: None,
                academic: None,
                employee: None,
                student: None,
                synced_at: Timestamp::now(),
            })
    }
}

pub struct HttpSchoolSnapshot {
    inner: Arc<SnapshotInner>,
}

impl HttpSchoolSnapshot {
    pub fn new(
        client: ServiceClient,
        identity_url: String,
        academic_url: Option<String>,
        employee_url: Option<String>,
        student_url: Option<String>,
        profile_lookup: Arc<dyn ProfileLookupPort>,
        ttl: Duration,
    ) -> Self {
        Self {
            inner: Arc::new(SnapshotInner {
                client,
                identity_url: normalize_required_url(identity_url),
                academic_url: normalize_optional_url(academic_url),
                employee_url: normalize_optional_url(employee_url),
                student_url: normalize_optional_url(student_url),
                profile_lookup,
                ttl,
                stale_ttl: DEFAULT_STALE_IF_ERROR_TTL,
                state: Mutex::new(SnapshotStore::default()),
            }),
        }
    }

    #[must_use]
    pub fn with_stale_ttl(self, stale_ttl: Duration) -> Self {
        let inner = &self.inner;
        Self {
            inner: Arc::new(SnapshotInner {
                client: inner.client.clone(),
                identity_url: inner.identity_url.clone(),
                academic_url: inner.academic_url.clone(),
                employee_url: inner.employee_url.clone(),
                student_url: inner.student_url.clone(),
                profile_lookup: Arc::clone(&inner.profile_lookup),
                ttl: inner.ttl,
                stale_ttl,
                state: Mutex::new(SnapshotStore::default()),
            }),
        }
    }
}

#[async_trait]
impl SchoolSnapshotPort for HttpSchoolSnapshot {
    async fn get_snapshot(&self) -> SchoolSnapshot {
        let mut rx = match self.inner.begin_or_join().await {
            LookupAction::Cached(snapshot) => return *snapshot,
            LookupAction::Wait(rx) => rx,
        };
        loop {
            if let Some(snapshot) = rx.borrow_and_update().clone() {
                return snapshot;
            }
            if rx.changed().await.is_err() {
                return self.inner.fallback_snapshot(&rx).await;
            }
        }
    }
}
