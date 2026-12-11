pub mod activity_lifecycle;
pub mod finalize_due_sessions;
pub mod publish_offline_scores;
pub mod publish_scores;

use std::fmt::Display;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::MissedTickBehavior;

use crate::state::ExamState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickOutcome {
    Completed,
    Skipped,
    Failed,
}

#[derive(Debug, Default)]
pub struct SingleFlight {
    running: AtomicBool,
}

impl SingleFlight {
    pub const fn new() -> Self {
        Self {
            running: AtomicBool::new(false),
        }
    }

    pub fn try_acquire(&self) -> Option<SingleFlightGuard<'_>> {
        self.running
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .ok()
            .map(|_| SingleFlightGuard {
                flag: &self.running,
            })
    }
}

pub struct SingleFlightGuard<'a> {
    flag: &'a AtomicBool,
}

impl Drop for SingleFlightGuard<'_> {
    fn drop(&mut self) {
        self.flag.store(false, Ordering::Release);
    }
}

fn log_skipped(name: &'static str) {
    tracing::warn!(job = name, "skipping overlapping background job tick");
}

fn log_failed(name: &'static str, err: &dyn Display) {
    tracing::error!(job = name, error = %err, "background job tick failed");
}

pub(crate) async fn run_guarded<T, E, Fut, OnOk>(
    name: &'static str,
    flight: &SingleFlight,
    work: Fut,
    on_ok: OnOk,
) -> TickOutcome
where
    E: Display,
    Fut: Future<Output = Result<T, E>>,
    OnOk: FnOnce(T),
{
    let Some(_guard) = flight.try_acquire() else {
        log_skipped(name);
        return TickOutcome::Skipped;
    };
    match work.await {
        Ok(value) => {
            on_ok(value);
            TickOutcome::Completed
        }
        Err(err) => {
            log_failed(name, &err);
            TickOutcome::Failed
        }
    }
}

pub(crate) async fn run_loop<F, Fut>(
    name: &'static str,
    period: Duration,
    mut shutdown_rx: watch::Receiver<bool>,
    mut tick_fn: F,
) where
    F: FnMut() -> Fut,
    Fut: Future<Output = TickOutcome>,
{
    let mut ticker = tokio::time::interval(period);
    ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        if *shutdown_rx.borrow() {
            break;
        }
        tokio::select! {
            biased;
            res = shutdown_rx.changed() => {
                if res.is_err() || *shutdown_rx.borrow() {
                    break;
                }
            }
            _ = ticker.tick() => {
                let _ = tick_fn().await;
            }
        }
    }
    tracing::info!(job = name, "background job stopped");
}

pub fn spawn_all(
    state: ExamState,
    period: Duration,
    shutdown_rx: watch::Receiver<bool>,
) -> Vec<JoinHandle<()>> {
    vec![
        activity_lifecycle::spawn(state.clone(), period, shutdown_rx.clone()),
        finalize_due_sessions::spawn(state.clone(), period, shutdown_rx.clone()),
        publish_scores::spawn(state.clone(), period, shutdown_rx.clone()),
        publish_offline_scores::spawn(state, period, shutdown_rx),
    ]
}

pub async fn join_all(handles: Vec<JoinHandle<()>>) {
    for handle in handles {
        if let Err(err) = handle.await {
            tracing::error!(error = %err, "background job task terminated abnormally");
        }
    }
}
