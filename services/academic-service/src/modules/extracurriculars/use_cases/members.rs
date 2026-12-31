use service_kit::access_control::assert_permissions;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::extracurriculars::domain::{
    SaveExtracurricularMembersInput, validate_enrollment_ids,
};
use crate::modules::extracurriculars::repo::{members, queries};
use crate::state::AcademicState;

pub(crate) async fn list_members(
    pool: &PgPool,
    extracurricular_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    if !queries::exists_active(pool, extracurricular_id).await? {
        return Err(AppError::not_found("EXTRACURRICULAR_NOT_FOUND"));
    }
    queries::list_members(pool, extracurricular_id, semester_id).await
}

pub(crate) async fn sync_members(
    state: &AcademicState,
    user: &AuthenticatedUser,
    extracurricular_id: Uuid,
    semester_id: Uuid,
    input: &SaveExtracurricularMembersInput,
) -> Result<Vec<Uuid>, AppError> {
    let unique_ids = validate_enrollment_ids(&input.enrollment_ids)?;
    let mut expected = validate_enrollment_ids(&input.expected_enrollment_ids)?;
    expected.sort_unstable();
    let has_full_manage = assert_permissions(user, &["extracurriculars.manage"]).is_ok();
    let required_supervisor = if has_full_manage {
        None
    } else {
        let supervisor_employee_id =
            queries::find_supervisor_employee_id(&state.pool, extracurricular_id)
                .await?
                .ok_or_else(|| AppError::not_found("EXTRACURRICULAR_NOT_FOUND"))?;
        let user_id = user.user_uuid()?;
        let employee_id = state
            .employee_lookup
            .find_employee_id_by_user_id(user_id)
            .await?;
        let Some(emp_id) = employee_id else {
            return Err(AppError::forbidden("EXTRACURRICULAR_MEMBERS_COACH_ONLY"));
        };
        if supervisor_employee_id != Some(emp_id) {
            return Err(AppError::forbidden("EXTRACURRICULAR_MEMBERS_COACH_ONLY"));
        }
        Some(emp_id)
    };

    members::sync_members_tx(
        &state.pool,
        extracurricular_id,
        semester_id,
        &unique_ids,
        &expected,
        required_supervisor,
    )
    .await
}
