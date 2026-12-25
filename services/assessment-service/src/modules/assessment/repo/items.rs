use std::collections::HashMap;

use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{PgPool, Postgres, QueryBuilder, Transaction};
use uuid::Uuid;

use crate::shared::classroom_lock::lock_assignment_items_tx;
use crate::shared::types::AssessmentType;

pub(super) const ITEM_COLS: &str = "id, teaching_assignment_id, name, type, weight, max_score, material, kktp, assessment_date, is_final_override, exam_event_id";

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct AssessmentItemRow {
    pub id: Uuid,
    pub teaching_assignment_id: Uuid,
    pub name: String,
    #[sqlx(rename = "type")]
    pub assessment_type: String,
    pub weight: f64,
    pub max_score: f64,
    pub material: Option<String>,
    pub kktp: Option<i32>,
    pub assessment_date: Option<jiff_sqlx::Date>,
    pub is_final_override: bool,
    pub exam_event_id: Option<Uuid>,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ItemScoreCounts {
    pub total: i64,
    pub graded: i64,
}

#[derive(sqlx::FromRow)]
struct ItemCountRow {
    assessment_item_id: Uuid,
    total: i64,
    graded: i64,
}

fn push_item_filters(
    qb: &mut QueryBuilder<Postgres>,
    teaching_assignment_id: Option<Uuid>,
    teaching_assignment_ids: &[Uuid],
    assessment_type: Option<AssessmentType>,
) {
    qb.push(" WHERE deleted_at IS NULL AND is_final_override = FALSE");
    if !teaching_assignment_ids.is_empty() {
        qb.push(" AND teaching_assignment_id = ANY(")
            .push_bind(teaching_assignment_ids)
            .push(")");
    } else if let Some(ta_id) = teaching_assignment_id {
        qb.push(" AND teaching_assignment_id = ").push_bind(ta_id);
    }
    if let Some(kind) = assessment_type {
        qb.push(" AND type = ").push_bind(kind.as_str());
    }
}

pub(crate) async fn find_items_page(
    pool: &PgPool,
    teaching_assignment_id: Option<Uuid>,
    teaching_assignment_ids: &[Uuid],
    assessment_type: Option<AssessmentType>,
    page: NormalizedPagination,
) -> Result<(Vec<AssessmentItemRow>, i64), AppError> {
    let mut count_qb = QueryBuilder::<Postgres>::new("SELECT COUNT(*) FROM assessment_items");
    push_item_filters(
        &mut count_qb,
        teaching_assignment_id,
        teaching_assignment_ids,
        assessment_type,
    );
    let total: i64 = count_qb.build_query_scalar().fetch_one(pool).await?;

    let mut list_qb =
        QueryBuilder::<Postgres>::new(format!("SELECT {ITEM_COLS} FROM assessment_items"));
    push_item_filters(
        &mut list_qb,
        teaching_assignment_id,
        teaching_assignment_ids,
        assessment_type,
    );
    list_qb
        .push(" ORDER BY name ASC, id ASC LIMIT ")
        .push_bind(page.limit)
        .push(" OFFSET ")
        .push_bind(page.offset);
    let rows = list_qb
        .build_query_as::<AssessmentItemRow>()
        .fetch_all(pool)
        .await?;
    Ok((rows, total))
}

pub(crate) async fn find_items_by_assignment(
    pool: &PgPool,
    teaching_assignment_id: Uuid,
) -> Result<Vec<AssessmentItemRow>, AppError> {
    let sql = format!(
        "SELECT {ITEM_COLS} FROM assessment_items \
         WHERE teaching_assignment_id = $1 AND deleted_at IS NULL \
         ORDER BY name ASC, id ASC"
    );
    Ok(
        sqlx::query_as::<_, AssessmentItemRow>(sqlx::AssertSqlSafe(sql))
            .bind(teaching_assignment_id)
            .fetch_all(pool)
            .await?,
    )
}

pub(crate) async fn find_item_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<AssessmentItemRow>, AppError> {
    let sql =
        format!("SELECT {ITEM_COLS} FROM assessment_items WHERE id = $1 AND deleted_at IS NULL");
    Ok(
        sqlx::query_as::<_, AssessmentItemRow>(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_optional(pool)
            .await?,
    )
}

pub(crate) async fn claim_item_name_tx(
    tx: &mut Transaction<'_, Postgres>,
    teaching_assignment_id: Uuid,
    name: &str,
    except_id: Option<Uuid>,
) -> Result<(), AppError> {
    lock_assignment_items_tx(tx, teaching_assignment_id).await?;
    let clash: bool = sqlx::query_scalar(
        "SELECT EXISTS ( \
             SELECT 1 FROM assessment_items \
             WHERE teaching_assignment_id = $1 \
               AND deleted_at IS NULL \
               AND LOWER(TRIM(name)) = LOWER(TRIM($2)) \
               AND ($3::uuid IS NULL OR id <> $3) \
         )",
    )
    .bind(teaching_assignment_id)
    .bind(name)
    .bind(except_id)
    .fetch_one(&mut **tx)
    .await?;
    if clash {
        return Err(AppError::conflict("ASSESSMENT_NAME_TAKEN"));
    }
    Ok(())
}

pub(crate) async fn count_scores_by_items(
    pool: &PgPool,
    item_ids: &[Uuid],
) -> Result<HashMap<Uuid, ItemScoreCounts>, AppError> {
    if item_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, ItemCountRow>(
        "SELECT assessment_item_id, \
         COUNT(*) AS total, \
         COUNT(*) FILTER (WHERE score IS NOT NULL OR adjusted_score IS NOT NULL) AS graded \
         FROM student_scores \
         WHERE assessment_item_id = ANY($1) AND deleted_at IS NULL \
         GROUP BY assessment_item_id",
    )
    .bind(item_ids)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|row| {
            (
                row.assessment_item_id,
                ItemScoreCounts {
                    total: row.total,
                    graded: row.graded,
                },
            )
        })
        .collect())
}
