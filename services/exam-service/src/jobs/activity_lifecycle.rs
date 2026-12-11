use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::jobs::{SingleFlight, TickOutcome, run_guarded, run_loop};
use crate::modules::exam_activities::{AdvanceResult, advance_activity_statuses};
use crate::state::ExamState;

pub const JOB_NAME: &str = "activity_lifecycle";

fn log_result(res: &AdvanceResult) {
    if !res.opened.is_empty() || !res.closed.is_empty() || !res.blocked.is_empty() {
        tracing::info!(
            job = JOB_NAME,
            opened = res.opened.len(),
            closed = res.closed.len(),
            blocked = res.blocked.len(),
            "advanced exam activity statuses"
        );
    }
}

pub async fn run_once(state: &ExamState, flight: &SingleFlight) -> TickOutcome {
    run_guarded(
        JOB_NAME,
        flight,
        advance_activity_statuses(state, Timestamp::now()),
        |res| log_result(&res),
    )
    .await
}

pub fn spawn(
    state: ExamState,
    period: Duration,
    shutdown_rx: watch::Receiver<bool>,
) -> JoinHandle<()> {
    let flight = Arc::new(SingleFlight::new());
    tokio::spawn(async move {
        run_loop(JOB_NAME, period, shutdown_rx, || {
            let state = state.clone();
            let flight = Arc::clone(&flight);
            async move { run_once(&state, &flight).await }
        })
        .await;
    })
}
