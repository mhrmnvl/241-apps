use chrono::{DateTime, Utc};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_packages::domain::{ExamPackageStatus, ExamPackageSummary};
use crate::modules::exam_packages::repo::{PackageRow, map_package};

pub(crate) struct PackageListFilter {
    pub(crate) visible_to: Option<Uuid>,
    pub(crate) subject_id: Option<Uuid>,
    pub(crate) grade_id: Option<Uuid>,
    pub(crate) status: Option<ExamPackageStatus>,
    pub(crate) search: Option<String>,
    pub(crate) limit: i64,
    pub(crate) offset: i64,
}

#[derive(FromRow)]
struct PackageSummaryRow {
    id: Uuid,
    title: String,
    subject_id: Uuid,
    grade_id: Uuid,
    status: String,
    locked_at: Option<DateTime<Utc>>,
    created_by_id: Uuid,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    deleted_at: Option<DateTime<Utc>>,
    item_count: i64,
}

fn escape_like(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len() + 2);
    out.push('%');
    for ch in raw.chars() {
        if matches!(ch, '\\' | '%' | '_') {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('%');
    out
}

fn map_summary(row: PackageSummaryRow) -> Result<ExamPackageSummary, ExamError> {
    let item_count = row.item_count;
    let package = map_package(PackageRow {
        id: row.id,
        title: row.title,
        subject_id: row.subject_id,
        grade_id: row.grade_id,
        status: row.status,
        locked_at: row.locked_at,
        created_by_id: row.created_by_id,
        created_at: row.created_at,
        updated_at: row.updated_at,
        deleted_at: row.deleted_at,
    })?;
    Ok(ExamPackageSummary {
        package,
        item_count,
    })
}

async fn count_filtered(
    pool: &PgPool,
    filter: &PackageListFilter,
    status: Option<&str>,
    search: Option<&str>,
) -> Result<i64, ExamError> {
    let total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM exam_packages p
         WHERE p.deleted_at IS NULL
           AND ($1::uuid IS NULL OR p.subject_id = $1)
           AND ($2::uuid IS NULL OR p.grade_id = $2)
           AND ($3::text IS NULL OR p.status = $3)
           AND ($4::text IS NULL OR p.title ILIKE $4 ESCAPE '\\')
           AND ($5::uuid IS NULL OR p.created_by_id = $5 OR p.status IN ('APPROVED', 'LOCKED'))",
    )
    .bind(filter.subject_id)
    .bind(filter.grade_id)
    .bind(status)
    .bind(search)
    .bind(filter.visible_to)
    .fetch_one(pool)
    .await?;
    Ok(total)
}

pub(crate) async fn find_all(
    pool: &PgPool,
    filter: &PackageListFilter,
) -> Result<(Vec<ExamPackageSummary>, i64), ExamError> {
    let status = filter.status.map(ExamPackageStatus::as_str);
    let search = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(escape_like);
    let total = count_filtered(pool, filter, status, search.as_deref()).await?;

    let rows: Vec<PackageSummaryRow> = sqlx::query_as(
        "SELECT p.id, p.title, p.subject_id, p.grade_id, p.status, p.locked_at,
                p.created_by_id, p.created_at, p.updated_at, p.deleted_at,
                (SELECT COUNT(*) FROM exam_package_items i WHERE i.package_id = p.id) AS item_count
         FROM exam_packages p
         WHERE p.deleted_at IS NULL
           AND ($1::uuid IS NULL OR p.subject_id = $1)
           AND ($2::uuid IS NULL OR p.grade_id = $2)
           AND ($3::text IS NULL OR p.status = $3)
           AND ($4::text IS NULL OR p.title ILIKE $4 ESCAPE '\\')
           AND ($5::uuid IS NULL OR p.created_by_id = $5 OR p.status IN ('APPROVED', 'LOCKED'))
         ORDER BY p.updated_at DESC, p.id ASC
         LIMIT $6 OFFSET $7",
    )
    .bind(filter.subject_id)
    .bind(filter.grade_id)
    .bind(status)
    .bind(search.as_deref())
    .bind(filter.visible_to)
    .bind(filter.limit)
    .bind(filter.offset)
    .fetch_all(pool)
    .await?;
    let data = rows
        .into_iter()
        .map(map_summary)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((data, total))
}
