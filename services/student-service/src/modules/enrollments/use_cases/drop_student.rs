use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::{DropEnrollmentInput, EnrollmentDto, EnrollmentStatus};
use crate::modules::enrollments::repo::{commands, queries, tx_queries};
use crate::modules::enrollments::use_cases::enrich::decorate_one;
use crate::state::StudentState;

pub(crate) async fn execute(
    state: &StudentState,
    enrollment_id: Uuid,
    input: DropEnrollmentInput,
) -> Result<EnrollmentDto, AppError> {
    let note = input
        .note
        .map(|raw| raw.trim().to_owned())
        .filter(|value| !value.is_empty());

    let mut tx = state.pool.begin().await?;
    let row = tx_queries::find_by_id_for_update(&mut tx, enrollment_id)
        .await?
        .ok_or_else(|| AppError::not_found("Penempatan kelas tidak ditemukan"))?;
    let status = EnrollmentStatus::parse(&row.status)?;
    if status != EnrollmentStatus::Active {
        return Err(AppError::bad_request(
            "Hanya siswa yang masih aktif di kelas yang dapat dikeluarkan",
        ));
    }

    commands::drop_in_tx(&mut tx, enrollment_id, row.student_id, note.as_deref()).await?;
    tx.commit().await?;

    tracing::info!(%enrollment_id, student_id = %row.student_id, "dropped enrollment");

    let updated = queries::find_by_id(&state.pool, enrollment_id)
        .await?
        .ok_or_else(|| AppError::internal("dropped enrollment missing"))?;
    decorate_one(state, updated).await
}
