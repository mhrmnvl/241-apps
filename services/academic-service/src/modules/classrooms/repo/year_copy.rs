use service_kit::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

pub(crate) async fn copy_supervisor_tx(
    tx: &mut Transaction<'_, Postgres>,
    classroom: Uuid,
    teacher: Uuid,
    semester: Uuid,
) -> Result<bool, AppError> {
    let inserted=sqlx::query("INSERT INTO classroom_supervisors (classroom_id,employee_id,semester_id)
        VALUES ($1,$2,$3) ON CONFLICT (classroom_id,semester_id) WHERE deleted_at IS NULL DO NOTHING")
        .bind(classroom).bind(teacher).bind(semester).execute(&mut **tx).await?;
    Ok(inserted.rows_affected() == 1)
}
