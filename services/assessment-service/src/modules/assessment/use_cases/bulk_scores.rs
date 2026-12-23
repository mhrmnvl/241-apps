use std::collections::{HashMap, HashSet};

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::assessment::models_scores::StudentScoreBulkResultDto;
use crate::modules::assessment::repo::items;
use crate::modules::assessment::score_writer::{ScoreRow, ScoreSource, write_scores_tx};
use crate::platform::enrollment_lookup::EnrollmentSummary;
use crate::shared::classroom_lock::load_class_scope;
use crate::state::AssessmentState;

const FORBIDDEN_ASSIGNED_MSG: &str =
    "Anda hanya dapat menilai kelas yang Anda ajar atau kelas yang Anda walikan";

pub(crate) async fn bulk_upsert(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    assessment_item_id: Uuid,
    records: Vec<ScoreRow>,
) -> Result<StudentScoreBulkResultDto, AppError> {
    let user_uuid = user.user_uuid()?;
    execute_bulk_upsert(
        state,
        assessment_item_id,
        &records,
        ScoreSource::Admin,
        user_uuid,
    )
    .await
}

pub(crate) async fn bulk_upsert_assigned(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    assessment_item_id: Uuid,
    records: Vec<ScoreRow>,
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
        return execute_bulk_upsert(
            state,
            assessment_item_id,
            &records,
            ScoreSource::Teacher,
            user_uuid,
        )
        .await;
    }

    verify_supervises_all(state, employee_id, &records).await?;
    execute_bulk_upsert(
        state,
        assessment_item_id,
        &records,
        ScoreSource::Supervisor,
        user_uuid,
    )
    .await
}

async fn verify_supervises_all(
    state: &AssessmentState,
    employee_id: Uuid,
    records: &[ScoreRow],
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

async fn execute_bulk_upsert(
    state: &AssessmentState,
    assessment_item_id: Uuid,
    records: &[ScoreRow],
    source: ScoreSource,
    actor_id: Uuid,
) -> Result<StudentScoreBulkResultDto, AppError> {
    if records.is_empty() {
        return Err(AppError::bad_request(
            "Minimal satu nilai santri harus dikirim",
        ));
    }
    let item = items::find_item_by_id(&state.pool, assessment_item_id)
        .await?
        .ok_or_else(|| AppError::bad_request("Komponen penilaian tidak ditemukan"))?;
    let assignments = state
        .academic
        .list_teaching_assignments(&[item.teaching_assignment_id])
        .await?;
    let ta = assignments.first().ok_or_else(|| {
        AppError::bad_request("Penugasan mengajar untuk penilaian ini tidak ditemukan")
    })?;
    let class =
        load_class_scope(state.enrollments.as_ref(), ta.classroom_id, ta.semester_id).await?;
    let mut tx = state.pool.begin().await?;
    let saved = write_scores_tx(&mut tx, &class, item.id, source, Some(actor_id), records).await?;
    tx.commit().await?;
    Ok(StudentScoreBulkResultDto {
        saved: i64::try_from(saved).unwrap_or(i64::MAX),
    })
}
