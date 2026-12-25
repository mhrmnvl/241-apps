use std::time::{Duration, Instant};

use jiff::Timestamp;

use crate::platform::school_snapshot::fetch::SliceOutcome;
use crate::platform::school_snapshot::models::{
    SchoolAcademicSnapshot, SchoolEmployeeSnapshot, SchoolIdentitySnapshot, SchoolSnapshot,
    SchoolStudentSnapshot,
};

pub(super) struct CachedSlice<T> {
    pub value: Option<T>,
    pub fetched_at_mono: Instant,
    pub fetched_at_utc: Timestamp,
}

struct SliceResolution<T> {
    value: Option<T>,
    degraded: bool,
    fresh_now: bool,
    slice_utc: Option<Timestamp>,
}

#[derive(Default)]
pub(super) struct SnapshotStore {
    pub fresh_until: Option<Instant>,
    pub identity: Option<CachedSlice<SchoolIdentitySnapshot>>,
    pub academic: Option<CachedSlice<SchoolAcademicSnapshot>>,
    pub employee: Option<CachedSlice<SchoolEmployeeSnapshot>>,
    pub student: Option<CachedSlice<SchoolStudentSnapshot>>,
    pub last_snapshot: Option<SchoolSnapshot>,
    pub in_flight: Option<tokio::sync::watch::Receiver<Option<SchoolSnapshot>>>,
}

pub(super) type SliceBatch = (
    SliceOutcome<SchoolIdentitySnapshot>,
    SliceOutcome<SchoolAcademicSnapshot>,
    SliceOutcome<SchoolEmployeeSnapshot>,
    SliceOutcome<SchoolStudentSnapshot>,
);

fn resolve_slice<T: Clone>(
    slot: &mut Option<CachedSlice<T>>,
    outcome: SliceOutcome<T>,
    now_mono: Instant,
    now_utc: Timestamp,
    stale_ttl: Duration,
) -> SliceResolution<T> {
    match outcome {
        SliceOutcome::Disabled => {
            *slot = None;
            SliceResolution {
                value: None,
                degraded: false,
                fresh_now: false,
                slice_utc: None,
            }
        }
        SliceOutcome::Fresh(value) => {
            *slot = Some(CachedSlice {
                value: value.clone(),
                fetched_at_mono: now_mono,
                fetched_at_utc: now_utc,
            });
            SliceResolution {
                value,
                degraded: false,
                fresh_now: true,
                slice_utc: Some(now_utc),
            }
        }
        SliceOutcome::Degraded(fallback) => {
            if let Some(cached) = slot.as_ref()
                && now_mono.saturating_duration_since(cached.fetched_at_mono) <= stale_ttl
            {
                return SliceResolution {
                    value: cached.value.clone(),
                    degraded: true,
                    fresh_now: false,
                    slice_utc: Some(cached.fetched_at_utc),
                };
            }
            *slot = None;
            SliceResolution {
                value: fallback,
                degraded: true,
                fresh_now: false,
                slice_utc: None,
            }
        }
    }
}

impl SnapshotStore {
    pub(super) fn apply_refresh(
        &mut self,
        outcomes: SliceBatch,
        now_mono: Instant,
        now_utc: Timestamp,
        ttl: Duration,
        stale_ttl: Duration,
    ) -> SchoolSnapshot {
        let id = resolve_slice(&mut self.identity, outcomes.0, now_mono, now_utc, stale_ttl);
        let ac = resolve_slice(&mut self.academic, outcomes.1, now_mono, now_utc, stale_ttl);
        let employee = resolve_slice(&mut self.employee, outcomes.2, now_mono, now_utc, stale_ttl);
        let st = resolve_slice(&mut self.student, outcomes.3, now_mono, now_utc, stale_ttl);

        let any_degraded = id.degraded || ac.degraded || employee.degraded || st.degraded;
        let any_fresh = id.fresh_now || ac.fresh_now || employee.fresh_now || st.fresh_now;
        let synced_at = if any_fresh {
            now_utc
        } else {
            [id.slice_utc, ac.slice_utc, employee.slice_utc, st.slice_utc]
                .into_iter()
                .flatten()
                .max()
                .unwrap_or(now_utc)
        };

        let snapshot = SchoolSnapshot {
            identity: id.value,
            academic: ac.value,
            employee: employee.value,
            student: st.value,
            synced_at,
        };
        self.fresh_until = if any_degraded || ttl.is_zero() {
            None
        } else {
            now_mono.checked_add(ttl)
        };
        self.last_snapshot = Some(snapshot.clone());
        snapshot
    }
}
