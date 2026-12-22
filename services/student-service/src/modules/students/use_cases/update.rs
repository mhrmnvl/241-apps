use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::ensure::{ClassTarget, ensure_in_tx};
use crate::modules::students::domain::{StudentDto, UpdateStudentInput};
use crate::modules::students::repo::{StudentRow, queries, update_commands};
use crate::modules::students::use_cases::enrich::decorate_one;
use crate::modules::students::use_cases::ensure_unique_nis_nisn;
use crate::state::StudentState;

pub(crate) async fn update_raw(
    state: &StudentState,
    id: Uuid,
    input: UpdateStudentInput,
    class: Option<&ClassTarget>,
) -> Result<StudentRow, AppError> {
    let data = input.validate()?;
    if queries::find_user_id_by_student_id(&state.pool, id)
        .await?
        .is_none()
    {
        return Err(AppError::not_found("Data siswa tidak ditemukan"));
    }

    ensure_unique_nis_nisn(
        &state.pool,
        data.nis.as_deref(),
        data.nisn.as_deref(),
        Some(id),
    )
    .await?;

    let mut tx = state.pool.begin().await?;
    if let Some(class) = class {
        ensure_in_tx(&mut tx, class, id).await?;
    }
    let updated = update_commands::update(&mut *tx, id, &data)
        .await?
        .ok_or_else(|| AppError::not_found("Data siswa tidak ditemukan"))?;
    tx.commit().await?;
    Ok(updated)
}

pub(crate) async fn execute(
    state: &StudentState,
    id: Uuid,
    input: UpdateStudentInput,
) -> Result<StudentDto, AppError> {
    let updated = update_raw(state, id, input, None).await?;
    let mut attached = queries::attach_enrollments(&state.pool, vec![updated]).await?;
    let row = attached
        .pop()
        .ok_or_else(|| AppError::internal("missing updated student row"))?;
    decorate_one(state, row).await
}
