use platform_core::error::AppError;
use platform_core::pagination::NormalizedPagination;
use service_clients::assessment::ReceiveExamScoreRequest;
use sqlx::{PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

use super::groups::ExamScoreGroupDto;

const EXAM_SCORE_COLS: &str = "id, exam_session_id, enrollment_id, student_id, student_name, \
     student_nis, subject_id, grade_id, classroom_id, semester_id, exam_title, event_id, \
     event_name, exam_type, raw_score, max_score, score, graded_at";

const UPSERT_EXAM_SCORE_SQL: &str = "INSERT INTO exam_scores ( \
         exam_session_id, enrollment_id, student_id, student_name, student_nis, \
         subject_id, grade_id, classroom_id, semester_id, exam_title, \
         event_id, event_name, exam_type, raw_score, max_score, score, graded_at, updated_at \
     ) VALUES ( \
         $1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, now() \
     ) \
     ON CONFLICT (exam_session_id) DO UPDATE SET \
         enrollment_id = EXCLUDED.enrollment_id, \
         student_id = EXCLUDED.student_id, \
         student_name = EXCLUDED.student_name, \
         student_nis = EXCLUDED.student_nis, \
         subject_id = EXCLUDED.subject_id, \
         grade_id = EXCLUDED.grade_id, \
         classroom_id = EXCLUDED.classroom_id, \
         semester_id = EXCLUDED.semester_id, \
         exam_title = EXCLUDED.exam_title, \
         event_id = EXCLUDED.event_id, \
         event_name = EXCLUDED.event_name, \
         exam_type = EXCLUDED.exam_type, \
         raw_score = EXCLUDED.raw_score, \
         max_score = EXCLUDED.max_score, \
         score = EXCLUDED.score, \
         graded_at = EXCLUDED.graded_at, \
         updated_at = now() \
     RETURNING id, exam_session_id, enrollment_id, student_id, student_name, \
         student_nis, subject_id, grade_id, classroom_id, semester_id, exam_title, event_id, \
         event_name, exam_type, raw_score, max_score, score, graded_at";

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct ExamScoreRow {
    pub id: Uuid,
    pub exam_session_id: Uuid,
    pub enrollment_id: Uuid,
    pub student_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub subject_id: Uuid,
    pub grade_id: Uuid,
    pub classroom_id: Uuid,
    pub semester_id: Uuid,
    pub exam_title: String,
    pub event_id: Option<Uuid>,
    pub event_name: Option<String>,
    pub exam_type: Option<String>,
    pub raw_score: f64,
    pub max_score: f64,
    pub score: f64,
    pub graded_at: jiff_sqlx::Timestamp,
}

#[derive(Debug, Clone)]
pub(crate) struct ExamScorePageFilter {
    pub semester_id: Option<Uuid>,
    pub grade_id: Option<Uuid>,
    pub classroom_id: Option<Uuid>,
    pub subject_id: Option<Uuid>,
    pub pairs: Option<Vec<(Uuid, Uuid)>>,
}

pub(crate) async fn upsert_exam_score(
    pool: &PgPool,
    input: &ReceiveExamScoreRequest,
) -> Result<ExamScoreRow, AppError> {
    let row = sqlx::query_as::<_, ExamScoreRow>(UPSERT_EXAM_SCORE_SQL)
        .bind(input.exam_session_id)
        .bind(input.enrollment_id)
        .bind(input.student_id)
        .bind(&input.student_name)
        .bind(&input.student_nis)
        .bind(input.subject_id)
        .bind(input.grade_id)
        .bind(input.classroom_id)
        .bind(input.semester_id)
        .bind(&input.exam_title)
        .bind(input.event_id)
        .bind(&input.event_name)
        .bind(&input.exam_type)
        .bind(input.raw_score)
        .bind(input.max_score)
        .bind(input.score)
        .bind(jiff_sqlx::Timestamp::from(input.graded_at))
        .fetch_one(pool)
        .await?;
    Ok(row)
}

fn push_filters(qb: &mut QueryBuilder<Postgres>, filter: &ExamScorePageFilter) {
    qb.push(" WHERE TRUE");
    if let Some(sem_id) = filter.semester_id {
        qb.push(" AND semester_id = ").push_bind(sem_id);
    }
    if let Some(grade_id) = filter.grade_id {
        qb.push(" AND grade_id = ").push_bind(grade_id);
    }
    if let Some(classroom_id) = filter.classroom_id {
        qb.push(" AND classroom_id = ").push_bind(classroom_id);
    }
    if let Some(subject_id) = filter.subject_id {
        qb.push(" AND subject_id = ").push_bind(subject_id);
    }
    if let Some(ref pairs) = filter.pairs {
        let classroom_ids: Vec<Uuid> = pairs.iter().map(|(cls, _)| *cls).collect();
        let subject_ids: Vec<Uuid> = pairs.iter().map(|(_, sub)| *sub).collect();
        qb.push(" AND (classroom_id, subject_id) IN (SELECT * FROM UNNEST(")
            .push_bind(classroom_ids)
            .push("::uuid[], ")
            .push_bind(subject_ids)
            .push("::uuid[]))");
    }
}

pub(crate) async fn find_page(
    pool: &PgPool,
    filter: &ExamScorePageFilter,
    page: NormalizedPagination,
) -> Result<(Vec<ExamScoreRow>, i64), AppError> {
    if matches!(filter.pairs.as_deref(), Some([])) {
        return Ok((Vec::new(), 0));
    }
    let mut count_qb = QueryBuilder::<Postgres>::new("SELECT COUNT(*) FROM exam_scores");
    push_filters(&mut count_qb, filter);
    let total: i64 = count_qb.build_query_scalar().fetch_one(pool).await?;

    let mut list_qb =
        QueryBuilder::<Postgres>::new(format!("SELECT {EXAM_SCORE_COLS} FROM exam_scores"));
    push_filters(&mut list_qb, filter);
    list_qb
        .push(" ORDER BY graded_at DESC, id ASC LIMIT ")
        .push_bind(page.limit)
        .push(" OFFSET ")
        .push_bind(page.offset);
    let rows = list_qb
        .build_query_as::<ExamScoreRow>()
        .fetch_all(pool)
        .await?;
    Ok((rows, total))
}

pub(crate) async fn find_groups(
    pool: &PgPool,
    filter: &ExamScorePageFilter,
) -> Result<Vec<ExamScoreGroupDto>, AppError> {
    if matches!(filter.pairs.as_deref(), Some([])) {
        return Ok(Vec::new());
    }
    let mut qb = QueryBuilder::<Postgres>::new(
        "SELECT DISTINCT ON (semester_id, event_id, grade_id, classroom_id, subject_id) \
         semester_id, event_id, event_name, exam_type, exam_title, grade_id, classroom_id, \
         subject_id FROM exam_scores",
    );
    push_filters(&mut qb, filter);
    qb.push(
        " ORDER BY semester_id, event_id, grade_id, classroom_id, subject_id, \
         graded_at DESC, id ASC",
    );
    Ok(qb.build_query_as().fetch_all(pool).await?)
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct StoredExamPeriod {
    pub event_id: Option<Uuid>,
    pub event_name: Option<String>,
    pub exam_type: Option<String>,
}

pub(crate) async fn find_stored_exam_period(
    pool: &PgPool,
    classroom_id: Uuid,
    subject_id: Uuid,
    semester_id: Uuid,
    exam_title: &str,
) -> Result<Option<StoredExamPeriod>, AppError> {
    let row = sqlx::query_as::<_, StoredExamPeriod>(
        "SELECT event_id, event_name, exam_type FROM exam_scores \
         WHERE classroom_id = $1 AND subject_id = $2 AND semester_id = $3 AND exam_title = $4 \
         ORDER BY updated_at DESC, id ASC LIMIT 1",
    )
    .bind(classroom_id)
    .bind(subject_id)
    .bind(semester_id)
    .bind(exam_title)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}
