pub(crate) mod list;
pub(crate) mod mutations;
pub(crate) mod questions;
pub(crate) mod read;
pub(crate) mod reorder;
pub(crate) mod rescore;
mod rescore_session;

use platform_core::error::AppError;
use serde_json::Value;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use crate::modules::exam_packages::domain::{
    ExamPackage, ExamPackageDetail, ExamPackageStatus, PackageEdit, PackageItem,
};
use crate::modules::questions::{ItemResolution, NewQuestionInput};

#[derive(FromRow)]
pub(crate) struct PackageRow {
    pub(crate) id: Uuid,
    pub(crate) title: String,
    pub(crate) subject_id: Uuid,
    pub(crate) grade_id: Uuid,
    pub(crate) status: String,
    pub(crate) locked_at: Option<jiff_sqlx::Timestamp>,
    pub(crate) created_by_id: Uuid,
    pub(crate) created_at: jiff_sqlx::Timestamp,
    pub(crate) updated_at: jiff_sqlx::Timestamp,
    pub(crate) deleted_at: Option<jiff_sqlx::Timestamp>,
}

#[derive(FromRow)]
pub(crate) struct PackageItemRow {
    pub(crate) id: Uuid,
    pub(crate) package_id: Uuid,
    pub(crate) question_id: Uuid,
    pub(crate) question_version: i32,
    pub(crate) position: i32,
    pub(crate) resolution: String,
    pub(crate) override_content: Option<Value>,
}

pub(crate) fn map_package(row: PackageRow) -> Result<ExamPackage, AppError> {
    Ok(ExamPackage {
        id: row.id,
        title: row.title,
        subject_id: row.subject_id,
        grade_id: row.grade_id,
        status: ExamPackageStatus::parse_db(&row.status)?,
        locked_at: row.locked_at.map(jiff_sqlx::Timestamp::to_jiff),
        created_by_id: row.created_by_id,
        created_at: row.created_at.to_jiff(),
        updated_at: row.updated_at.to_jiff(),
        deleted_at: row.deleted_at.map(jiff_sqlx::Timestamp::to_jiff),
    })
}

pub(crate) fn map_item(row: PackageItemRow) -> Result<PackageItem, AppError> {
    Ok(PackageItem {
        id: row.id,
        question_id: row.question_id,
        question_version: row.question_version,
        position: row.position,
        resolution: ItemResolution::parse_db(&row.resolution)?,
        override_content: row.override_content,
    })
}

pub(crate) async fn lock_and_claim(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    edit: PackageEdit,
) -> Result<bool, AppError> {
    let status: Option<String> = sqlx::query_scalar(
        "SELECT status FROM exam_packages WHERE id = $1 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(id)
    .fetch_optional(&mut **tx)
    .await?;
    if status.as_deref() != Some(edit.expected.as_str()) {
        return Ok(false);
    }
    sqlx::query("UPDATE exam_packages SET status = $2, updated_at = NOW() WHERE id = $1")
        .bind(id)
        .bind(edit.next.as_str())
        .execute(&mut **tx)
        .await?;
    Ok(true)
}

pub(crate) async fn fetch_detail_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<ExamPackageDetail, AppError> {
    let pkg: PackageRow = sqlx::query_as(
        "SELECT id, title, subject_id, grade_id, status, locked_at,
                created_by_id, created_at, updated_at, deleted_at
         FROM exam_packages
         WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&mut **tx)
    .await?;
    let items: Vec<PackageItemRow> = sqlx::query_as(
        "SELECT id, package_id, question_id, question_version, position,
                resolution, override_content
         FROM exam_package_items
         WHERE package_id = $1
         ORDER BY position ASC, id ASC",
    )
    .bind(id)
    .fetch_all(&mut **tx)
    .await?;
    Ok(ExamPackageDetail {
        package: map_package(pkg)?,
        items: items
            .into_iter()
            .map(map_item)
            .collect::<Result<Vec<_>, _>>()?,
    })
}

async fn insert_single_question(
    tx: &mut Transaction<'_, Postgres>,
    package_id: Uuid,
    question: &NewQuestionInput,
    position: i32,
) -> Result<(), AppError> {
    let content_json = serde_json::to_value(&question.content)
        .map_err(|err| AppError::internal(format!("serialize question content: {err}")))?;
    let question_id: Uuid = sqlx::query_scalar(
        "INSERT INTO questions (
            package_id, subject_id, grade_id, author_employee_id, type,
            copied_from_question_id, copied_from_version, created_by_id
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
         RETURNING id",
    )
    .bind(package_id)
    .bind(question.subject_id)
    .bind(question.grade_id)
    .bind(question.author_employee_id)
    .bind(question.question_type.as_str())
    .bind(question.copied_from_question_id)
    .bind(question.copied_from_version)
    .bind(question.created_by_id)
    .fetch_one(&mut **tx)
    .await?;
    sqlx::query(
        "INSERT INTO question_versions (question_id, number, body_html, content, points, created_by_id)
         VALUES ($1, 1, $2, $3, $4, $5)",
    )
    .bind(question_id)
    .bind(&question.body_html)
    .bind(&content_json)
    .bind(question.points)
    .bind(question.created_by_id)
    .execute(&mut **tx)
    .await?;
    sqlx::query(
        "INSERT INTO exam_package_items (package_id, question_id, question_version, position)
         VALUES ($1, $2, 1, $3)",
    )
    .bind(package_id)
    .bind(question_id)
    .bind(position)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(crate) async fn insert_questions_in_tx(
    tx: &mut Transaction<'_, Postgres>,
    package_id: Uuid,
    questions: &[NewQuestionInput],
) -> Result<(), AppError> {
    let mut position: i32 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(position), 0) FROM exam_package_items WHERE package_id = $1",
    )
    .bind(package_id)
    .fetch_one(&mut **tx)
    .await?;
    for question in questions {
        position += 1;
        insert_single_question(tx, package_id, question, position).await?;
    }
    Ok(())
}
