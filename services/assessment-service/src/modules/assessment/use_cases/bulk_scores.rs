use std::collections::{HashMap, HashSet};

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::modules::assessment::domain::assert_score_in_range;
use crate::modules::assessment::models_scores::StudentScoreBulkResultDto;
use crate::modules::assessment::repo::scores_bulk::BulkUpsertRecord;
use crate::modules::assessment::repo::{items, scores_bulk};
use crate::platform::enrollment_lookup::EnrollmentSummary;
use crate::shared::classroom_lock::ensure_classroom_unlocked;
use crate::state::AssessmentState;

const FORBIDDEN_ASSIGNED_MSG: &str =
    "You can only grade the classes you teach or the class you supervise";

pub(crate) async fn bulk_upsert(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    assessment_item_id: Uuid,
    records: Vec<BulkUpsertRecord>,
) -> Result<StudentScoreBulkResultDto, AppError> {
    let user_uuid = user.user_uuid()?;
    execute_bulk_upsert(state, assessment_item_id, records, None, Some(user_uuid)).await
}

pub(crate) async fn bulk_upsert_assigned(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    assessment_item_id: Uuid,
    records: Vec<BulkUpsertRecord>,
) -> Result<StudentScoreBulkResultDto, AppError> {
    let user_uuid = user.user_uuid()?;
    let employee_id = state
        .hr
        .find_employee_id_by_user_id(user_uuid)
        .await?
        .ok_or_else(|| AppError::forbidden(FORBIDDEN_ASSIGNED_MSG))?;

    let item = items::find_item_by_id(&state.pool, assessment_item_id).await?;
    let teaches = match &item {
        Some(found) => {
            state
                .academic
                .teaching_assignment_belongs_to(found.teaching_assignment_id, employee_id)
                .await?
        }
        None => false,
    };
    if teaches {
        return execute_bulk_upsert(state, assessment_item_id, records, None, Some(user_uuid))
            .await;
    }

    verify_supervises_all(state, employee_id, &records).await?;
    execute_bulk_upsert(
        state,
        assessment_item_id,
        records,
        Some(user_uuid),
        Some(user_uuid),
    )
    .await
}

async fn verify_supervises_all(
    state: &AssessmentState,
    employee_id: Uuid,
    records: &[BulkUpsertRecord],
) -> Result<(), AppError> {
    let ids: Vec<Uuid> = {
        let mut seen = HashSet::new();
        records
            .iter()
            .map(|r| r.enrollment_id)
            .filter(|id| seen.insert(*id))
            .collect()
    };
    let enrollments = state.enrollments.list_by_ids(&ids).await?;
    let by_id: HashMap<Uuid, &EnrollmentSummary> = enrollments.iter().map(|e| (e.id, e)).collect();
    let mut pairs = HashSet::new();
    for id in ids {
        let enr = by_id
            .get(&id)
            .copied()
            .ok_or_else(|| AppError::forbidden(FORBIDDEN_ASSIGNED_MSG))?;
        pairs.insert((enr.classroom_id, enr.semester_id));
    }
    for (classroom_id, semester_id) in pairs {
        if !state
            .academic
            .supervises_classroom(employee_id, classroom_id, semester_id)
            .await?
        {
            return Err(AppError::forbidden(FORBIDDEN_ASSIGNED_MSG));
        }
    }
    Ok(())
}

async fn validate_bulk_enrollments_and_scores(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
    max_score: f64,
    records: &[BulkUpsertRecord],
) -> Result<(), AppError> {
    let unique_ids: Vec<Uuid> = {
        let mut seen = HashSet::new();
        records
            .iter()
            .map(|r| r.enrollment_id)
            .filter(|id| seen.insert(*id))
            .collect()
    };
    let enrollments = state.enrollments.list_by_ids(&unique_ids).await?;
    if enrollments.len() != unique_ids.len() {
        return Err(AppError::bad_request(
            "Some enrollments were not found or are not active",
        ));
    }
    if enrollments.iter().any(|e| e.classroom_id != classroom_id) {
        return Err(AppError::bad_request(
            "Some enrollments do not belong to the assessment item classroom",
        ));
    }
    if enrollments.iter().any(|e| e.semester_id != semester_id) {
        return Err(AppError::bad_request(
            "Some enrollments do not belong to the assessment item semester",
        ));
    }
    for record in records {
        assert_score_in_range(record.score, max_score)?;
        if let PatchField::Set(adj) = record.adjusted_score {
            assert_score_in_range(Some(adj), max_score)?;
        }
    }
    Ok(())
}

async fn execute_bulk_upsert(
    state: &AssessmentState,
    assessment_item_id: Uuid,
    records: Vec<BulkUpsertRecord>,
    corrected_by_id: Option<Uuid>,
    adjusted_by_id: Option<Uuid>,
) -> Result<StudentScoreBulkResultDto, AppError> {
    if records.is_empty() {
        return Err(AppError::bad_request(
            "Minimal satu nilai santri harus dikirim",
        ));
    }
    let item = items::find_item_by_id(&state.pool, assessment_item_id)
        .await?
        .ok_or_else(|| AppError::bad_request("Assessment item not found"))?;
    let assignments = state
        .academic
        .list_teaching_assignments(&[item.teaching_assignment_id])
        .await?;
    let ta = assignments.first().ok_or_else(|| {
        AppError::bad_request("Teaching assignment for this assessment item could not be resolved")
    })?;
    ensure_classroom_unlocked(state, ta.classroom_id, ta.semester_id).await?;
    validate_bulk_enrollments_and_scores(
        state,
        ta.classroom_id,
        ta.semester_id,
        item.max_score,
        &records,
    )
    .await?;
    let saved = scores_bulk::bulk_upsert_scores_tx(
        &state.pool,
        item.id,
        &records,
        corrected_by_id,
        adjusted_by_id,
    )
    .await?;
    Ok(StudentScoreBulkResultDto { saved })
}
