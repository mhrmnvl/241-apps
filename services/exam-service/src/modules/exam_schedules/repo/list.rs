use jiff::Timestamp;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_activities::types_in_category;
use crate::modules::exam_schedules::domain::{ExamSchedule, ExamScheduleStatus};
use crate::platform::academic::TeachingAssignmentRef;
use crate::shared::policy::ExamCategory;

use super::{SCHEDULE_SELECT, ScheduleRow};

pub(crate) struct ScheduleListFilter {
    pub(crate) classroom_id: Option<Uuid>,
    pub(crate) package_id: Option<Uuid>,
    pub(crate) status: Option<ExamScheduleStatus>,
    pub(crate) from_date: Option<Timestamp>,
    pub(crate) to_date: Option<Timestamp>,
    pub(crate) category: Option<ExamCategory>,
    pub(crate) allowed_pairs: Option<Vec<TeachingAssignmentRef>>,
    pub(crate) limit: i64,
    pub(crate) offset: i64,
}

#[derive(Debug, Clone)]
pub struct ExamScheduleGradingQuery {
    pub semester_id: Uuid,
    pub pairs: Option<Vec<TeachingAssignmentRef>>,
    pub now: Timestamp,
    pub page: i64,
    pub limit: i64,
    pub category: Option<ExamCategory>,
}

const FIND_ALL_WHERE: &str = "
    WHERE ($1::uuid IS NULL OR s.classroom_id = $1)
      AND ($2::uuid IS NULL OR s.package_id = $2)
      AND ($3::text IS NULL OR s.status = $3)
      AND ($4::timestamptz IS NULL OR s.ends_at >= $4)
      AND ($5::timestamptz IS NULL OR s.starts_at <= $5)
      AND ($6::text[] IS NULL OR s.type = ANY($6))
      AND (
          NOT $7::bool
          OR EXISTS (
              SELECT 1
              FROM UNNEST($8::uuid[], $9::uuid[]) AS ap(classroom_id, subject_id)
              WHERE s.classroom_id = ap.classroom_id
                AND COALESCE(p.subject_id, a.subject_id) = ap.subject_id
          )
      )
";

const GRADING_WHERE: &str = "
    WHERE s.semester_id = $1
      AND s.package_id IS NOT NULL
      AND ($2::text[] IS NULL OR s.type = ANY($2))
      AND (
          EXISTS (SELECT 1 FROM exam_sessions es WHERE es.schedule_id = s.id)
          OR s.kind = 'MAKEUP'
          OR s.ends_at <= $3
      )
      AND (
          NOT $4::bool
          OR EXISTS (
              SELECT 1
              FROM UNNEST($5::uuid[], $6::uuid[]) AS ap(classroom_id, subject_id)
              WHERE s.classroom_id = ap.classroom_id
                AND p.subject_id = ap.subject_id
          )
      )
";

fn split_pairs(pairs: Option<&[TeachingAssignmentRef]>) -> (bool, Vec<Uuid>, Vec<Uuid>) {
    match pairs {
        None => (false, Vec::new(), Vec::new()),
        Some(list) => {
            let rooms = list.iter().map(|p| p.classroom_id).collect();
            let subjs = list.iter().map(|p| p.subject_id).collect();
            (true, rooms, subjs)
        }
    }
}

fn category_types(category: Option<ExamCategory>) -> Option<Vec<String>> {
    category.map(|c| {
        types_in_category(c)
            .iter()
            .map(|s| (*s).to_owned())
            .collect()
    })
}

async fn count_all(
    pool: &PgPool,
    filter: &ScheduleListFilter,
    types: Option<&[String]>,
    pair_args: &(bool, Vec<Uuid>, Vec<Uuid>),
) -> Result<i64, AppError> {
    let sql = format!(
        "SELECT COUNT(*)
         FROM exam_schedules s
         LEFT JOIN exam_packages p ON p.id = s.package_id
         LEFT JOIN exam_activities a ON a.id = s.activity_id
         {FIND_ALL_WHERE}"
    );
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(filter.classroom_id)
        .bind(filter.package_id)
        .bind(filter.status.map(ExamScheduleStatus::as_str))
        .bind((filter.from_date).map(jiff_sqlx::Timestamp::from))
        .bind((filter.to_date).map(jiff_sqlx::Timestamp::from))
        .bind(types)
        .bind(pair_args.0)
        .bind(&pair_args.1)
        .bind(&pair_args.2)
        .fetch_one(pool)
        .await?;
    Ok(total)
}

pub(crate) async fn find_all(
    pool: &PgPool,
    filter: &ScheduleListFilter,
) -> Result<(Vec<ExamSchedule>, i64), AppError> {
    if filter.allowed_pairs.as_ref().is_some_and(Vec::is_empty) {
        return Ok((Vec::new(), 0));
    }
    let types = category_types(filter.category);
    let pair_args = split_pairs(filter.allowed_pairs.as_deref());
    let total = count_all(pool, filter, types.as_deref(), &pair_args).await?;
    let sql = format!(
        "{SCHEDULE_SELECT} {FIND_ALL_WHERE} ORDER BY s.starts_at DESC, s.id ASC LIMIT $10 OFFSET $11"
    );
    let rows: Vec<ScheduleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(filter.classroom_id)
        .bind(filter.package_id)
        .bind(filter.status.map(ExamScheduleStatus::as_str))
        .bind((filter.from_date).map(jiff_sqlx::Timestamp::from))
        .bind((filter.to_date).map(jiff_sqlx::Timestamp::from))
        .bind(&types)
        .bind(pair_args.0)
        .bind(&pair_args.1)
        .bind(&pair_args.2)
        .bind(filter.limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await?;
    let data = rows
        .into_iter()
        .map(ScheduleRow::into_entity)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((data, total))
}

async fn count_for_grading(
    pool: &PgPool,
    query: &ExamScheduleGradingQuery,
    types: Option<&[String]>,
    pair_args: &(bool, Vec<Uuid>, Vec<Uuid>),
) -> Result<i64, AppError> {
    let sql = format!(
        "SELECT COUNT(*)
         FROM exam_schedules s
         LEFT JOIN exam_packages p ON p.id = s.package_id
         {GRADING_WHERE}"
    );
    let total: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(query.semester_id)
        .bind(types)
        .bind(jiff_sqlx::Timestamp::from(query.now))
        .bind(pair_args.0)
        .bind(&pair_args.1)
        .bind(&pair_args.2)
        .fetch_one(pool)
        .await?;
    Ok(total)
}

pub(crate) async fn find_for_grading(
    pool: &PgPool,
    query: &ExamScheduleGradingQuery,
) -> Result<(Vec<ExamSchedule>, i64), AppError> {
    if query.pairs.as_ref().is_some_and(Vec::is_empty) {
        return Ok((Vec::new(), 0));
    }
    let page = query.page.max(1);
    let limit = query.limit.clamp(1, 1000);
    let offset = (page - 1).saturating_mul(limit);
    let types = category_types(query.category);
    let pair_args = split_pairs(query.pairs.as_deref());
    let total = count_for_grading(pool, query, types.as_deref(), &pair_args).await?;
    let sql = format!(
        "{SCHEDULE_SELECT} {GRADING_WHERE} ORDER BY s.starts_at DESC, s.id ASC LIMIT $7 OFFSET $8"
    );
    let rows: Vec<ScheduleRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(query.semester_id)
        .bind(&types)
        .bind(jiff_sqlx::Timestamp::from(query.now))
        .bind(pair_args.0)
        .bind(&pair_args.1)
        .bind(&pair_args.2)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;
    let data = rows
        .into_iter()
        .map(ScheduleRow::into_entity)
        .collect::<Result<Vec<_>, _>>()?;
    Ok((data, total))
}
