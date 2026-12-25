use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use sqlx::{PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct StudentScoreRow {
    pub id: Uuid,
    pub enrollment_id: Uuid,
    pub assessment_item_id: Uuid,
    pub score: Option<f64>,
    pub adjusted_score: Option<f64>,
    pub note: Option<String>,
    pub corrected_by_id: Option<Uuid>,
    pub corrected_at: Option<jiff_sqlx::Timestamp>,
    pub created_at: jiff_sqlx::Timestamp,
    pub updated_at: jiff_sqlx::Timestamp,
    pub item_teaching_assignment_id: Uuid,
    pub item_name: String,
    pub item_type: String,
    pub item_weight: f64,
    pub item_max_score: f64,
    pub item_material: Option<String>,
    pub item_kktp: Option<i32>,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct ItemEnrollmentScoreRow {
    pub id: Uuid,
    pub enrollment_id: Uuid,
    pub score: Option<f64>,
    pub adjusted_score: Option<f64>,
    pub note: Option<String>,
}

const SCORE_SELECT: &str = "SELECT ss.id, ss.enrollment_id, ss.assessment_item_id, ss.score, ss.adjusted_score, \
     ss.note, ss.corrected_by_id, ss.corrected_at, ss.created_at, ss.updated_at, \
     ai.teaching_assignment_id AS item_teaching_assignment_id, ai.name AS item_name, \
     ai.type AS item_type, ai.weight AS item_weight, ai.max_score AS item_max_score, \
     ai.material AS item_material, ai.kktp AS item_kktp \
     FROM student_scores ss \
     INNER JOIN assessment_items ai ON ai.id = ss.assessment_item_id";

pub(crate) fn resolve_enrollment_filter(
    enrollment_id: Option<Uuid>,
    scoped_ids: Option<&[Uuid]>,
) -> Option<Vec<Uuid>> {
    match (scoped_ids, enrollment_id) {
        (None, None) => None,
        (None, Some(eid)) => Some(vec![eid]),
        (Some(ids), None) => Some(ids.to_vec()),
        (Some(ids), Some(eid)) => {
            if ids.contains(&eid) {
                Some(vec![eid])
            } else {
                Some(Vec::new())
            }
        }
    }
}

fn push_score_filters(
    qb: &mut QueryBuilder<Postgres>,
    assessment_item_id: Option<Uuid>,
    enrollment_filter: Option<&[Uuid]>,
    assignment_filter: Option<&[Uuid]>,
) {
    qb.push(" WHERE ss.deleted_at IS NULL AND ai.deleted_at IS NULL");
    if let Some(aid) = assessment_item_id {
        qb.push(" AND ss.assessment_item_id = ").push_bind(aid);
    }
    if let Some(ids) = enrollment_filter {
        qb.push(" AND ss.enrollment_id = ANY(")
            .push_bind(ids)
            .push(")");
    }
    if let Some(ids) = assignment_filter {
        qb.push(" AND ai.teaching_assignment_id = ANY(")
            .push_bind(ids)
            .push(")");
    }
}

pub(crate) async fn find_scores_page(
    pool: &PgPool,
    assessment_item_id: Option<Uuid>,
    enrollment_filter: Option<&[Uuid]>,
    assignment_filter: Option<&[Uuid]>,
    page: NormalizedPagination,
) -> Result<(Vec<StudentScoreRow>, i64), AppError> {
    if matches!(enrollment_filter, Some([])) {
        return Ok((Vec::new(), 0));
    }
    let mut count_qb = QueryBuilder::<Postgres>::new(
        "SELECT COUNT(*) FROM student_scores ss \
         INNER JOIN assessment_items ai ON ai.id = ss.assessment_item_id",
    );
    push_score_filters(
        &mut count_qb,
        assessment_item_id,
        enrollment_filter,
        assignment_filter,
    );
    let total: i64 = count_qb.build_query_scalar().fetch_one(pool).await?;

    let mut list_qb = QueryBuilder::<Postgres>::new(SCORE_SELECT);
    push_score_filters(
        &mut list_qb,
        assessment_item_id,
        enrollment_filter,
        assignment_filter,
    );
    list_qb
        .push(" ORDER BY ss.id ASC LIMIT ")
        .push_bind(page.limit)
        .push(" OFFSET ")
        .push_bind(page.offset);
    let rows = list_qb
        .build_query_as::<StudentScoreRow>()
        .fetch_all(pool)
        .await?;
    Ok((rows, total))
}

pub(crate) async fn find_score_by_id(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<StudentScoreRow>, AppError> {
    let sql = format!(
        "{SCORE_SELECT} WHERE ss.id = $1 AND ss.deleted_at IS NULL AND ai.deleted_at IS NULL"
    );
    Ok(
        sqlx::query_as::<_, StudentScoreRow>(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_optional(pool)
            .await?,
    )
}

pub(crate) async fn find_scores_for_item_enrollments(
    pool: &PgPool,
    assessment_item_id: Uuid,
    enrollment_ids: &[Uuid],
) -> Result<Vec<ItemEnrollmentScoreRow>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(Vec::new());
    }
    Ok(sqlx::query_as::<_, ItemEnrollmentScoreRow>(
        "SELECT id, enrollment_id, score, adjusted_score, note \
         FROM student_scores \
         WHERE assessment_item_id = $1 AND enrollment_id = ANY($2) AND deleted_at IS NULL",
    )
    .bind(assessment_item_id)
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?)
}
