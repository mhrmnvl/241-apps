use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::{Executor, FromRow, PgPool, Postgres};
use std::collections::HashMap;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::domain::{
    ExamPackageDetail, ExamPackageStatus, PackageQuestionNote, PackageReview, PackageReviewAction,
};
use crate::modules::exam_packages::repo::{PackageItemRow, PackageRow, map_item, map_package};
use crate::modules::questions::{
    ItemResolution, PaperSource, QuestionContent, QuestionType, apply_key_override,
};

#[derive(FromRow)]
struct ReviewRow {
    id: Uuid,
    package_id: Uuid,
    action: String,
    by_user_id: Uuid,
    note: Option<String>,
    question_notes: Value,
    created_at: DateTime<Utc>,
}

#[derive(FromRow)]
struct PaperSourceRow {
    question_id: Uuid,
    question_type: String,
    body_html: String,
    content: Value,
    points: f64,
    position: i32,
    resolution: String,
    override_content: Option<Value>,
}

fn map_paper_source(row: PaperSourceRow) -> Result<PaperSource, ExamError> {
    let question_type = QuestionType::parse_db(&row.question_type)?;
    let content = QuestionContent::from_db_value(question_type, row.content)?;
    let resolution = ItemResolution::parse_db(&row.resolution)?;
    let override_content = match (resolution, row.override_content.as_ref()) {
        (ItemResolution::KeyOverride, Some(patch)) => Some(apply_key_override(&content, patch)),
        _ => None,
    };
    Ok(PaperSource {
        question_id: row.question_id,
        question_type,
        body_html: row.body_html,
        content,
        points: row.points,
        position: Some(row.position),
        resolution,
        override_content,
    })
}

pub(crate) async fn load_paper_sources<'e, E>(
    executor: E,
    package_id: Uuid,
) -> Result<Vec<PaperSource>, ExamError>
where
    E: Executor<'e, Database = Postgres>,
{
    let rows: Vec<PaperSourceRow> = sqlx::query_as(
        "SELECT i.question_id, q.type AS question_type, qv.body_html, qv.content,
                qv.points, i.position, i.resolution, i.override_content
         FROM exam_package_items i
         JOIN questions q ON q.id = i.question_id
         JOIN question_versions qv
           ON qv.question_id = i.question_id AND qv.number = i.question_version
         WHERE i.package_id = $1
         ORDER BY i.position ASC, i.id ASC",
    )
    .bind(package_id)
    .fetch_all(executor)
    .await?;
    rows.into_iter().map(map_paper_source).collect()
}

pub(crate) async fn find_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ExamPackageDetail>, ExamError> {
    let pkg: Option<PackageRow> = sqlx::query_as(
        "SELECT id, title, subject_id, grade_id, status, locked_at,
                created_by_id, created_at, updated_at, deleted_at
         FROM exam_packages WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some(pkg) = pkg else {
        return Ok(None);
    };
    let items: Vec<PackageItemRow> = sqlx::query_as(
        "SELECT id, package_id, question_id, question_version, position,
                resolution, override_content
         FROM exam_package_items WHERE package_id = $1 ORDER BY position ASC, id ASC",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    Ok(Some(ExamPackageDetail {
        package: map_package(pkg)?,
        items: items
            .into_iter()
            .map(map_item)
            .collect::<Result<Vec<_>, _>>()?,
    }))
}

pub(crate) async fn find_by_ids(
    pool: &PgPool,
    ids: &[Uuid],
) -> Result<Vec<ExamPackageDetail>, ExamError> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let pkgs: Vec<PackageRow> = sqlx::query_as(
        "SELECT id, title, subject_id, grade_id, status, locked_at,
                created_by_id, created_at, updated_at, deleted_at
         FROM exam_packages WHERE id = ANY($1) AND deleted_at IS NULL ORDER BY id ASC",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    let item_rows: Vec<PackageItemRow> = sqlx::query_as(
        "SELECT id, package_id, question_id, question_version, position,
                resolution, override_content
         FROM exam_package_items WHERE package_id = ANY($1)
         ORDER BY package_id ASC, position ASC, id ASC",
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;
    let mut by_pkg: HashMap<Uuid, Vec<_>> = HashMap::new();
    for row in item_rows {
        by_pkg
            .entry(row.package_id)
            .or_default()
            .push(map_item(row)?);
    }
    pkgs.into_iter()
        .map(|row| {
            let id = row.id;
            Ok(ExamPackageDetail {
                package: map_package(row)?,
                items: by_pkg.remove(&id).unwrap_or_default(),
            })
        })
        .collect()
}

pub(crate) async fn find_status(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<ExamPackageStatus>, ExamError> {
    let status: Option<String> =
        sqlx::query_scalar("SELECT status FROM exam_packages WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(pool)
            .await?;
    status
        .as_deref()
        .map(ExamPackageStatus::parse_db)
        .transpose()
}

pub(crate) async fn list_reviews(
    pool: &PgPool,
    package_id: Uuid,
) -> Result<Vec<PackageReview>, ExamError> {
    let rows: Vec<ReviewRow> = sqlx::query_as(
        "SELECT id, package_id, action, by_user_id, note, question_notes, created_at
         FROM exam_package_reviews WHERE package_id = $1 ORDER BY created_at ASC, id ASC",
    )
    .bind(package_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|row| {
            let question_notes: Vec<PackageQuestionNote> =
                serde_json::from_value(row.question_notes).map_err(|err| {
                    ExamError::internal(format!("corrupt package review notes: {err}"))
                })?;
            Ok(PackageReview {
                id: row.id,
                package_id: row.package_id,
                action: PackageReviewAction::parse_db(&row.action)?,
                by_user_id: row.by_user_id,
                note: row.note,
                question_notes,
                created_at: row.created_at,
            })
        })
        .collect()
}

pub(crate) async fn has_schedules(pool: &PgPool, package_id: Uuid) -> Result<bool, ExamError> {
    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM exam_schedules WHERE package_id = $1")
            .bind(package_id)
            .fetch_one(pool)
            .await?;
    Ok(count > 0)
}
