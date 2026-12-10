use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::extracurriculars::domain::validate_enrollment_ids;
use crate::modules::extracurriculars::repo::{members, queries};
use crate::state::AcademicState;

pub(crate) async fn list_members(
    pool: &PgPool,
    extracurricular_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<Uuid>, AppError> {
    if !queries::exists_active(pool, extracurricular_id).await? {
        return Err(AppError::not_found("Ekstrakurikuler tidak ditemukan"));
    }
    queries::list_members(pool, extracurricular_id, semester_id).await
}

pub(crate) async fn sync_members(
    state: &AcademicState,
    user: &AuthenticatedUser,
    extracurricular_id: Uuid,
    semester_id: Uuid,
    enrollment_ids: &[Uuid],
) -> Result<Vec<Uuid>, AppError> {
    let unique_ids = validate_enrollment_ids(enrollment_ids)?;
    let has_full_manage = assert_permissions(user, &["extracurriculars.manage"]).is_ok();
    let required_supervisor = if has_full_manage {
        None
    } else {
        let supervisor_employee_id =
            queries::find_supervisor_employee_id(&state.pool, extracurricular_id)
                .await?
                .ok_or_else(|| AppError::not_found("Ekstrakurikuler tidak ditemukan"))?;
        let user_id = user.user_uuid()?;
        let employee_id = state.hr_lookup.find_employee_id_by_user_id(user_id).await?;
        let Some(emp_id) = employee_id else {
            return Err(AppError::forbidden(
                "Hanya pembina ekstrakurikuler ini yang dapat mengubah anggotanya",
            ));
        };
        if supervisor_employee_id != Some(emp_id) {
            return Err(AppError::forbidden(
                "Hanya pembina ekstrakurikuler ini yang dapat mengubah anggotanya",
            ));
        }
        Some(emp_id)
    };

    members::sync_members_tx(
        &state.pool,
        extracurricular_id,
        semester_id,
        &unique_ids,
        required_supervisor,
    )
    .await
}
