use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

pub(crate) use super::models::{ReportCardRow, find_states_by_enrollment_ids};

use super::models::{CardDbRow, attach_subjects};
use crate::modules::report_cards::domain::RankCandidate;
use crate::modules::report_cards::dtos::ReportCardAverageDto;
use crate::modules::report_cards::dtos_enrollment::ReportCardSummaryDto;

#[derive(sqlx::FromRow)]
struct AverageDbRow {
    enrollment_id: Uuid,
    total_average: Option<f64>,
}

#[derive(sqlx::FromRow)]
struct ListSummaryDbRow {
    total: i64,
    published: i64,
    average_score: Option<f64>,
}

#[derive(sqlx::FromRow)]
struct RankCandidateDbRow {
    id: Uuid,
    enrollment_id: Uuid,
    total_average: f64,
    rank: Option<i32>,
    is_published: bool,
}

pub(crate) async fn find_averages_by_enrollment_ids(
    pool: &PgPool,
    enrollment_ids: &[Uuid],
) -> Result<Vec<ReportCardAverageDto>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, AverageDbRow>(
        "SELECT enrollment_id, total_average \
         FROM report_cards \
         WHERE enrollment_id = ANY($1) AND deleted_at IS NULL \
         ORDER BY id ASC",
    )
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| ReportCardAverageDto {
            enrollment_id: row.enrollment_id,
            total_average: row.total_average,
        })
        .collect())
}

fn push_list_filters(
    qb: &mut QueryBuilder<Postgres>,
    scoped_enrollment_ids: Option<&[Uuid]>,
    is_published: Option<bool>,
) {
    qb.push(" WHERE deleted_at IS NULL");
    if let Some(published) = is_published {
        qb.push(" AND is_published = ").push_bind(published);
    }
    if let Some(ids) = scoped_enrollment_ids {
        qb.push(" AND enrollment_id = ANY(")
            .push_bind(ids)
            .push(")");
    }
}

pub(crate) async fn list_report_cards(
    pool: &PgPool,
    scoped_enrollment_ids: Option<&[Uuid]>,
    is_published: Option<bool>,
    page: NormalizedPagination,
) -> Result<(Vec<ReportCardRow>, i64, ReportCardSummaryDto), AppError> {
    let mut sum_qb = QueryBuilder::<Postgres>::new(
        "SELECT COUNT(*) AS total, \
         COUNT(*) FILTER (WHERE is_published = TRUE) AS published, \
         AVG(total_average) AS average_score \
         FROM report_cards",
    );
    push_list_filters(&mut sum_qb, scoped_enrollment_ids, is_published);
    let stats = sum_qb
        .build_query_as::<ListSummaryDbRow>()
        .fetch_one(pool)
        .await?;

    let mut list_qb = QueryBuilder::<Postgres>::new(
        "SELECT id, enrollment_id, total_average, rank, employee_note, \
         is_published, created_at, updated_at \
         FROM report_cards",
    );
    push_list_filters(&mut list_qb, scoped_enrollment_ids, is_published);
    list_qb
        .push(" ORDER BY created_at DESC, id ASC LIMIT ")
        .push_bind(page.limit)
        .push(" OFFSET ")
        .push_bind(page.offset);
    let rows = list_qb
        .build_query_as::<CardDbRow>()
        .fetch_all(pool)
        .await?;
    let cards = attach_subjects(pool, rows).await?;
    let summary = ReportCardSummaryDto {
        published: stats.published,
        draft: stats.total - stats.published,
        average_score: stats.average_score,
    };
    Ok((cards, stats.total, summary))
}

pub(crate) async fn find_by_id(pool: &PgPool, id: Uuid) -> Result<Option<ReportCardRow>, AppError> {
    let row = sqlx::query_as::<_, CardDbRow>(
        "SELECT id, enrollment_id, total_average, rank, employee_note, \
         is_published, created_at, updated_at \
         FROM report_cards \
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;
    match row {
        Some(found) => Ok(attach_subjects(pool, vec![found]).await?.into_iter().next()),
        None => Ok(None),
    }
}

pub(crate) async fn find_by_enrollment_id(
    pool: &PgPool,
    enrollment_id: Uuid,
) -> Result<Option<ReportCardRow>, AppError> {
    let row = sqlx::query_as::<_, CardDbRow>(
        "SELECT id, enrollment_id, total_average, rank, employee_note, \
         is_published, created_at, updated_at \
         FROM report_cards \
         WHERE enrollment_id = $1 AND deleted_at IS NULL",
    )
    .bind(enrollment_id)
    .fetch_optional(pool)
    .await?;
    match row {
        Some(found) => Ok(attach_subjects(pool, vec![found]).await?.into_iter().next()),
        None => Ok(None),
    }
}

#[derive(sqlx::FromRow)]
struct RankSubjectDbRow {
    report_card_id: Uuid,
    subject_id: Uuid,
    score: f64,
}

pub(crate) async fn find_rank_candidates(
    pool: &PgPool,
    enrollment_ids: &[Uuid],
) -> Result<Vec<RankCandidate>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows = sqlx::query_as::<_, RankCandidateDbRow>(
        "SELECT id, enrollment_id, total_average, rank, is_published \
         FROM report_cards \
         WHERE enrollment_id = ANY($1) AND total_average IS NOT NULL AND deleted_at IS NULL \
         ORDER BY id ASC",
    )
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    let card_ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let subject_rows = sqlx::query_as::<_, RankSubjectDbRow>(
        "SELECT report_card_id, subject_id, score FROM report_card_subjects \
         WHERE report_card_id = ANY($1) ORDER BY report_card_id ASC, subject_id ASC",
    )
    .bind(&card_ids)
    .fetch_all(pool)
    .await?;
    let mut subjects_by_card: HashMap<Uuid, Vec<(Uuid, f64)>> = HashMap::new();
    for sr in subject_rows {
        subjects_by_card
            .entry(sr.report_card_id)
            .or_default()
            .push((sr.subject_id, sr.score));
    }
    Ok(rows
        .into_iter()
        .map(|row| RankCandidate {
            id: row.id,
            enrollment_id: row.enrollment_id,
            total_average: row.total_average,
            current_rank: row.rank,
            is_published: row.is_published,
            subjects: subjects_by_card.remove(&row.id).unwrap_or_default(),
        })
        .collect())
}
