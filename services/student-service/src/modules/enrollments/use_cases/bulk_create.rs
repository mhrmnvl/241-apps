use std::collections::{BTreeMap, HashMap, HashSet};

use platform_core::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::modules::enrollments::domain::{
    BulkCreateEnrollmentInput, BulkCreateResultDto, CreateEnrollmentInput, capacity_lock_key,
};
use crate::modules::enrollments::repo::{self, commands, tx_queries};
use crate::modules::enrollments::use_cases::check_capacity_in_tx;
use crate::state::StudentState;

struct ClassifiedBatch {
    to_create: Vec<CreateEnrollmentInput>,
    to_restore: Vec<(Uuid, CreateEnrollmentInput)>,
    skipped: Vec<Uuid>,
}

pub(crate) async fn execute(
    state: &StudentState,
    input: BulkCreateEnrollmentInput,
) -> Result<BulkCreateResultDto, AppError> {
    if input.enrollments.is_empty() {
        return Err(AppError::bad_request(
            "At least one enrollment item is required",
        ));
    }

    let capacities = fetch_capacities(state, &input.enrollments).await?;
    let lock_keys = sorted_lock_keys(&input.enrollments, &capacities);

    let mut tx = state.pool.begin().await?;
    repo::acquire_capacity_locks(&mut tx, &lock_keys).await?;

    let mut batch = classify_items(&mut tx, input.enrollments).await?;
    assert_batch_capacities(&mut tx, &batch, &capacities).await?;

    let mut created = 0usize;
    for (id, item) in batch.to_restore {
        if commands::restore_in_tx(&mut tx, id, item.classroom_id)
            .await?
            .is_some()
        {
            created += 1;
        } else {
            batch.skipped.push(item.student_id);
        }
    }
    for item in batch.to_create {
        if commands::insert_if_absent_in_tx(
            &mut tx,
            item.student_id,
            item.classroom_id,
            item.semester_id,
        )
        .await?
        {
            created += 1;
        } else {
            batch.skipped.push(item.student_id);
        }
    }

    tx.commit().await?;

    let errors = batch
        .skipped
        .iter()
        .map(|sid| format!("Student {sid} is already enrolled in this semester"))
        .collect();
    Ok(BulkCreateResultDto {
        created,
        skipped: batch.skipped.len(),
        errors,
    })
}

async fn fetch_capacities(
    state: &StudentState,
    items: &[CreateEnrollmentInput],
) -> Result<HashMap<Uuid, i32>, AppError> {
    let mut seen = HashSet::new();
    let mut capacities = HashMap::new();
    for item in items {
        if !seen.insert(item.classroom_id) {
            continue;
        }
        let capacity = state
            .academic_lookup
            .find_classroom_detail(item.classroom_id)
            .await?
            .map_or(0, |detail| detail.capacity);
        capacities.insert(item.classroom_id, capacity);
    }
    Ok(capacities)
}

fn sorted_lock_keys(
    items: &[CreateEnrollmentInput],
    capacities: &HashMap<Uuid, i32>,
) -> Vec<String> {
    let mut keys: Vec<String> = items
        .iter()
        .filter(|item| capacities.get(&item.classroom_id).copied().unwrap_or(0) > 0)
        .map(|item| capacity_lock_key(item.classroom_id, item.semester_id))
        .collect();
    keys.sort();
    keys.dedup();
    keys
}

async fn classify_items(
    tx: &mut Transaction<'_, Postgres>,
    items: Vec<CreateEnrollmentInput>,
) -> Result<ClassifiedBatch, AppError> {
    let mut seen_pairs = HashSet::new();
    let mut to_create = Vec::new();
    let mut to_restore = Vec::new();
    let mut skipped = Vec::new();

    for item in items {
        let pair = (item.student_id, item.semester_id);
        let duplicate = !seen_pairs.insert(pair)
            || tx_queries::find_live_duplicate_in_tx(tx, item.student_id, item.semester_id)
                .await?
                .is_some();
        if duplicate {
            skipped.push(item.student_id);
            continue;
        }
        if let Some(soft_deleted_id) =
            tx_queries::find_soft_deleted_in_tx(tx, item.student_id, item.semester_id).await?
        {
            to_restore.push((soft_deleted_id, item));
        } else {
            to_create.push(item);
        }
    }

    Ok(ClassifiedBatch {
        to_create,
        to_restore,
        skipped,
    })
}

async fn assert_batch_capacities(
    tx: &mut Transaction<'_, Postgres>,
    batch: &ClassifiedBatch,
    capacities: &HashMap<Uuid, i32>,
) -> Result<(), AppError> {
    let mut arriving: BTreeMap<(Uuid, Uuid), i64> = BTreeMap::new();
    for item in batch
        .to_create
        .iter()
        .chain(batch.to_restore.iter().map(|(_, item)| item))
    {
        *arriving
            .entry((item.classroom_id, item.semester_id))
            .or_insert(0) += 1;
    }
    for ((classroom_id, semester_id), incoming) in arriving {
        let capacity = capacities.get(&classroom_id).copied().unwrap_or(0);
        check_capacity_in_tx(tx, classroom_id, semester_id, capacity, incoming).await?;
    }
    Ok(())
}
