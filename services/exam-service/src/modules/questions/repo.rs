use platform_core::error::AppError;
use serde_json::Value;
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::questions::content::{QuestionContent, QuestionType};
use crate::modules::questions::domain::{
    PinnedQuestion, QuestionDetail, QuestionPin, QuestionVersion,
};

#[derive(FromRow)]
struct PinnedRow {
    question_id: Uuid,
    copied_from_question_id: Option<Uuid>,
    current_version: i32,
    number: i32,
    question_type: String,
    body_html: String,
    content: Value,
    points: f64,
}

#[derive(FromRow)]
struct QuestionDetailRow {
    id: Uuid,
    package_id: Uuid,
    copied_from_question_id: Option<Uuid>,
    copied_from_version: Option<i32>,
    subject_id: Uuid,
    grade_id: Uuid,
    author_employee_id: Uuid,
    question_type: String,
    current_version: i32,
    revision: i32,
    created_by_id: Uuid,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
    version_id: Uuid,
    version_number: i32,
    body_html: String,
    content: Value,
    points: f64,
    version_created_by_id: Uuid,
    version_created_at: jiff_sqlx::Timestamp,
}

fn map_pinned(row: PinnedRow) -> Result<PinnedQuestion, AppError> {
    let question_type = QuestionType::parse_db(&row.question_type)?;
    let content = QuestionContent::from_db_value(question_type, row.content)?;
    Ok(PinnedQuestion {
        question_id: row.question_id,
        copied_from_question_id: row.copied_from_question_id,
        current_version: row.current_version,
        number: row.number,
        question_type,
        body_html: row.body_html,
        content,
        points: row.points,
    })
}

fn map_detail(row: QuestionDetailRow) -> Result<QuestionDetail, AppError> {
    let question_type = QuestionType::parse_db(&row.question_type)?;
    let content = QuestionContent::from_db_value(question_type, row.content)?;
    Ok(QuestionDetail {
        id: row.id,
        package_id: row.package_id,
        copied_from_question_id: row.copied_from_question_id,
        copied_from_version: row.copied_from_version,
        subject_id: row.subject_id,
        grade_id: row.grade_id,
        author_employee_id: row.author_employee_id,
        question_type,
        current_version: row.current_version,
        revision: row.revision,
        created_by_id: row.created_by_id,
        created_at: row.created_at.to_jiff(),
        updated_at: row.updated_at.to_jiff(),
        current: QuestionVersion {
            id: row.version_id,
            question_id: row.id,
            number: row.version_number,
            body_html: row.body_html,
            content,
            points: row.points,
            created_by_id: row.version_created_by_id,
            created_at: row.version_created_at.to_jiff(),
        },
    })
}

pub(crate) async fn find_pinned_versions(
    pool: &PgPool,
    pins: &[QuestionPin],
) -> Result<Vec<PinnedQuestion>, AppError> {
    if pins.is_empty() {
        return Ok(Vec::new());
    }
    let question_ids: Vec<Uuid> = pins.iter().map(|p| p.question_id).collect();
    let numbers: Vec<i32> = pins.iter().map(|p| p.number).collect();
    let rows: Vec<PinnedRow> = sqlx::query_as(
        "SELECT qv.question_id, q.copied_from_question_id, q.current_version, qv.number,
                q.type AS question_type, qv.body_html, qv.content, qv.points
         FROM question_versions qv
         JOIN questions q ON q.id = qv.question_id
         JOIN UNNEST($1::uuid[], $2::int4[]) AS pin(question_id, number)
           ON qv.question_id = pin.question_id AND qv.number = pin.number
         ORDER BY qv.question_id ASC, qv.number ASC",
    )
    .bind(&question_ids)
    .bind(&numbers)
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(map_pinned).collect()
}

pub(crate) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<QuestionDetail>, AppError> {
    let row: Option<QuestionDetailRow> = sqlx::query_as(
        "SELECT q.id, q.package_id, q.copied_from_question_id, q.copied_from_version,
                q.subject_id, q.grade_id, q.author_employee_id, q.type AS question_type,
                q.current_version, q.revision, q.created_by_id, q.created_at, q.updated_at,
                qv.id AS version_id, qv.number AS version_number, qv.body_html, qv.content,
                qv.points, qv.created_by_id AS version_created_by_id,
                qv.created_at AS version_created_at
         FROM questions q
         JOIN question_versions qv
           ON qv.question_id = q.id AND qv.number = q.current_version
         WHERE q.id = $1 AND q.deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    row.map(map_detail).transpose()
}
