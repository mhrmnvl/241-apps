use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use super::queries_scores::find_submitted_scores_batch;
use crate::platform::enrollment_lookup::{EnrollmentSearchQuery, EnrollmentSummary};
use crate::shared::grading::{
    ReportCardScoreRow, calculate_subject_grades, group_scores_by_subject,
};
use crate::shared::grading_query::resolve_passing_scores_for_rows;
use crate::shared::rapor_types::RekapScores;
use crate::state::AssessmentState;

const HISTORY_LIMIT: i64 = 50;

fn semester_kind(type_name: Option<&str>) -> &'static str {
    if type_name.is_some_and(|name| name.to_ascii_lowercase().contains("genap")) {
        "genap"
    } else {
        "ganjil"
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

async fn load_histories(
    state: &AssessmentState,
    student_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<EnrollmentSummary>>, AppError> {
    let mut histories = HashMap::with_capacity(student_ids.len());
    for &student_id in student_ids {
        let query = EnrollmentSearchQuery {
            student_id: Some(student_id),
            limit: Some(HISTORY_LIMIT),
            ..Default::default()
        };
        let list = state.enrollments.search(&query).await?;
        histories.insert(student_id, list);
    }
    Ok(histories)
}

fn collect_unique_ids(
    histories: &HashMap<Uuid, Vec<EnrollmentSummary>>,
) -> (Vec<Uuid>, Vec<Uuid>, Vec<Uuid>) {
    let mut enr_seen = HashSet::new();
    let mut cls_seen = HashSet::new();
    let mut sem_seen = HashSet::new();
    let mut enr_ids = Vec::new();
    let mut cls_ids = Vec::new();
    let mut sem_ids = Vec::new();
    for list in histories.values() {
        for item in list {
            if enr_seen.insert(item.id) {
                enr_ids.push(item.id);
            }
            if cls_seen.insert(item.classroom_id) {
                cls_ids.push(item.classroom_id);
            }
            if sem_seen.insert(item.semester_id) {
                sem_ids.push(item.semester_id);
            }
        }
    }
    (enr_ids, cls_ids, sem_ids)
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
    let histories = load_histories(state, &unique_students).await?;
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
        .map(|s| (s.id, semester_kind(s.type_name.as_deref())))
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
