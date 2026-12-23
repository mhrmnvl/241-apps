use std::collections::{BTreeSet, HashMap, HashSet};

use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::domain::{
    ExtracurricularScoreDto, ExtracurricularScoreInput, ExtracurricularScoreSummaryDto,
    NormalizedScoreRow, sort_score_rows, validate_save_scores,
};
use super::repo;
use crate::platform::academic_lookup::ExtracurricularRoster;
use crate::shared::classroom_lock::{ClassScope, load_class_scope};
use crate::shared::signers::resolve_homeroom_semester;
use crate::state::AssessmentState;

const PERM_MANAGE: &str = "extracurricular-scores.manage";
const PERM_MANAGE_ALL: &str = "extracurricular-scores.manage-all";

fn has_permission(user: &AuthenticatedUser, code: &str) -> bool {
    assert_permissions(user, &[code]).is_ok()
}

fn can_manage_roster(
    user: &AuthenticatedUser,
    employee_id: Option<Uuid>,
    roster: &ExtracurricularRoster,
) -> bool {
    if has_permission(user, PERM_MANAGE_ALL) {
        return true;
    }
    has_permission(user, PERM_MANAGE)
        && employee_id.is_some()
        && roster.supervisor_employee_id == employee_id
}

async fn resolve_employee_if_needed(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    force: bool,
) -> Result<Option<Uuid>, AppError> {
    if !force && has_permission(user, PERM_MANAGE_ALL) {
        return Ok(None);
    }
    let user_uuid = user.user_uuid()?;
    state.hr.find_employee_id_by_user_id(user_uuid).await
}

async fn find_roster(
    state: &AssessmentState,
    id: Uuid,
    semester_id: Uuid,
) -> Result<ExtracurricularRoster, AppError> {
    state
        .academic
        .list_extracurricular_rosters(semester_id)
        .await?
        .into_iter()
        .find(|roster| roster.id == id)
        .ok_or_else(|| AppError::not_found("Ekstrakurikuler tidak ditemukan"))
}

pub(crate) async fn list_summaries(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    semester_id: Option<Uuid>,
    mine_only: bool,
) -> Result<Vec<ExtracurricularScoreSummaryDto>, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    let (rosters, employee_id, scored_counts) = tokio::try_join!(
        state.academic.list_extracurricular_rosters(semester.id),
        resolve_employee_if_needed(state, user, mine_only),
        repo::count_scored_by_semester(&state.pool, semester.id),
    )?;
    let supervises_only =
        has_permission(user, PERM_MANAGE) && !has_permission(user, PERM_MANAGE_ALL);
    let mut summaries = Vec::with_capacity(rosters.len());
    for roster in rosters {
        if mine_only && (employee_id.is_none() || roster.supervisor_employee_id != employee_id) {
            continue;
        }
        let can_manage = can_manage_roster(user, employee_id, &roster);
        if supervises_only && !can_manage {
            continue;
        }
        summaries.push(ExtracurricularScoreSummaryDto {
            id: roster.id,
            name: roster.name,
            member_count: i64::try_from(roster.enrollment_ids.len()).unwrap_or(i64::MAX),
            scored_count: scored_counts.get(&roster.id).copied().unwrap_or(0),
            can_manage,
        });
    }
    Ok(summaries)
}

async fn scores_for_roster(
    state: &AssessmentState,
    roster: &ExtracurricularRoster,
    semester_id: Uuid,
) -> Result<Vec<ExtracurricularScoreDto>, AppError> {
    let stored = repo::list_scores(&state.pool, roster.id, semester_id).await?;
    if roster.enrollment_ids.is_empty() {
        return Ok(Vec::new());
    }
    let enrollment_list = state
        .enrollments
        .list_by_ids(&roster.enrollment_ids)
        .await?;
    let enrollments: HashMap<Uuid, _> = enrollment_list.into_iter().map(|e| (e.id, e)).collect();
    let classroom_ids: Vec<Uuid> = roster
        .enrollment_ids
        .iter()
        .filter_map(|eid| enrollments.get(eid).map(|e| e.classroom_id))
        .collect();
    let classrooms: HashMap<Uuid, _> = state
        .academic
        .list_classrooms(&classroom_ids)
        .await?
        .into_iter()
        .map(|c| (c.id, c))
        .collect();
    let mut rows = Vec::with_capacity(roster.enrollment_ids.len());
    for &enrollment_id in &roster.enrollment_ids {
        let enrollment = enrollments.get(&enrollment_id);
        let classroom = enrollment.and_then(|e| classrooms.get(&e.classroom_id));
        let score = stored.get(&enrollment_id);
        rows.push(ExtracurricularScoreDto {
            enrollment_id,
            student_name: enrollment.and_then(|e| e.student_name.clone()),
            student_nis: enrollment.and_then(|e| e.student_nis.clone()),
            student_nisn: enrollment.and_then(|e| e.student_nisn.clone()),
            student_gender: enrollment.and_then(|e| e.student_gender.clone()),
            classroom_code: classroom.and_then(|c| c.code.clone()),
            grade_name: classroom.and_then(|c| c.grade_name.clone()),
            grade: score.and_then(|s| s.grade),
            description: score.and_then(|s| s.description.clone()),
        });
    }
    sort_score_rows(&mut rows);
    Ok(rows)
}

pub(crate) async fn get_scores(
    state: &AssessmentState,
    id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<Vec<ExtracurricularScoreDto>, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    let roster = find_roster(state, id, semester.id).await?;
    scores_for_roster(state, &roster, semester.id).await
}

async fn load_member_classes(
    state: &AssessmentState,
    semester_id: Uuid,
    rows: &[NormalizedScoreRow],
) -> Result<Vec<ClassScope>, AppError> {
    let ids: Vec<Uuid> = rows.iter().map(|row| row.enrollment_id).collect();
    let enrollments = state.enrollments.list_by_ids(&ids).await?;
    let classroom_ids: BTreeSet<Uuid> = enrollments
        .into_iter()
        .filter(|enrollment| enrollment.semester_id == semester_id)
        .map(|enrollment| enrollment.classroom_id)
        .collect();
    let mut classes = Vec::with_capacity(classroom_ids.len());
    for classroom_id in classroom_ids {
        classes
            .push(load_class_scope(state.enrollments.as_ref(), classroom_id, semester_id).await?);
    }
    Ok(classes)
}

pub(crate) async fn save_scores(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    id: Uuid,
    semester_id: Option<Uuid>,
    inputs: Vec<ExtracurricularScoreInput>,
) -> Result<Vec<ExtracurricularScoreDto>, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    let (roster, employee_id) = tokio::try_join!(
        find_roster(state, id, semester.id),
        resolve_employee_if_needed(state, user, false),
    )?;
    if !can_manage_roster(user, employee_id, &roster) {
        return Err(AppError::forbidden(
            "Hanya pembina ekstrakurikuler ini yang dapat mengisi nilainya",
        ));
    }
    let members: HashSet<Uuid> = roster.enrollment_ids.iter().copied().collect();
    let normalized = validate_save_scores(inputs, &members)?;
    let classes = load_member_classes(state, semester.id, &normalized).await?;
    repo::save_scores_and_sync_homeroom_tx(
        &state.pool,
        roster.id,
        semester.id,
        &roster.name,
        &classes,
        &normalized,
    )
    .await?;
    scores_for_roster(state, &roster, semester.id).await
}
