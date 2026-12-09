use platform_core::error::AppError;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::participant_numbers::domain::{
    ExistingParticipantNumber, NewParticipantNumber, ParticipantNumberEntryDto,
};

#[derive(FromRow)]
struct EntryRow {
    student_id: Uuid,
    number: String,
}

#[derive(FromRow)]
struct ExistingRow {
    student_id: Uuid,
    grade_level: i32,
    ordinal: i32,
}

pub(crate) async fn find_by_student(
    pool: &PgPool,
    student_id: Uuid,
    semester_id: Uuid,
) -> Result<Option<String>, AppError> {
    let number: Option<String> = sqlx::query_scalar(
        "SELECT number \
         FROM student_participant_numbers \
         WHERE semester_id = $1 AND student_id = $2 \
         LIMIT 1",
    )
    .bind(semester_id)
    .bind(student_id)
    .fetch_optional(pool)
    .await?;
    Ok(number)
}

pub(crate) async fn find_by_students(
    pool: &PgPool,
    semester_id: Uuid,
    student_ids: &[Uuid],
) -> Result<Vec<ParticipantNumberEntryDto>, AppError> {
    if student_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, EntryRow>(
        "SELECT student_id, number \
         FROM student_participant_numbers \
         WHERE semester_id = $1 AND student_id = ANY($2) \
         ORDER BY grade_level ASC, ordinal ASC, student_id ASC",
    )
    .bind(semester_id)
    .bind(student_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| ParticipantNumberEntryDto {
            student_id: row.student_id,
            number: row.number,
        })
        .collect())
}

pub(crate) async fn issue_with_lock<F>(
    pool: &PgPool,
    semester_id: Uuid,
    build: F,
) -> Result<usize, AppError>
where
    F: FnOnce(&[ExistingParticipantNumber]) -> Vec<NewParticipantNumber>,
{
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(semester_id.to_string())
        .execute(&mut *tx)
        .await?;

    let existing = fetch_existing_in_tx(&mut tx, semester_id).await?;
    let drafts = build(&existing);
    if drafts.is_empty() {
        tx.commit().await?;
        return Ok(0);
    }

    let inserted = insert_drafts_in_tx(&mut tx, semester_id, &drafts).await?;
    tx.commit().await?;
    Ok(inserted)
}

async fn fetch_existing_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    semester_id: Uuid,
) -> Result<Vec<ExistingParticipantNumber>, AppError> {
    let rows = sqlx::query_as::<_, ExistingRow>(
        "SELECT student_id, grade_level, ordinal \
         FROM student_participant_numbers \
         WHERE semester_id = $1",
    )
    .bind(semester_id)
    .fetch_all(&mut **tx)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| ExistingParticipantNumber {
            student_id: row.student_id,
            grade_level: row.grade_level,
            ordinal: row.ordinal,
        })
        .collect())
}

async fn insert_drafts_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    semester_id: Uuid,
    drafts: &[NewParticipantNumber],
) -> Result<usize, AppError> {
    let mut student_ids = Vec::with_capacity(drafts.len());
    let mut grade_levels = Vec::with_capacity(drafts.len());
    let mut ordinals = Vec::with_capacity(drafts.len());
    let mut numbers = Vec::with_capacity(drafts.len());
    for draft in drafts {
        student_ids.push(draft.student_id);
        grade_levels.push(draft.grade_level);
        ordinals.push(draft.ordinal);
        numbers.push(draft.number.as_str());
    }

    let result = sqlx::query(
        "INSERT INTO student_participant_numbers \
           (student_id, semester_id, grade_level, ordinal, number) \
         SELECT student_id, $1, grade_level, ordinal, number \
         FROM UNNEST($2::uuid[], $3::int4[], $4::int4[], $5::text[]) \
           AS batch(student_id, grade_level, ordinal, number)",
    )
    .bind(semester_id)
    .bind(&student_ids)
    .bind(&grade_levels)
    .bind(&ordinals)
    .bind(&numbers)
    .execute(&mut **tx)
    .await?;

    Ok(usize::try_from(result.rows_affected()).unwrap_or(drafts.len()))
}
