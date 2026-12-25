use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use uuid::Uuid;

use super::auth_scope::{
    PERM_SCORES_READ_ALL, ensure_can_read_assignment, has_permission, outside_class,
    readable_assignments,
};
use super::decorate_scores::decorate_scores;
use crate::modules::assessment::models_scores::StudentScoreDto;
use crate::modules::assessment::repo::{items, scores};
use crate::platform::enrollment_lookup::EnrollmentSearchQuery;
use crate::state::AssessmentState;

#[derive(Debug, Clone, Default)]
pub(crate) struct StudentScoreListFilter {
    pub enrollment: Option<Uuid>,
    pub assessment_item: Option<Uuid>,
    pub classroom: Option<Uuid>,
    pub semester: Option<Uuid>,
    pub student: Option<Uuid>,
}

async fn staff_read_scope(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    filter: &StudentScoreListFilter,
) -> Result<Option<Vec<Uuid>>, AppError> {
    if has_permission(user, PERM_SCORES_READ_ALL) {
        return Ok(None);
    }
    if let Some(item_id) = filter.assessment_item {
        let item = items::find_item_by_id(&state.pool, item_id)
            .await?
            .ok_or_else(outside_class)?;
        ensure_can_read_assignment(state, user, item.teaching_assignment_id).await?;
        return Ok(Some(vec![item.teaching_assignment_id]));
    }
    let (classroom_id, semester_id) = match (filter.enrollment, filter.classroom, filter.semester) {
        (Some(id), _, _) => {
            let enrollment = state
                .enrollments
                .find_summary(id)
                .await?
                .ok_or_else(outside_class)?;
            (enrollment.classroom_id, enrollment.semester_id)
        }
        (None, Some(classroom_id), Some(semester_id)) => (classroom_id, semester_id),
        _ => return Err(outside_class()),
    };
    readable_assignments(state, user, classroom_id, semester_id)
        .await
        .map(Some)
}

pub(crate) async fn list_staff_scores(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    filter: &StudentScoreListFilter,
    page: NormalizedPagination,
) -> Result<(Vec<StudentScoreDto>, i64), AppError> {
    let assignments = staff_read_scope(state, user, filter).await?;
    list_scores(state, filter, assignments.as_deref(), page).await
}

async fn list_scores(
    state: &AssessmentState,
    filter: &StudentScoreListFilter,
    assignments: Option<&[Uuid]>,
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
        assignments,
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
    list_scores(state, &filter, None, page).await
}

pub(crate) async fn get_score(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
) -> Result<StudentScoreDto, AppError> {
    let row = scores::find_score_by_id(&state.pool, id)
        .await?
        .ok_or_else(|| AppError::not_found("SCORE_NOT_FOUND"))?;
    ensure_can_read_assignment(state, user, row.item_teaching_assignment_id).await?;
    decorate_scores(state, vec![row])
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::internal("missing decorated student score"))
}
