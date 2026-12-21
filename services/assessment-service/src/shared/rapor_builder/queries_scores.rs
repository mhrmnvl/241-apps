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
    dimension: String,
    description: String,
    submitted_scores: Option<serde_json::Value>,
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
        "SELECT dimension, description, submitted_scores \
         FROM cocurricular_activities \
         WHERE classroom_id = $1 AND semester_id = $2 \
           AND submitted_at IS NOT NULL AND deleted_at IS NULL \
         ORDER BY created_at ASC, id ASC",
    )
    .bind(classroom_id)
    .bind(semester_id)
    .fetch_all(pool)
    .await?;
    if activities.is_empty() {
        return Ok(HashMap::new());
    }
    let mut parsed = Vec::with_capacity(activities.len());
    for act in activities {
        let mut levels = HashMap::new();
        if let Some(serde_json::Value::Object(map)) = act.submitted_scores {
            for (k, v) in map {
                if let (Ok(enr_id), Some(code)) = (Uuid::parse_str(&k), v.as_str()) {
                    levels.insert(enr_id, CocurricularLevel::from_db(code)?);
                }
            }
        }
        parsed.push((act.dimension, act.description, levels));
    }
    let mut out = HashMap::with_capacity(enrollment_ids.len());
    for &enr_id in enrollment_ids {
        let items = parsed
            .iter()
            .filter_map(|(dimension, description, levels)| {
                let level = *levels.get(&enr_id)?;
                Some(PrintedCocurricularDto {
                    dimension: dimension.clone(),
                    level,
                    predicate: cocurricular_predicate(level).to_owned(),
                    description: description.clone(),
                })
            })
            .collect();
        out.insert(enr_id, items);
    }
    Ok(out)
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
