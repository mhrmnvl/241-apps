use std::collections::{BTreeMap, HashMap};

use platform_core::access_control::assert_permissions;
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::domain::sort_students;
use super::dtos::{CocurricularActivityDto, CocurricularDetailDto, CocurricularStudentDto};
use super::repo::{self, ActivityRow, ScoreRow};
use crate::platform::enrollment_lookup::EnrollmentSummary;
use crate::shared::classroom_lock::is_classroom_locked;
use crate::shared::signers::resolve_homeroom_semester;
use crate::shared::types::CocurricularLevel;
use crate::shared::unsent_scores::SubmissionStatus;
use crate::state::AssessmentState;

pub(super) const PERM_MANAGE: &str = "cocurricular-scores.manage";
pub(super) const PERM_MANAGE_ALL: &str = "cocurricular-scores.manage-all";

#[derive(Debug, Clone, Copy)]
pub(super) struct Access {
    pub can_read: bool,
    pub can_manage: bool,
    pub manage_all: bool,
}

pub(super) fn has_permission(user: &AuthenticatedUser, code: &str) -> bool {
    assert_permissions(user, &[code]).is_ok()
}

pub(super) async fn access_of(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Access, AppError> {
    if has_permission(user, PERM_MANAGE_ALL) {
        return Ok(Access {
            can_read: true,
            can_manage: true,
            manage_all: true,
        });
    }
    let user_uuid = user.user_uuid()?;
    let Some(employee_id) = state
        .employee
        .find_employee_id_by_user_id(user_uuid)
        .await?
    else {
        return Ok(Access {
            can_read: false,
            can_manage: false,
            manage_all: false,
        });
    };
    let (assigned, supervises) = tokio::try_join!(
        repo::is_teacher_assigned(&state.pool, classroom_id, semester_id, employee_id),
        state
            .academic
            .supervises_classroom(employee_id, classroom_id, semester_id),
    )?;
    Ok(Access {
        can_read: assigned || supervises,
        can_manage: assigned && has_permission(user, PERM_MANAGE),
        manage_all: false,
    })
}

fn map_levels_by_enrollment(
    scores: Vec<ScoreRow>,
) -> HashMap<Uuid, BTreeMap<Uuid, CocurricularLevel>> {
    let mut map: HashMap<Uuid, BTreeMap<Uuid, CocurricularLevel>> = HashMap::new();
    for score in scores {
        map.entry(score.enrollment_id)
            .or_default()
            .insert(score.activity_id, score.level);
    }
    map
}

fn assemble_students(
    enrollments: Vec<EnrollmentSummary>,
    mut levels: HashMap<Uuid, BTreeMap<Uuid, CocurricularLevel>>,
) -> Vec<CocurricularStudentDto> {
    let mut rows: Vec<CocurricularStudentDto> = enrollments
        .into_iter()
        .map(|enr| CocurricularStudentDto {
            levels: levels.remove(&enr.id).unwrap_or_default(),
            enrollment_id: enr.id,
            student_name: enr.student_name,
            student_nis: enr.student_nis,
            student_nisn: enr.student_nisn,
            student_gender: enr.student_gender,
        })
        .collect();
    sort_students(&mut rows);
    rows
}

fn assemble_activities(
    activities: Vec<ActivityRow>,
    caller_id: Uuid,
    manage_all: bool,
) -> Vec<CocurricularActivityDto> {
    activities
        .into_iter()
        .map(|act| {
            let submitted_at = act.submitted_at.map(jiff_sqlx::Timestamp::to_jiff);
            let updated_at = act.scores_updated_at.map(jiff_sqlx::Timestamp::to_jiff);
            CocurricularActivityDto {
                id: act.id,
                dimension: act.dimension,
                description: act.description,
                can_edit: manage_all || act.created_by_id == caller_id,
                submitted_at,
                submission_status: SubmissionStatus::of(
                    submitted_at.is_some(),
                    submitted_at < updated_at,
                ),
            }
        })
        .collect()
}

pub(super) async fn build_detail(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    access: Access,
    classroom_id: Uuid,
    semester_id: Uuid,
    preloaded_enrollments: Option<Vec<EnrollmentSummary>>,
) -> Result<CocurricularDetailDto, AppError> {
    let caller_id = user.user_uuid()?;
    let activities = repo::list_active_activities(&state.pool, classroom_id, semester_id).await?;
    let enrollments = match preloaded_enrollments {
        Some(list) => list,
        None => {
            state
                .enrollments
                .list_by_classroom(classroom_id, Some(semester_id), Some(2_000))
                .await?
        }
    };
    let enrollment_ids: Vec<Uuid> = enrollments.iter().map(|e| e.id).collect();
    let act_ids: Vec<Uuid> = activities.iter().map(|a| a.id).collect();
    let (scores, is_locked) = tokio::try_join!(
        repo::list_scores_by_activities(&state.pool, &act_ids),
        is_classroom_locked(state, &enrollment_ids),
    )?;
    let levels = map_levels_by_enrollment(scores);
    Ok(CocurricularDetailDto {
        classroom_id,
        semester_id,
        can_manage: access.can_manage,
        is_locked,
        activities: assemble_activities(activities, caller_id, access.manage_all),
        students: assemble_students(enrollments, levels),
    })
}

pub(crate) async fn get_detail(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<CocurricularDetailDto, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    let access = access_of(state, user, classroom_id, semester.id).await?;
    if !access.can_read {
        return Err(AppError::forbidden("CLASS_ACCESS_DENIED"));
    }
    build_detail(state, user, access, classroom_id, semester.id, None).await
}
