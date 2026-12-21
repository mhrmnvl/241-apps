use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use platform_core::patch::PatchField;
use uuid::Uuid;

use super::decorate_scores::decorate_scores;
use crate::modules::assessment::domain::assert_score_in_range;
use crate::modules::assessment::models_scores::StudentScoreDto;
use crate::modules::assessment::repo::scores_bulk::ExistingScoreState;
use crate::modules::assessment::repo::{items, scores, scores_bulk};
use crate::platform::enrollment_lookup::EnrollmentSearchQuery;
use crate::shared::classroom_lock::ensure_enrollments_unlocked;
use crate::state::AssessmentState;

#[derive(Debug, Clone, Default)]
pub(crate) struct StudentScoreListFilter {
    pub enrollment: Option<Uuid>,
    pub assessment_item: Option<Uuid>,
    pub classroom: Option<Uuid>,
    pub semester: Option<Uuid>,
    pub student: Option<Uuid>,
}

pub(crate) async fn list_scores(
    state: &AssessmentState,
    filter: &StudentScoreListFilter,
    page: NormalizedPagination,
) -> Result<(Vec<StudentScoreDto>, i64), AppError> {
    let scoped =
        filter.classroom.is_some() || filter.semester.is_some() || filter.student.is_some();
    let scoped_ids = if scoped {
        let rows = state
            .enrollments
            .search(&EnrollmentSearchQuery {
                student_id: filter.student,
                classroom_id: filter.classroom,
                semester_id: filter.semester,
                limit: None,
            })
            .await?;
        Some(rows.into_iter().map(|row| row.id).collect::<Vec<_>>())
    } else {
        None
    };
    let effective = scores::resolve_enrollment_filter(filter.enrollment, scoped_ids.as_deref());
    let (rows, total) = scores::find_scores_page(
        &state.pool,
        filter.assessment_item,
        effective.as_deref(),
        page,
    )
    .await?;
    let decorated = decorate_scores(state, rows).await?;
    Ok((decorated, total))
}

pub(crate) async fn list_my_scores(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    mut filter: StudentScoreListFilter,
    page: NormalizedPagination,
) -> Result<(Vec<StudentScoreDto>, i64), AppError> {
    let user_uuid = user.user_uuid()?;
    let Some(student_id) = state.students.find_student_id_by_user_id(user_uuid).await? else {
        return Ok((Vec::new(), 0));
    };
    filter.student = Some(student_id);
    list_scores(state, &filter, page).await
}

pub(crate) async fn get_score(
    state: &AssessmentState,
    id: Uuid,
) -> Result<StudentScoreDto, AppError> {
    let row = scores::find_score_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found(format!("StudentScore {id} not found")))?;
    decorate_scores(state, vec![row])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::internal("missing decorated student score"))
}

async fn verify_enrollment_classroom(
    state: &AssessmentState,
    enrollment_id: Uuid,
    teaching_assignment_id: Uuid,
) -> Result<(), AppError> {
    let enrollment = state.enrollments.find_summary(enrollment_id).await?;
    let Some(enr) = enrollment.filter(|e| e.status.as_deref() == Some("ACTIVE")) else {
        return Err(AppError::bad_request(
            "Enrollment not found or is not active",
        ));
    };
    let assignments = state
        .academic
        .list_teaching_assignments(&[teaching_assignment_id])
        .await?;
    let Some(ta) = assignments.first() else {
        return Err(AppError::bad_request(
            "Teaching assignment for this assessment item could not be resolved",
        ));
    };
    if enr.classroom_id != ta.classroom_id {
        return Err(AppError::bad_request(
            "Student enrollment classroom does not match assessment item classroom",
        ));
    }
    if enr.semester_id != ta.semester_id {
        return Err(AppError::bad_request(
            "Student enrollment semester does not match assessment item semester",
        ));
    }
    Ok(())
}

pub(crate) async fn create_score(
    state: &AssessmentState,
    enrollment_id: Uuid,
    assessment_item_id: Uuid,
    score: Option<f64>,
    note: Option<String>,
) -> Result<StudentScoreDto, AppError> {
    let item = items::find_item_by_id(&state.pool, assessment_item_id)
        .await?
        .ok_or_else(|| AppError::bad_request("Assessment item not found"))?;
    assert_score_in_range(score, item.max_score)?;
    verify_enrollment_classroom(state, enrollment_id, item.teaching_assignment_id).await?;
    ensure_enrollments_unlocked(state, &[enrollment_id]).await?;
    let row = match scores_bulk::find_existing_pair(&state.pool, enrollment_id, assessment_item_id)
        .await?
    {
        ExistingScoreState::Active => {
            return Err(AppError::conflict(
                "DUPLICATE_RECORD",
                "Score already exists for this enrollment and assessment",
            ));
        }
        ExistingScoreState::SoftDeleted(existing_id) => {
            scores_bulk::restore_score(&state.pool, existing_id, score, note.as_deref()).await?
        }
        ExistingScoreState::Missing => {
            scores_bulk::insert_score(
                &state.pool,
                enrollment_id,
                assessment_item_id,
                score,
                note.as_deref(),
            )
            .await?
        }
    };
    decorate_scores(state, vec![row])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::internal("missing created student score"))
}

pub(crate) async fn update_score(
    state: &AssessmentState,
    id: Uuid,
    score: PatchField<f64>,
    note: PatchField<String>,
) -> Result<StudentScoreDto, AppError> {
    let existing = scores::find_score_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found(format!("StudentScore {id} not found")))?;
    ensure_enrollments_unlocked(state, &[existing.enrollment_id]).await?;
    if let PatchField::Set(val) = score {
        assert_score_in_range(Some(val), existing.item_max_score)?;
    }
    let updated = scores_bulk::update_score(&state.pool, id, score, note)
        .await?
        .ok_or_else(|| AppError::not_found(format!("StudentScore {id} not found")))?;
    decorate_scores(state, vec![updated])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::internal("missing updated student score"))
}

pub(crate) async fn delete_score(state: &AssessmentState, id: Uuid) -> Result<(), AppError> {
    let existing = scores::find_score_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found(format!("StudentScore {id} not found")))?;
    ensure_enrollments_unlocked(state, &[existing.enrollment_id]).await?;
    if !scores_bulk::soft_delete_score(&state.pool, id).await? {
        return Err(AppError::not_found(format!("StudentScore {id} not found")));
    }
    Ok(())
}
