use std::collections::HashMap;

use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::exam_rooms::domain::{ExamEventStatus, ExamRoom};
use crate::modules::exam_rooms::repo;
use crate::shared::teacher_scope::has_permission;

use super::room_access::{PERM_MANAGE_ALL, PERM_READ_ALL, PERM_SUPERVISE, PERM_TECHNICIAN};

pub async fn visible_rooms(
    pool: &PgPool,
    user: &AuthenticatedUser,
) -> Result<Vec<ExamRoom>, AppError> {
    if has_permission(user, PERM_MANAGE_ALL) || has_permission(user, PERM_READ_ALL) {
        return repo::rooms::list_rooms_by_event_status(pool, ExamEventStatus::Active).await;
    }
    let uid = user.user_uuid()?;
    let mut found: HashMap<Uuid, ExamRoom> = HashMap::new();
    if has_permission(user, PERM_TECHNICIAN) {
        for room in repo::rooms::list_rooms_by_technician(pool, uid).await? {
            found.insert(room.id, room);
        }
    }
    if has_permission(user, PERM_SUPERVISE) {
        for room in repo::rooms::list_rooms_supervised_by(pool, uid).await? {
            found.insert(room.id, room);
        }
    }
    let mut rooms: Vec<ExamRoom> = found.into_values().collect();
    rooms.sort_by(|a, b| {
        a.event_id
            .cmp(&b.event_id)
            .then_with(|| a.code.cmp(&b.code))
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(rooms)
}
