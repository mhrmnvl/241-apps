use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::enrollments;
use crate::modules::participant_numbers::repo;
use crate::modules::students;

pub(crate) async fn execute(
    pool: &PgPool,
    student_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<Option<String>, AppError> {
    let target_semester = if let Some(id) = semester_id {
        id
    } else {
        let Some((_, active_semester_id)) =
            enrollments::find_active_semester_for_student(pool, student_id).await?
        else {
            return Ok(None);
        };
        active_semester_id
    };
    repo::find_by_student(pool, student_id, target_semester).await
}

pub(crate) async fn execute_me(pool: &PgPool, user_id: Uuid) -> Result<Option<String>, AppError> {
    let Some(student_id) = students::find_student_id_by_user(pool, user_id).await? else {
        return Ok(None);
    };
    execute(pool, student_id, None).await
}
