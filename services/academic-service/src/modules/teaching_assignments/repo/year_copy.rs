use service_kit::error::AppError;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

pub(crate) async fn copy_assignment_tx(
    tx: &mut Transaction<'_, Postgres>,
    classroom: Uuid,
    teacher: Uuid,
    semester: Uuid,
    subject: Uuid,
    score: Option<i32>,
) -> Result<bool, AppError> {
    let inserted=sqlx::query("INSERT INTO teaching_assignments (classroom_id,employee_id,semester_id,subject_id,passing_score)
        SELECT $1,$2,$3,$4,$5 WHERE NOT EXISTS (SELECT 1 FROM teaching_assignments
            WHERE classroom_id=$1 AND semester_id=$3 AND subject_id=$4 AND deleted_at IS NULL)
        ON CONFLICT (employee_id,classroom_id,subject_id,semester_id) WHERE deleted_at IS NULL DO NOTHING")
        .bind(classroom).bind(teacher).bind(semester).bind(subject).bind(score).execute(&mut **tx).await?;
    Ok(inserted.rows_affected() == 1)
}
