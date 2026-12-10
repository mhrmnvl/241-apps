use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::platform::academic_lookup::AcademicLookupPort;
use crate::shared::grading::ReportCardScoreRow;
use crate::shared::grading_query::find_latest_submissions;
use crate::shared::rapor_assemble::cocurricular_predicate;
use crate::shared::rapor_types::{PrintedAbsenceDto, PrintedCocurricularDto};
use crate::shared::submission_rows::to_report_card_rows;
use crate::shared::types::CocurricularLevel;

#[derive(sqlx::FromRow)]
struct ActivityRow {
    id: Uuid,
    dimension: String,
    description: String,
}

#[derive(sqlx::FromRow)]
struct CocurrScoreRow {
    activity_id: Uuid,
    enrollment_id: Uuid,
    level: String,
}

#[derive(sqlx::FromRow)]
struct AttendanceRow {
    enrollment_id: Uuid,
    sick: i64,
    excused: i64,
    absent: i64,
}

pub async fn load_cocurriculars(
    pool: &PgPool,
    classroom_id: Uuid,
    semester_id: Uuid,
    enrollment_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<PrintedCocurricularDto>>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let activities = sqlx::query_as::<_, ActivityRow>(
        "SELECT id, dimension, description \
         FROM cocurricular_activities \
         WHERE classroom_id = $1 AND semester_id = $2 AND deleted_at IS NULL \
         ORDER BY created_at ASC, id ASC",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    if activities.is_empty() {
        return Ok(HashMap::new());
    }
    let act_ids: Vec<Uuid> = activities.iter().map(|a| a.id).collect();
    let scores = sqlx::query_as::<_, CocurrScoreRow>(
        "SELECT activity_id, enrollment_id, level \
         FROM cocurricular_scores \
         WHERE activity_id = ANY($1) AND enrollment_id = ANY($2)",
    )
    .bind(&act_ids)
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    let mut score_map = HashMap::with_capacity(scores.len());
    for row in scores {
        score_map.insert(
            (row.activity_id, row.enrollment_id),
            CocurricularLevel::from_db(&row.level)?,
        );
    }
    Ok(group_cocurriculars(&activities, &score_map, enrollment_ids))
}

fn group_cocurriculars(
    activities: &[ActivityRow],
    score_map: &HashMap<(Uuid, Uuid), CocurricularLevel>,
    enrollment_ids: &[Uuid],
) -> HashMap<Uuid, Vec<PrintedCocurricularDto>> {
    let mut out = HashMap::with_capacity(enrollment_ids.len());
    for &enr_id in enrollment_ids {
        let items = activities
            .iter()
            .filter_map(|act| {
                let level = *score_map.get(&(act.id, enr_id))?;
                Some(PrintedCocurricularDto {
                    dimension: act.dimension.clone(),
                    level,
                    predicate: cocurricular_predicate(level).to_owned(),
                    description: act.description.clone(),
                })
            })
            .collect();
        out.insert(enr_id, items);
    }
    out
}

pub async fn load_attendance_counts(
    pool: &PgPool,
    enrollment_ids: &[Uuid],
) -> Result<HashMap<Uuid, PrintedAbsenceDto>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let rows = sqlx::query_as::<_, AttendanceRow>(
        "SELECT enrollment_id, \
         COUNT(*) FILTER (WHERE status = 'SICK') AS sick, \
         COUNT(*) FILTER (WHERE status = 'EXCUSED') AS excused, \
         COUNT(*) FILTER (WHERE status = 'ABSENT') AS absent \
         FROM attendances \
         WHERE enrollment_id = ANY($1) AND deleted_at IS NULL \
         GROUP BY enrollment_id",
    )
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    let mut out = HashMap::with_capacity(rows.len());
    for row in rows {
        out.insert(
            row.enrollment_id,
            PrintedAbsenceDto {
                sick_days: i32::try_from(row.sick).unwrap_or(i32::MAX),
                excused_days: i32::try_from(row.excused).unwrap_or(i32::MAX),
                absent_days: i32::try_from(row.absent).unwrap_or(i32::MAX),
            },
        );
    }
    Ok(out)
}

pub async fn find_submitted_scores_batch(
    pool: &PgPool,
    academic: &dyn AcademicLookupPort,
    enrollment_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<ReportCardScoreRow>>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let ta_ids = sqlx::query_scalar::<_, Uuid>(
        "SELECT DISTINCT s.teaching_assignment_id \
         FROM score_submissions s \
         WHERE EXISTS ( \
             SELECT 1 FROM unnest($1::uuid[]) AS e(id) \
             WHERE s.rows @> jsonb_build_array(jsonb_build_object('enrollmentId', e.id)) \
         ) \
         ORDER BY s.teaching_assignment_id ASC",
    )
    .bind(enrollment_ids)
    .fetch_all(pool)
    .await?;
    if ta_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let (latest, assignments) = tokio::try_join!(
        find_latest_submissions(pool, &ta_ids),
        academic.list_teaching_assignments(&ta_ids),
    )?;
    let mut out = HashMap::with_capacity(enrollment_ids.len());
    for &enr_id in enrollment_ids {
        let mut rows = Vec::new();
        for assignment in &assignments {
            if let Some(sub) = latest.get(&assignment.id) {
                rows.extend(to_report_card_rows(sub, enr_id, assignment));
            }
        }
        out.insert(enr_id, rows);
    }
    Ok(out)
}
