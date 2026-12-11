use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

use super::commands::{insert_student_parent_in_tx, map_student_conflict};
use super::identity_read::find_student_id_by_user;
use crate::modules::parents::domain::IncomeRange;
use crate::modules::students::domain::EnrollExistingAccountResultDto;
use crate::modules::students::domain::enroll_inputs::ValidatedEnrollStudent;
use crate::modules::students::domain::validation::ValidatedParentInput;

pub(crate) async fn enroll_existing_account_tx(
    pool: &PgPool,
    input: &ValidatedEnrollStudent,
    admitted_at: Date,
    active_semester_id: Option<Uuid>,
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
        let parent_id = find_or_insert_parent(&mut tx, parent).await?;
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

    let enrollment_created =
        maybe_insert_enrollment(&mut tx, student_id, input.classroom_id, active_semester_id)
            .await?;
    tx.commit().await?;

    Ok(EnrollExistingAccountResultDto {
        student_id,
        parents_linked,
        enrollment_created,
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

async fn find_or_insert_parent(
    tx: &mut Transaction<'_, Postgres>,
    parent: &ValidatedParentInput,
) -> Result<Uuid, AppError> {
    if let Some(existing) = find_parent_by_nik_in_tx(tx, &parent.nik).await? {
        return Ok(existing);
    }
    let inserted: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO parents ( \
           name, nik, birth_place, birth_date, email, phone, occupation_id, education_id, income \
         ) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
         ON CONFLICT (nik) WHERE deleted_at IS NULL DO NOTHING \
         RETURNING id",
    )
    .bind(&parent.name)
    .bind(&parent.nik)
    .bind(&parent.birth_place)
    .bind(jiff_sqlx::Date::from(parent.birth_date))
    .bind(parent.email.as_deref())
    .bind(parent.phone.as_deref())
    .bind(parent.occupation_id)
    .bind(parent.education_id)
    .bind(parent.income.map(IncomeRange::as_str))
    .fetch_optional(&mut **tx)
    .await?;

    if let Some(id) = inserted {
        return Ok(id);
    }
    find_parent_by_nik_in_tx(tx, &parent.nik)
        .await?
        .ok_or_else(|| AppError::internal("failed to resolve parent by nik"))
}

async fn find_parent_by_nik_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    nik: &str,
) -> Result<Option<Uuid>, AppError> {
    let id: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM parents WHERE nik = $1 AND deleted_at IS NULL LIMIT 1")
            .bind(nik)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(id)
}

async fn maybe_insert_enrollment(
    tx: &mut Transaction<'_, Postgres>,
    student_id: Uuid,
    classroom_id: Option<Uuid>,
    active_semester_id: Option<Uuid>,
) -> Result<bool, AppError> {
    let Some(classroom_id) = classroom_id else {
        return Ok(false);
    };
    let Some(semester_id) = active_semester_id else {
        return Err(AppError::conflict(
            "NO_ACTIVE_SEMESTER",
            "Tidak ada semester aktif untuk pendaftaran kelas",
        ));
    };
    sqlx::query(
        "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) \
         VALUES ($1, $2, $3, 'ACTIVE')",
    )
    .bind(student_id)
    .bind(classroom_id)
    .bind(semester_id)
    .execute(&mut **tx)
    .await?;
    Ok(true)
}
