use std::collections::HashMap;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::{
    ExamRoom, ExamRoomEdit, ExamSessionAuditLog, NewExamRoom,
};
use crate::modules::exam_rooms::dtos::{CreateExamRoomRequest, UpdateExamRoomRequest};
use crate::modules::exam_rooms::repo;
use crate::shared::teacher_scope::has_permission;
use crate::state::ExamState;

use super::{
    PERM_EVENTS_READ, PERM_MANAGE_ALL, PERM_READ_ALL, PERM_SUPERVISE, PERM_TECHNICIAN,
    RoomAccessService,
};

fn validate_room_fields(
    code: Option<&str>,
    name: Option<&str>,
    building: Option<&str>,
    capacity: Option<i32>,
) -> Result<(), AppError> {
    if let Some(c) = code
        && !(1..=30).contains(&c.chars().count())
    {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", "roomCode")
            .with("min", 1)
            .with("max", 30));
    }
    if let Some(n) = name
        && !(1..=100).contains(&n.chars().count())
    {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", "roomName")
            .with("min", 1)
            .with("max", 100));
    }
    if let Some(b) = building
        && b.chars().count() > 100
    {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "buildingName")
            .with("max", 100));
    }
    if let Some(cap) = capacity
        && cap < 1
    {
        return Err(AppError::bad_request("FIELD_NOT_POSITIVE").with("field", "roomCapacity"));
    }
    Ok(())
}

pub(crate) async fn list_rooms_for_user(
    state: &ExamState,
    user: &AuthenticatedUser,
    event_id: Uuid,
) -> Result<Vec<ExamRoom>, AppError> {
    super::events::get_event_for_user(state, user, event_id).await?;
    if has_permission(user, PERM_EVENTS_READ)
        || has_permission(user, PERM_READ_ALL)
        || has_permission(user, PERM_MANAGE_ALL)
    {
        return repo::rooms::list_rooms_by_event(&state.pool, event_id).await;
    }
    let uid = user.user_uuid()?;
    let mut found: HashMap<Uuid, ExamRoom> = HashMap::new();
    if has_permission(user, PERM_TECHNICIAN) {
        for room in repo::rooms::list_rooms_by_technician(&state.pool, uid).await? {
            if room.event_id == event_id {
                found.insert(room.id, room);
            }
        }
    }
    if has_permission(user, PERM_SUPERVISE) {
        for room in repo::rooms::list_rooms_supervised_by(&state.pool, uid).await? {
            if room.event_id == event_id {
                found.insert(room.id, room);
            }
        }
    }
    let mut rooms: Vec<ExamRoom> = found.into_values().collect();
    rooms.sort_by(|a, b| a.code.cmp(&b.code).then_with(|| a.id.cmp(&b.id)));
    Ok(rooms)
}

pub(crate) async fn create_room(
    state: &ExamState,
    event_id: Uuid,
    req: CreateExamRoomRequest,
) -> Result<ExamRoom, AppError> {
    validate_room_fields(
        Some(&req.code),
        Some(&req.name),
        req.building.as_deref(),
        Some(req.capacity),
    )?;
    let input = NewExamRoom {
        event_id,
        code: req.code,
        name: req.name,
        building: req.building,
        capacity: req.capacity,
        technician_user_id: req.technician_user_id,
    };
    repo::rooms::create_room(&state.pool, &input).await
}

pub(crate) async fn update_room(
    state: &ExamState,
    room_id: Uuid,
    req: UpdateExamRoomRequest,
) -> Result<ExamRoom, AppError> {
    let building = req.building.into_option();
    validate_room_fields(
        req.code.as_deref(),
        req.name.as_deref(),
        building.as_ref().and_then(|opt| opt.as_deref()),
        req.capacity,
    )?;
    let edit = ExamRoomEdit {
        code: req.code,
        name: req.name,
        building,
        capacity: req.capacity,
        technician_user_id: req.technician_user_id.into_option(),
    };
    repo::rooms::update_room(&state.pool, room_id, &edit)
        .await?
        .ok_or_else(|| AppError::not_found("EXAM_ROOM_NOT_FOUND"))
}

pub(crate) async fn list_room_audit_logs(
    state: &ExamState,
    user: &AuthenticatedUser,
    room_id: Uuid,
) -> Result<Vec<ExamSessionAuditLog>, AppError> {
    RoomAccessService::new(&state.pool)
        .assert_can_view(user, room_id)
        .await?;
    repo::audit::list_audit_logs_by_room(&state.pool, room_id).await
}
