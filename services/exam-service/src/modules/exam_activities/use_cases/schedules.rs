use platform_core::auth::AuthenticatedUser;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::domain::{
    ActivityDetail, ExamActivity, assert_can_attach_package, assert_package_status_ready,
};
use crate::modules::exam_activities::dtos::{
    AssignActivityClassroomsRequest, AttachActivityPackageRequest,
};
use crate::modules::exam_activities::repo;
use crate::state::ExamState;

use super::{assert_classrooms_in_grade, find_one_activity, scope_for, scope_target};

pub(crate) async fn attach_package(
    state: &ExamState,
    user: &AuthenticatedUser,
    activity_id: Uuid,
    req: AttachActivityPackageRequest,
) -> Result<ExamActivity, ExamError> {
    let current = repo::read::find_by_id(&state.pool, activity_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Kegiatan tidak ditemukan"))?;
    let mut scope = scope_for(state, user)?;
    scope
        .assert_can_manage_activity(&scope_target(&current, None), Some(&req.classroom_ids))
        .await?;
    assert_can_attach_package(current.delivery_mode, current.package_id)?;
    let pkg_status = repo::read::find_package_status(&state.pool, req.package_id).await?;
    assert_package_status_ready(pkg_status)?;
    if req.classroom_ids.is_empty() {
        return Err(ExamError::bad_request("Pilih minimal satu kelas"));
    }
    assert_classrooms_in_grade(&*state.academic, current.grade_id, &req.classroom_ids).await?;
    let actor_id = user.user_uuid()?;
    repo::write::attach_package(
        &state.pool,
        activity_id,
        req.package_id,
        &req.classroom_ids,
        actor_id,
    )
    .await?
    .ok_or_else(|| ExamError::not_found("Kegiatan tidak ditemukan"))
}

pub(crate) async fn assign_classrooms(
    state: &ExamState,
    user: &AuthenticatedUser,
    activity_id: Uuid,
    req: AssignActivityClassroomsRequest,
) -> Result<ActivityDetail, ExamError> {
    let current = repo::read::find_by_id(&state.pool, activity_id)
        .await?
        .ok_or_else(|| ExamError::not_found("Kegiatan tidak ditemukan"))?;
    let mut scope = scope_for(state, user)?;
    scope
        .assert_can_manage_activity(&scope_target(&current, None), Some(&req.classroom_ids))
        .await?;
    if req.classroom_ids.is_empty() {
        return Err(ExamError::bad_request("Pilih minimal satu kelas"));
    }
    assert_classrooms_in_grade(&*state.academic, current.grade_id, &req.classroom_ids).await?;
    repo::write::assign_classrooms(&state.pool, activity_id, &req.classroom_ids)
        .await?
        .ok_or_else(|| ExamError::not_found("Kegiatan tidak ditemukan"))?;
    find_one_activity(state, user, activity_id).await
}
