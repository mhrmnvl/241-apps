use chrono::{DateTime, SubsecRound, Utc};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_offline::domain::{
    OFFLINE_PUBLISH_BATCH, OFFLINE_PUBLISH_MAX_ROUNDS, OfflineResult,
};
use crate::modules::exam_offline::repo::publications::{find_candidates, mark_failed, mark_sent};
use crate::platform::assessment::PublishOutcome;
use crate::state::ExamState;

use super::publish_payload::{PrepareError, build_offline_payload};

const TRANSIENT_PREPARE_MSG: &str = "Data nilai tidak bisa dilengkapi, coba lagi nanti";

async fn record_failure(
    state: &ExamState,
    result: &OfflineResult,
    at: DateTime<Utc>,
    reason: &str,
    permanent: bool,
) {
    if let Err(err) = mark_failed(
        &state.pool,
        result.id,
        at,
        reason,
        permanent,
        result.entered_at,
    )
    .await
    {
        tracing::error!(result_id = %result.id, error = %err, "failed to record offline publish failure");
    }
}

async fn apply_outcome(
    state: &ExamState,
    result: &OfflineResult,
    now: DateTime<Utc>,
    outcome: PublishOutcome,
) {
    match outcome {
        PublishOutcome::Sent => {
            if let Err(err) = mark_sent(&state.pool, result.id, now, result.entered_at).await {
                tracing::error!(result_id = %result.id, error = %err, "failed to mark offline score sent");
            }
        }
        PublishOutcome::Retry(reason) => record_failure(state, result, now, &reason, false).await,
        PublishOutcome::Rejected(reason) => record_failure(state, result, now, &reason, true).await,
    }
}

async fn publish_one(state: &ExamState, result: &OfflineResult, now: DateTime<Utc>) {
    let payload = match build_offline_payload(state, result).await {
        Ok(p) => p,
        Err(PrepareError::Permanent(reason)) => {
            record_failure(state, result, now, reason, true).await;
            return;
        }
        Err(PrepareError::Transient(detail)) => {
            tracing::error!(result_id = %result.id, error = %detail, "offline score payload preparation failed");
            record_failure(state, result, now, TRANSIENT_PREPARE_MSG, false).await;
            return;
        }
    };
    let outcome = state.score_publisher.publish(&payload).await;
    apply_outcome(state, result, now, outcome).await;
}

pub async fn publish_pending_offline_scores(
    state: &ExamState,
    now: DateTime<Utc>,
) -> Result<usize, ExamError> {
    let at = now.trunc_subsecs(6);
    let mut seen: Vec<Uuid> = Vec::new();
    let mut attempted = 0_usize;
    let batch_limit = usize::try_from(OFFLINE_PUBLISH_BATCH).unwrap_or(50);
    for _ in 0..OFFLINE_PUBLISH_MAX_ROUNDS {
        let batch = find_candidates(&state.pool, at, OFFLINE_PUBLISH_BATCH, &seen).await?;
        let batch_len = batch.len();
        for row in &batch {
            seen.push(row.id);
            attempted += 1;
            publish_one(state, row, at).await;
        }
        if batch_len < batch_limit {
            break;
        }
    }
    Ok(attempted)
}
