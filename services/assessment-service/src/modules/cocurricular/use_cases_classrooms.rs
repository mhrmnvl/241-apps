use std::collections::{HashMap, HashSet};

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use super::domain::{dedup_teacher_ids, sort_classrooms};
use super::dtos::CocurricularClassroomDto;
use super::use_cases::{PERM_MANAGE, PERM_MANAGE_ALL, has_permission};
use super::{repo, repo_activities};
use crate::platform::academic_lookup::SupervisedClassroom;
use crate::shared::signers::resolve_homeroom_semester;
use crate::state::AssessmentState;

async fn load_missing_classrooms(
    state: &AssessmentState,
    by_id: &mut HashMap<Uuid, SupervisedClassroom>,
    assigned_ids: &HashSet<Uuid>,
) -> Result<(), AppError> {
    let missing: Vec<Uuid> = assigned_ids
        .iter()
        .copied()
        .filter(|id| !by_id.contains_key(id))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    for room in state.academic.list_classrooms(&missing).await? {
        by_id.insert(
            room.id,
            SupervisedClassroom {
                id: room.id,
                code: room.code.unwrap_or_default(),
                name: room.name,
                grade_id: room.grade_id,
                grade_name: room.grade_name,
                grade_level: room.grade_level,
            },
        );
    }
    Ok(())
}

async fn resolve_visible_classrooms(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    semester_id: Uuid,
    manage_all: bool,
    mine_only: bool,
) -> Result<(HashMap<Uuid, SupervisedClassroom>, HashSet<Uuid>), AppError> {
    let mut by_id = HashMap::new();
    let mut assigned_ids = HashSet::new();
    if !mine_only && manage_all {
        for room in state.academic.list_semester_classrooms(semester_id).await? {
            by_id.insert(room.id, room);
        }
        return Ok((by_id, assigned_ids));
    }
    let user_uuid = user.user_uuid()?;
    let Some(employee_id) = state
        .employee
        .find_employee_id_by_user_id(user_uuid)
        .await?
    else {
        return Ok((by_id, assigned_ids));
    };
    if mine_only {
        let assigned =
            repo::list_assigned_classroom_ids(&state.pool, employee_id, semester_id).await?;
        assigned_ids.extend(assigned);
        load_missing_classrooms(state, &mut by_id, &assigned_ids).await?;
        return Ok((by_id, assigned_ids));
    }
    let (assigned, supervised) = tokio::try_join!(
        repo::list_assigned_classroom_ids(&state.pool, employee_id, semester_id),
        state
            .academic
            .list_supervised_classrooms(employee_id, semester_id),
    )?;
    assigned_ids.extend(assigned);
    for room in supervised {
        by_id.insert(room.id, room);
    }
    load_missing_classrooms(state, &mut by_id, &assigned_ids).await?;
    Ok((by_id, assigned_ids))
}

pub(crate) async fn list_classrooms(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    semester_id: Option<Uuid>,
    mine_only: bool,
) -> Result<Vec<CocurricularClassroomDto>, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    let manage_all = has_permission(user, PERM_MANAGE_ALL);
    let can_manage_perm = has_permission(user, PERM_MANAGE);
    let (by_id, assigned_ids) =
        resolve_visible_classrooms(state, user, semester.id, manage_all, mine_only).await?;
    if by_id.is_empty() {
        return Ok(Vec::new());
    }
    let room_ids: Vec<Uuid> = by_id.keys().copied().collect();
    let counts = repo::count_active_activities(&state.pool, semester.id, &room_ids).await?;
    let mut rows: Vec<CocurricularClassroomDto> = by_id
        .into_values()
        .map(|room| CocurricularClassroomDto {
            id: room.id,
            code: room.code,
            grade_id: room.grade_id,
            grade_name: room.grade_name,
            grade_level: room.grade_level,
            activity_count: counts.get(&room.id).copied().unwrap_or(0),
            can_manage: can_manage_perm && (manage_all || assigned_ids.contains(&room.id)),
        })
        .collect();
    sort_classrooms(&mut rows);
    Ok(rows)
}

pub(crate) async fn list_teachers(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
) -> Result<Vec<Uuid>, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    repo::list_teachers(&state.pool, classroom_id, semester.id).await
}

pub(crate) async fn set_teachers(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Option<Uuid>,
    employee_ids: Vec<Uuid>,
) -> Result<Vec<Uuid>, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    let unique = dedup_teacher_ids(&employee_ids)?;
    for &employee_id in &unique {
        if !state.employee.employee_exists(employee_id).await? {
            return Err(AppError::bad_request("TEACHER_NOT_FOUND"));
        }
    }
    repo_activities::replace_teachers_tx(&state.pool, classroom_id, semester.id, &unique).await?;
    Ok(unique)
}
