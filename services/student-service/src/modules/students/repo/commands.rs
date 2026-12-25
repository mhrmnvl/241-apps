use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::{STUDENT_SELECT_COLS, StudentRow};
use crate::modules::enrollments::ensure::{ClassTarget, ensure_in_tx};
use crate::modules::parents::insert_parent_in_tx;
use crate::modules::students::domain::validation::ValidatedParentInput;

pub(crate) async fn create_with_relations_tx(
    pool: &PgPool,
    user_id: Uuid,
    nis: &str,
    nisn: &str,
    grade_id: Option<Uuid>,
    parents: &[ValidatedParentInput],
    class: Option<&ClassTarget>,
) -> Result<StudentRow, AppError> {
    let mut tx = pool.begin().await?;
    let student = insert_basic_student(&mut tx, user_id, nis, nisn, grade_id).await?;
    for parent in parents {
        let parent_id = insert_parent_in_tx(&mut tx, &parent.person).await?;
        insert_student_parent_in_tx(
            &mut tx,
            student.id,
            parent_id,
            parent.relation.as_str(),
            parent.is_primary,
        )
        .await?;
    }
    if let Some(class) = class {
        ensure_in_tx(&mut tx, class, student.id).await?;
    }
    tx.commit().await?;
    Ok(student)
}

async fn insert_basic_student(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
    nis: &str,
    nisn: &str,
    grade_id: Option<Uuid>,
) -> Result<StudentRow, AppError> {
    let sql = format!(
        "INSERT INTO students (user_id, nis, nisn, status, grade_id) \
         VALUES ($1, $2, $3, 'ACTIVE', $4) \
         RETURNING {STUDENT_SELECT_COLS}"
    );
    sqlx::query_as::<_, StudentRow>(sqlx::AssertSqlSafe(sql))
        .bind(user_id)
        .bind(nis)
        .bind(nisn)
        .bind(grade_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(|err| map_student_conflict(err, nis, nisn))
}

pub(crate) async fn insert_student_parent_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
    parent_id: Uuid,
    relation: &str,
    is_primary: bool,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO student_parents (student_id, parent_id, relation, is_primary) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(student_id)
    .bind(parent_id)
    .bind(relation)
    .bind(is_primary)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) fn map_student_conflict(err: sqlx::Error, nis: &str, nisn: &str) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
    {
        match db_err.constraint() {
            Some("students_nis_active_key") => {
                return AppError::conflict("STUDENT_NIS_EXISTS").with("nis", nis);
            }
            Some("students_nisn_active_key") => {
                return AppError::conflict("STUDENT_NISN_EXISTS").with("nisn", nisn);
            }
            Some("students_user_id_key") => {
                return AppError::conflict("STUDENT_USER_EXISTS");
            }
            _ => {}
        }
    }
    AppError::from(err)
}
