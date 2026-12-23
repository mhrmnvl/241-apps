use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use uuid::Uuid;

use super::decorate_scores::decorate_scores;
use crate::modules::assessment::models_scores::StudentScoreDto;
use crate::modules::assessment::repo::scores;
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
