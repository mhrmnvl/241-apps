use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use platform_core::error::AppError;
use tokio::task::JoinSet;
use uuid::Uuid;

use super::queries_scores::find_submitted_scores_batch;
use crate::platform::academic_lookup::SemesterTypeCode;
use crate::platform::enrollment_lookup::{
    EnrollmentLookupPort, EnrollmentSearchQuery, EnrollmentSummary,
};
use crate::shared::grading::{
    ReportCardScoreRow, calculate_subject_grades, group_scores_by_subject,
};
use crate::shared::grading_query::resolve_passing_scores_for_rows;
use crate::shared::rapor_types::RekapScores;
use crate::state::AssessmentState;

const HISTORY_LIMIT: i64 = 50;
const HISTORY_CONCURRENCY: usize = 4;

const fn semester_kind(type_code: SemesterTypeCode) -> &'static str {
    match type_code {
        SemesterTypeCode::Even => "genap",
        SemesterTypeCode::Odd => "ganjil",
    }
}

async fn load_published_enrollment_ids(
    state: &AssessmentState,
    enrollment_ids: &[Uuid],
) -> Result<HashSet<Uuid>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(HashSet::new());
    }
    let ids = sqlx::query_scalar::<_, Uuid>(
        "SELECT enrollment_id \
         FROM report_cards \
         WHERE enrollment_id = ANY($1) AND is_published = TRUE AND deleted_at IS NULL",
    )
    .bind(enrollment_ids)
    .fetch_all(&state.pool)
    .await?;
    Ok(ids.into_iter().collect())
}

async fn fetch_history(
    enrollments: Arc<dyn EnrollmentLookupPort>,
    student_id: Uuid,
) -> Result<(Uuid, Vec<EnrollmentSummary>), AppError> {
    let query = EnrollmentSearchQuery {
        student_id: Some(student_id),
        limit: Some(HISTORY_LIMIT),
        ..Default::default()
    };
    Ok((student_id, enrollments.search(&query).await?))
}

async fn load_histories(
    enrollments: &Arc<dyn EnrollmentLookupPort>,
    student_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<EnrollmentSummary>>, AppError> {
    let mut histories = HashMap::with_capacity(student_ids.len());
    let mut tasks = JoinSet::new();
    for &student_id in student_ids {
        if tasks.len() >= HISTORY_CONCURRENCY
            && let Some(done) = tasks.join_next().await
        {
            let (id, list) = done.map_err(|err| AppError::internal(err.to_string()))??;
            histories.insert(id, list);
        }
        tasks.spawn(fetch_history(Arc::clone(enrollments), student_id));
    }
    while let Some(done) = tasks.join_next().await {
        let (id, list) = done.map_err(|err| AppError::internal(err.to_string()))??;
        histories.insert(id, list);
    }
    Ok(histories)
}

fn collect_unique_ids(
    histories: &HashMap<Uuid, Vec<EnrollmentSummary>>,
) -> (Vec<Uuid>, Vec<Uuid>, Vec<Uuid>) {
    let (mut enr, mut cls, mut sem) = (HashSet::new(), HashSet::new(), HashSet::new());
    for item in histories.values().flatten() {
        enr.insert(item.id);
        cls.insert(item.classroom_id);
        sem.insert(item.semester_id);
    }
    (
        enr.into_iter().collect(),
        cls.into_iter().collect(),
        sem.into_iter().collect(),
    )
}

fn grade_history_entry(
    score_rows: &[ReportCardScoreRow],
    passing_map: &HashMap<(Uuid, Uuid, Uuid), i32>,
    default_passing_score: i32,
) -> Vec<(Uuid, f64)> {
    let grouped = group_scores_by_subject(score_rows, |assignment, subject_id| {
        assignment
            .passing_score
            .or_else(|| {
                passing_map
                    .get(&(
                        assignment.classroom.grade_id,
                        assignment.classroom.academic_year_id,
                        subject_id,
                    ))
                    .copied()
            })
            .unwrap_or(default_passing_score)
    });
    calculate_subject_grades(&grouped)
        .into_iter()
        .map(|row| (row.subject_id, row.score_value))
        .collect()
}

fn assemble_rekap_matrices(
    histories: HashMap<Uuid, Vec<EnrollmentSummary>>,
    published: &HashSet<Uuid>,
    level_map: &HashMap<Uuid, Option<i32>>,
    kind_map: &HashMap<Uuid, &'static str>,
    submitted: &HashMap<Uuid, Vec<ReportCardScoreRow>>,
    passing_map: &HashMap<(Uuid, Uuid, Uuid), i32>,
    default_passing_score: i32,
) -> HashMap<Uuid, RekapScores> {
    let mut out = HashMap::with_capacity(histories.len());
    for (student_id, list) in histories {
        let mut matrix = RekapScores::new();
        for past in list {
            if !published.contains(&past.id) {
                continue;
            }
            let Some(Some(level)) = level_map.get(&past.classroom_id) else {
                continue;
            };
            let Some(&kind) = kind_map.get(&past.semester_id) else {
                continue;
            };
            let rows = submitted.get(&past.id).map_or(&[][..], Vec::as_slice);
            for (subject_id, score_value) in
                grade_history_entry(rows, passing_map, default_passing_score)
            {
                matrix
                    .entry(subject_id.to_string())
                    .or_default()
                    .insert(format!("{level}-{kind}"), score_value);
            }
        }
        out.insert(student_id, matrix);
    }
    out
}

pub async fn build_rekap_for_students(
    state: &AssessmentState,
    student_ids: &[Uuid],
    default_passing_score: i32,
) -> Result<HashMap<Uuid, RekapScores>, AppError> {
    let mut seen = HashSet::new();
    let unique_students: Vec<Uuid> = student_ids
        .iter()
        .copied()
        .filter(|id| seen.insert(*id))
        .collect();
    if unique_students.is_empty() {
        return Ok(HashMap::new());
    }
    let histories = load_histories(&state.enrollments, &unique_students).await?;
    let (all_enr_ids, cls_ids, sem_ids) = collect_unique_ids(&histories);
    let published = load_published_enrollment_ids(state, &all_enr_ids).await?;
    if published.is_empty() {
        return Ok(HashMap::new());
    }
    let published_list: Vec<Uuid> = published.iter().copied().collect();
    let (classrooms, semesters, submitted) = tokio::try_join!(
        state.academic.list_classrooms(&cls_ids),
        state.academic.list_semesters(&sem_ids),
        find_submitted_scores_batch(&state.pool, state.academic.as_ref(), &published_list),
    )?;
    let flat_rows: Vec<ReportCardScoreRow> = submitted.values().flatten().cloned().collect();
    let passing_map = resolve_passing_scores_for_rows(state.academic.as_ref(), &flat_rows).await?;
    let level_map: HashMap<Uuid, Option<i32>> = classrooms
        .into_iter()
        .map(|c| (c.id, c.grade_level))
        .collect();
    let kind_map: HashMap<Uuid, &'static str> = semesters
        .into_iter()
        .map(|s| (s.id, semester_kind(s.type_code)))
        .collect();
    Ok(assemble_rekap_matrices(
        histories,
        &published,
        &level_map,
        &kind_map,
        &submitted,
        &passing_map,
        default_passing_score,
    ))
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use async_trait::async_trait;

    use super::*;
    use crate::platform::enrollment_lookup::ClassroomEnrollmentCount;

    struct DelayedEnrollmentPort {
        inflight: AtomicUsize,
        max_inflight: AtomicUsize,
    }

    impl DelayedEnrollmentPort {
        fn new() -> Self {
            Self {
                inflight: AtomicUsize::new(0),
                max_inflight: AtomicUsize::new(0),
            }
        }
    }

    #[async_trait]
    impl EnrollmentLookupPort for DelayedEnrollmentPort {
        async fn find_summary(&self, _id: Uuid) -> Result<Option<EnrollmentSummary>, AppError> {
            Ok(None)
        }

        async fn find_active_by_student(
            &self,
            _student_id: Uuid,
            _semester_id: Option<Uuid>,
        ) -> Result<Option<EnrollmentSummary>, AppError> {
            Ok(None)
        }

        async fn search(
            &self,
            query: &EnrollmentSearchQuery,
        ) -> Result<Vec<EnrollmentSummary>, AppError> {
            let now = self.inflight.fetch_add(1, Ordering::SeqCst) + 1;
            self.max_inflight.fetch_max(now, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(30)).await;
            self.inflight.fetch_sub(1, Ordering::SeqCst);
            let Some(student_id) = query.student_id else {
                return Ok(Vec::new());
            };
            Ok(vec![EnrollmentSummary {
                id: Uuid::new_v4(),
                student_id,
                classroom_id: Uuid::new_v4(),
                semester_id: Uuid::new_v4(),
                status: Some("ACTIVE".to_owned()),
                student_user_id: None,
                student_nis: None,
                student_nisn: None,
                student_gender: None,
                student_name: None,
                student_birth_place: None,
                student_birth_date: None,
            }])
        }

        async fn count_by_classrooms(
            &self,
            _classroom_ids: &[Uuid],
            _semester_id: Uuid,
        ) -> Result<Vec<ClassroomEnrollmentCount>, AppError> {
            Ok(Vec::new())
        }

        async fn list_by_classroom(
            &self,
            _classroom_id: Uuid,
            _semester_id: Option<Uuid>,
            _limit: Option<i64>,
        ) -> Result<Vec<EnrollmentSummary>, AppError> {
            Ok(Vec::new())
        }

        async fn list_by_ids(&self, _ids: &[Uuid]) -> Result<Vec<EnrollmentSummary>, AppError> {
            Ok(Vec::new())
        }

        async fn count_active(&self, _ids: &[Uuid]) -> Result<i64, AppError> {
            Ok(0)
        }
    }

    #[tokio::test]
    async fn load_histories_runs_with_bounded_concurrency() {
        let mock = Arc::new(DelayedEnrollmentPort::new());
        let port: Arc<dyn EnrollmentLookupPort> = Arc::clone(&mock) as _;
        let students: Vec<Uuid> = (0..9).map(|_| Uuid::new_v4()).collect();
        let histories = load_histories(&port, &students).await;
        assert!(histories.is_ok());
        let map = histories.unwrap_or_default();
        assert_eq!(map.len(), 9);
        for student_id in &students {
            assert_eq!(map.get(student_id).map(Vec::len), Some(1));
        }
        let peak = mock.max_inflight.load(Ordering::SeqCst);
        assert!(
            peak >= 2,
            "expected concurrent history fetches, got peak {peak}"
        );
        assert!(
            peak <= HISTORY_CONCURRENCY,
            "expected peak concurrency <= {HISTORY_CONCURRENCY}, got {peak}"
        );
    }
}
