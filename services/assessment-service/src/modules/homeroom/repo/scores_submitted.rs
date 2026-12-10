use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::platform::academic_lookup::AcademicLookupPort;
use crate::shared::grading::ReportCardScoreRow;
use crate::shared::grading_query::find_latest_submissions;
use crate::shared::submission_rows::to_report_card_rows;

pub(crate) async fn find_submitted_scores_batch(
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
    let mut by_enrollment: HashMap<Uuid, Vec<ReportCardScoreRow>> =
        HashMap::with_capacity(enrollment_ids.len());
    for &enrollment_id in enrollment_ids {
        let mut rows = Vec::new();
        for assignment in &assignments {
            if let Some(submission) = latest.get(&assignment.id) {
                rows.extend(to_report_card_rows(submission, enrollment_id, assignment));
            }
        }
        by_enrollment.insert(enrollment_id, rows);
    }
    Ok(by_enrollment)
}
