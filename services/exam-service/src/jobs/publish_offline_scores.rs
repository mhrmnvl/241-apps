use std::sync::Arc;
use std::time::Duration;

use jiff::Timestamp;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::jobs::{SingleFlight, TickOutcome, run_guarded, run_loop};
use crate::modules::exam_offline::publish_pending_offline_scores;
use crate::state::ExamState;

pub const JOB_NAME: &str = "publish_offline_scores";

fn log_result(attempted: usize) {
    if attempted > 0 {
        tracing::info!(
            job = JOB_NAME,
            attempted,
            "processed offline score publications"
        );
    }
}

pub async fn run_once(state: &ExamState, flight: &SingleFlight) -> TickOutcome {
    run_guarded(
        JOB_NAME,
        flight,
        publish_pending_offline_scores(state, Timestamp::now()),
        log_result,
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
