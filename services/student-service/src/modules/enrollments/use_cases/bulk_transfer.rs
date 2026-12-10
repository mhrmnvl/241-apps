use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::{
    BulkTransferEnrollmentInput, BulkTransferItemResultDto, BulkTransferResultDto, EnrollmentStatus,
};
use crate::modules::enrollments::repo::{self, RawEnrollmentRow, commands, queries, tx_queries};
use crate::modules::enrollments::use_cases::{
    CapacityRetry, capacity_retry_needed, check_capacity_in_tx, fetch_classroom_capacity,
};
use crate::state::StudentState;

struct TransferCandidate {
    id: Uuid,
    semester_id: Uuid,
    moving: bool,
}

enum BulkTransferAttempt {
    Done(Vec<BulkTransferItemResultDto>),
    Retry(CapacityRetry),
}

pub(crate) async fn execute(
    state: &StudentState,
    input: BulkTransferEnrollmentInput,
) -> Result<BulkTransferResultDto, AppError> {
    if input.enrollment_ids.is_empty() {
        return Err(AppError::bad_request(
            "At least one enrollmentId is required",
        ));
    }

    let pre_rows = queries::find_raw_by_ids(&state.pool, &input.enrollment_ids).await?;
    let (mut lock_semester, has_moving) = inspect_pre_rows(&pre_rows, input.target_classroom_id)?;
    let mut capacity = if has_moving {
        Some(fetch_classroom_capacity(state, input.target_classroom_id).await?)
    } else {
        None
    };

    for _ in 0..2 {
        match try_bulk_transfer_in_tx(state, lock_semester, capacity, &input).await? {
            BulkTransferAttempt::Done(results) => {
                let success_count = results.iter().filter(|r| r.success).count();
                let fail_count = results.len() - success_count;
                return Ok(BulkTransferResultDto {
                    results,
                    success_count,
                    fail_count,
                });
            }
            BulkTransferAttempt::Retry(retry) => {
                lock_semester = Some(retry.semester_id);
                if retry.need_capacity {
                    capacity =
                        Some(fetch_classroom_capacity(state, input.target_classroom_id).await?);
                }
            }
        }
    }

    Err(AppError::conflict(
        "CONCURRENT_MODIFICATION",
        "Enrollments changed concurrently, please retry",
    ))
}

async fn try_bulk_transfer_in_tx(
    state: &StudentState,
    lock_semester: Option<Uuid>,
    capacity: Option<i32>,
    input: &BulkTransferEnrollmentInput,
) -> Result<BulkTransferAttempt, AppError> {
    let mut tx = state.pool.begin().await?;
    if let Some(sem_id) = lock_semester
        && capacity.unwrap_or(0) > 0
    {
        repo::acquire_capacity_lock(&mut tx, input.target_classroom_id, sem_id).await?;
    }

    let locked = tx_queries::find_many_by_ids_for_update(&mut tx, &input.enrollment_ids).await?;
    let by_id: HashMap<Uuid, RawEnrollmentRow> =
        locked.into_iter().map(|row| (row.id, row)).collect();
    let (mut results, transferable) =
        partition_candidates(&input.enrollment_ids, &by_id, input.target_classroom_id)?;

    if let Some(semester_id) = single_semester(&transferable)? {
        let moving_count = unique_moving_count(&transferable);
        if moving_count > 0 {
            if let Some(retry) = capacity_retry_needed(capacity, lock_semester, semester_id) {
                tx.rollback().await?;
                return Ok(BulkTransferAttempt::Retry(retry));
            }
            check_capacity_in_tx(
                &mut tx,
                input.target_classroom_id,
                semester_id,
                capacity.unwrap_or(0),
                moving_count,
            )
            .await?;
        }
    }

    for item in transferable {
        commands::transfer_in_tx(
            &mut tx,
            item.id,
            input.target_classroom_id,
            input.note.as_deref(),
        )
        .await?;
        results.push(BulkTransferItemResultDto {
            id: item.id,
            success: true,
            error: None,
        });
    }
    tx.commit().await?;
    Ok(BulkTransferAttempt::Done(results))
}

fn inspect_pre_rows(
    rows: &[RawEnrollmentRow],
    target_classroom_id: Uuid,
) -> Result<(Option<Uuid>, bool), AppError> {
    let mut semesters = HashSet::new();
    let mut has_moving = false;
    for row in rows {
        if EnrollmentStatus::parse(&row.status)? == EnrollmentStatus::Active {
            semesters.insert(row.semester_id);
            if row.classroom_id != target_classroom_id {
                has_moving = true;
            }
        }
    }
    if semesters.len() > 1 {
        return Err(AppError::bad_request(
            "Cannot transfer enrollments from more than one semester at a time",
        ));
    }
    Ok((semesters.into_iter().next(), has_moving))
}

fn partition_candidates(
    ids: &[Uuid],
    by_id: &HashMap<Uuid, RawEnrollmentRow>,
    target_classroom_id: Uuid,
) -> Result<(Vec<BulkTransferItemResultDto>, Vec<TransferCandidate>), AppError> {
    let mut results = Vec::new();
    let mut transferable = Vec::new();
    for &id in ids {
        let Some(row) = by_id.get(&id) else {
            results.push(BulkTransferItemResultDto {
                id,
                success: false,
                error: Some(format!("Enrollment {id} not found")),
            });
            continue;
        };
        let status = EnrollmentStatus::parse(&row.status)?;
        if status != EnrollmentStatus::Active {
            results.push(BulkTransferItemResultDto {
                id,
                success: false,
                error: Some(format!("Cannot transfer: status is {status}")),
            });
            continue;
        }
        transferable.push(TransferCandidate {
            id,
            semester_id: row.semester_id,
            moving: row.classroom_id != target_classroom_id,
        });
    }
    Ok((results, transferable))
}

fn single_semester(items: &[TransferCandidate]) -> Result<Option<Uuid>, AppError> {
    let semesters: HashSet<Uuid> = items.iter().map(|t| t.semester_id).collect();
    if semesters.len() > 1 {
        return Err(AppError::bad_request(
            "Cannot transfer enrollments from more than one semester at a time",
        ));
    }
    Ok(semesters.into_iter().next())
}

fn unique_moving_count(items: &[TransferCandidate]) -> i64 {
    let moving_ids: HashSet<Uuid> = items
        .iter()
        .filter(|item| item.moving)
        .map(|item| item.id)
        .collect();
    i64::try_from(moving_ids.len()).unwrap_or(i64::MAX)
}
