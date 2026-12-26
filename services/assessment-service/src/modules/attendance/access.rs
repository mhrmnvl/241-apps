use std::collections::HashSet;

use service_kit::access_control::has_permission;
use service_kit::auth::AuthenticatedUser;
use service_kit::error::AppError;
use uuid::Uuid;

use super::domain::classroom_choices;
use super::dto::AttendanceClassroomDto;
use super::use_cases::AttendanceListFilter;
use crate::clients::academic_lookup::SupervisedClassroom;
use crate::shared::signers::resolve_homeroom_semester;
use crate::state::AssessmentState;

pub(super) const PERM_READ: &str = "attendances.read";
pub(super) const PERM_MANAGE: &str = "attendances.manage";
const PERM_READ_ALL: &str = "attendances.read-all";
const PERM_MANAGE_ALL: &str = "attendances.manage-all";

#[derive(Default)]
struct OwnClassrooms {
    supervised: Vec<SupervisedClassroom>,
    taught: HashSet<Uuid>,
}

impl OwnClassrooms {
    fn holds(&self, classroom_id: Uuid) -> bool {
        self.taught.contains(&classroom_id)
            || self.supervised.iter().any(|room| room.id == classroom_id)
    }
}

fn outside_class() -> AppError {
    AppError::forbidden("CLASS_TEACHERS_ONLY")
}

async fn find_employee_id(
    state: &AssessmentState,
    user: &AuthenticatedUser,
) -> Result<Option<Uuid>, AppError> {
    state
        .employee
        .find_employee_id_by_user_id(user.user_uuid()?)
        .await
}

async fn own_classrooms(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    semester_id: Uuid,
) -> Result<OwnClassrooms, AppError> {
    let Some(employee_id) = find_employee_id(state, user).await? else {
        return Ok(OwnClassrooms::default());
    };
    let (supervised, assignments) = tokio::try_join!(
        state
            .academic
            .list_supervised_classrooms(employee_id, semester_id),
        state
            .academic
            .list_teaching_assignments_by_employee(employee_id, semester_id),
    )?;
    Ok(OwnClassrooms {
        supervised,
        taught: assignments.into_iter().map(|ta| ta.classroom_id).collect(),
    })
}

pub(super) async fn ensure_can_read_classrooms(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    classroom_ids: &[Uuid],
    semester_id: Uuid,
) -> Result<(), AppError> {
    if has_permission(user, PERM_READ_ALL) {
        return Ok(());
    }
    let own = own_classrooms(state, user, semester_id).await?;
    if classroom_ids.iter().all(|id| own.holds(*id)) {
        Ok(())
    } else {
        Err(outside_class())
    }
}

pub(super) async fn ensure_can_read_enrollment(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    enrollment_id: Uuid,
) -> Result<(), AppError> {
    if has_permission(user, PERM_READ_ALL) {
        return Ok(());
    }
    let enrollment = state
        .enrollments
        .find_summary(enrollment_id)
        .await?
        .ok_or_else(outside_class)?;
    ensure_can_read_classrooms(
        state,
        user,
        &[enrollment.classroom_id],
        enrollment.semester_id,
    )
    .await
}

pub(super) async fn ensure_can_list(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    filter: &AttendanceListFilter,
) -> Result<(), AppError> {
    if has_permission(user, PERM_READ_ALL) {
        return Ok(());
    }
    match (filter.classroom, filter.semester, filter.enrollment) {
        (Some(classroom_id), Some(semester_id), _) => {
            ensure_can_read_classrooms(state, user, &[classroom_id], semester_id).await
        }
        (_, _, Some(enrollment_id)) => ensure_can_read_enrollment(state, user, enrollment_id).await,
        _ => Err(outside_class()),
    }
}

pub(super) async fn ensure_can_record(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    enrollment_ids: &[Uuid],
) -> Result<(), AppError> {
    if has_permission(user, PERM_MANAGE_ALL) {
        return Ok(());
    }
    let homeroom_only = || AppError::forbidden("HOMEROOM_TEACHER_ONLY");
    let employee_id = find_employee_id(state, user)
        .await?
        .ok_or_else(homeroom_only)?;
    let enrollments = state.enrollments.list_by_ids(enrollment_ids).await?;
    if enrollments.len() != enrollment_ids.len() {
        return Err(homeroom_only());
    }
    let classrooms: HashSet<(Uuid, Uuid)> = enrollments
        .iter()
        .map(|row| (row.classroom_id, row.semester_id))
        .collect();
    for (classroom_id, semester_id) in classrooms {
        let supervises = state
            .academic
            .supervises_classroom(employee_id, classroom_id, semester_id)
            .await?;
        if !supervises {
            return Err(homeroom_only());
        }
    }
    Ok(())
}

pub(super) async fn list_classrooms(
    state: &AssessmentState,
    user: &AuthenticatedUser,
    semester_id: Option<Uuid>,
) -> Result<Vec<AttendanceClassroomDto>, AppError> {
    let semester = resolve_homeroom_semester(state.academic.as_ref(), semester_id).await?;
    let read_all = has_permission(user, PERM_READ_ALL);
    let manage_all = has_permission(user, PERM_MANAGE_ALL);
    let own = if read_all && manage_all {
        OwnClassrooms::default()
    } else {
        own_classrooms(state, user, semester.id).await?
    };
    let managed: HashSet<Uuid> = own.supervised.iter().map(|room| room.id).collect();
    let rooms = if read_all {
        state.academic.list_semester_classrooms(semester.id).await?
    } else {
        let only_taught: Vec<Uuid> = own.taught.difference(&managed).copied().collect();
        let mut rooms = own.supervised;
        if !only_taught.is_empty() {
            let taught = state.academic.list_classrooms(&only_taught).await?;
            rooms.extend(taught.into_iter().map(SupervisedClassroom::from));
        }
        rooms
    };
    let may_manage = has_permission(user, PERM_MANAGE);
    Ok(classroom_choices(rooms, |id| {
        may_manage && (manage_all || managed.contains(&id))
    }))
}
