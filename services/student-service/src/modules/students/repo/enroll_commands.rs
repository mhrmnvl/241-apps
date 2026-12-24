use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::commands::{insert_student_parent_in_tx, map_student_conflict};
use super::identity_read::find_student_id_by_user;
use crate::modules::enrollments::ensure::{ClassTarget, ensure_in_tx};
use crate::modules::parents::find_or_insert_parent_in_tx;
use crate::modules::students::domain::EnrollExistingAccountResultDto;
use crate::modules::students::domain::enroll_inputs::ValidatedEnrollStudent;

pub(crate) async fn enroll_existing_account_tx(
    pool: &PgPool,
    input: &ValidatedEnrollStudent,
    admitted_at: Date,
    class: Option<&ClassTarget>,
) -> Result<EnrollExistingAccountResultDto, AppError> {
    let mut tx = pool.begin().await?;
    if let Some(existing_id) = find_existing_in_tx(&mut tx, input.user_id).await? {
        return Ok(already_enrolled_result(existing_id));
    }

    let student_id = match insert_enrolled_student(&mut tx, input, admitted_at).await {
        Ok(id) => id,
        Err(err) => {
            let _ = tx.rollback().await;
            return recover_race_or_error(pool, input, err).await;
        }
    };

    let mut parents_linked: i64 = 0;
    for parent in &input.parents {
        let parent_id = find_or_insert_parent_in_tx(&mut tx, &parent.person).await?;
        insert_student_parent_in_tx(
            &mut tx,
            student_id,
            parent_id,
            parent.relation.as_str(),
            parent.is_primary,
        )
        .await?;
        parents_linked += 1;
    }

    if let Some(class) = class {
        ensure_in_tx(&mut tx, class, student_id).await?;
    }
    tx.commit().await?;

    Ok(EnrollExistingAccountResultDto {
        student_id,
        parents_linked,
        enrollment_created: class.is_some(),
        already_enrolled: false,
    })
}

fn already_enrolled_result(student_id: Uuid) -> EnrollExistingAccountResultDto {
    EnrollExistingAccountResultDto {
        student_id,
        parents_linked: 0,
        enrollment_created: false,
        already_enrolled: true,
    }
}

async fn find_existing_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    user_id: Uuid,
) -> Result<Option<Uuid>, AppError> {
    let existing: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM students WHERE user_id = $1 AND deleted_at IS NULL LIMIT 1",
    )
    .bind(user_id)
    .fetch_optional(&mut **tx)
    .await?;
    Ok(existing)
}

async fn insert_enrolled_student(
    tx: &mut Transaction<'_, Postgres>,
    input: &ValidatedEnrollStudent,
    admitted_at: Date,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO students ( \
           user_id, nis, nisn, status, grade_id, child_order, sibling_count, \
           previous_school_name, previous_school_npsn, previous_school_address, \
           admitted_at, admitted_grade_id \
         ) \
         VALUES ($1, $2, $3, 'ACTIVE', $4, $5, $6, $7, $8, $9, $10, $11) \
         RETURNING id",
    )
    .bind(input.user_id)
    .bind(&input.nis)
    .bind(&input.nisn)
    .bind(input.grade_id)
    .bind(input.child_order)
    .bind(input.sibling_count)
    .bind(input.previous_school_name.as_deref())
    .bind(input.previous_school_npsn.as_deref())
    .bind(input.previous_school_address.as_deref())
    .bind(jiff_sqlx::Date::from(admitted_at))
    .bind(input.grade_id)
    .fetch_one(&mut **tx)
    .await
}

async fn recover_race_or_error(
    pool: &PgPool,
    input: &ValidatedEnrollStudent,
    err: sqlx::Error,
) -> Result<EnrollExistingAccountResultDto, AppError> {
    if is_student_unique_race(&err)
        && let Some(winner_id) = find_student_id_by_user(pool, input.user_id).await?
    {
        return Ok(already_enrolled_result(winner_id));
    }
    Err(map_student_conflict(err, &input.nis, &input.nisn))
}

fn is_student_unique_race(err: &sqlx::Error) -> bool {
    matches!(
        err,
        sqlx::Error::Database(db_err)
            if db_err.code().as_deref() == Some("23505")
                && matches!(
                    db_err.constraint(),
                    Some(
                        "students_user_id_key"
                            | "students_nis_active_key"
                            | "students_nisn_active_key"
                    )
                )
    )
}
