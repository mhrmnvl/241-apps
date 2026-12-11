use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::ParentRow;
use crate::modules::parents::domain::{IncomeRange, ValidatedCreateParent, ValidatedUpdateParent};

pub(crate) async fn create(
    pool: &PgPool,
    input: &ValidatedCreateParent,
) -> Result<ParentRow, AppError> {
    let income = input.income.map(IncomeRange::as_str);
    sqlx::query_as::<_, ParentRow>(
        "INSERT INTO parents ( \
           name, nik, birth_place, birth_date, email, phone, occupation_id, education_id, income \
         ) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) \
         RETURNING id, name, nik, birth_place, birth_date, email, phone, \
                   occupation_id, education_id, income, 0::bigint AS student_parents_count",
    )
    .bind(&input.name)
    .bind(&input.nik)
    .bind(&input.birth_place)
    .bind(jiff_sqlx::Date::from(input.birth_date))
    .bind(input.email.as_deref())
    .bind(input.phone.as_deref())
    .bind(input.occupation_id)
    .bind(input.education_id)
    .bind(income)
    .fetch_one(pool)
    .await
    .map_err(|err| map_nik_conflict(err, &input.nik))
}

const UPDATE_PARENT_SQL: &str = "UPDATE parents p \
    SET name = COALESCE($2, p.name), \
        nik = COALESCE($3, p.nik), \
        birth_place = COALESCE($4, p.birth_place), \
        birth_date = COALESCE($5, p.birth_date), \
        email = CASE WHEN $6 THEN $7 ELSE p.email END, \
        phone = CASE WHEN $8 THEN $9 ELSE p.phone END, \
        occupation_id = COALESCE($10, p.occupation_id), \
        education_id = CASE WHEN $11 THEN $12 ELSE p.education_id END, \
        income = CASE WHEN $13 THEN $14 ELSE p.income END \
    WHERE p.id = $1 AND p.deleted_at IS NULL \
    RETURNING p.id, p.name, p.nik, p.birth_place, p.birth_date, p.email, p.phone, \
              p.occupation_id, p.education_id, p.income, \
              (SELECT COUNT(*)::bigint \
               FROM student_parents sp \
               JOIN students s ON s.id = sp.student_id \
               WHERE sp.parent_id = p.id \
                 AND sp.deleted_at IS NULL \
                 AND s.deleted_at IS NULL) AS student_parents_count";

pub(crate) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &ValidatedUpdateParent,
) -> Result<Option<ParentRow>, AppError> {
    let (email_set, email_val) = (
        input.email.is_changed(),
        input.email.value().map(String::as_str),
    );
    let (phone_set, phone_val) = (
        input.phone.is_changed(),
        input.phone.value().map(String::as_str),
    );
    let (edu_set, edu_val) = (
        input.education_id.is_changed(),
        input.education_id.value().copied(),
    );
    let (income_set, income_val) = (
        input.income.is_changed(),
        input.income.value().copied().map(IncomeRange::as_str),
    );
    sqlx::query_as::<_, ParentRow>(UPDATE_PARENT_SQL)
        .bind(id)
        .bind(input.name.as_deref())
        .bind(input.nik.as_deref())
        .bind(input.birth_place.as_deref())
        .bind(input.birth_date.map(jiff_sqlx::Date::from))
        .bind(email_set)
        .bind(email_val)
        .bind(phone_set)
        .bind(phone_val)
        .bind(input.occupation_id)
        .bind(edu_set)
        .bind(edu_val)
        .bind(income_set)
        .bind(income_val)
        .fetch_optional(pool)
        .await
        .map_err(|err| map_nik_conflict(err, input.nik.as_deref().unwrap_or_default()))
}

pub(crate) async fn soft_delete(pool: &PgPool, id: Uuid) -> Result<bool, AppError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "UPDATE parents \
         SET deleted_at = now() \
         WHERE id = $1 AND deleted_at IS NULL \
         RETURNING id",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    Ok(deleted.is_some())
}

fn map_nik_conflict(err: sqlx::Error, nik: &str) -> AppError {
    if let sqlx::Error::Database(ref db_err) = err
        && db_err.code().as_deref() == Some("23505")
        && db_err.constraint() == Some("parents_nik_active_key")
    {
        return AppError::conflict(
            "DUPLICATE_NIK",
            format!("NIK \"{nik}\" is already registered"),
        );
    }
    AppError::from(err)
}
