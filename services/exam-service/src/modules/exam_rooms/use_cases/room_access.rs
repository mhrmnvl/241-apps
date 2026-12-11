use chrono::{DateTime, Utc};
use platform_core::auth::AuthenticatedUser;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_rooms::domain::{ExamRoom, ExamRoomSupervisor};
use crate::modules::exam_rooms::repo;
use crate::shared::teacher_scope::has_permission;

pub const PERM_MANAGE_ALL: &str = "exam-rooms.manage-all";
pub const PERM_READ_ALL: &str = "exam-rooms.read-all";
pub const PERM_SUPERVISE: &str = "exam-rooms.supervise";
pub const PERM_TECHNICIAN: &str = "exam-rooms.technician";
pub const PERM_EVENTS_MANAGE: &str = "exam-events.manage";
pub const PERM_EVENTS_READ: &str = "exam-events.read";

fn room_forbidden() -> ExamError {
    ExamError::forbidden_code("ROOM_FORBIDDEN", "Anda tidak berwenang pada ruangan ini")
}

fn runs_room(user: &AuthenticatedUser, user_id: Uuid, room: &ExamRoom) -> bool {
    has_permission(user, PERM_TECHNICIAN) && room.technician_user_id == Some(user_id)
}

fn owns_slot(slot: &ExamRoomSupervisor, user_id: Uuid) -> bool {
    slot.actual_user_id == Some(user_id) || slot.scheduled_user_id == Some(user_id)
}

pub struct RoomAccessService<'a> {
    pool: &'a PgPool,
}

impl<'a> RoomAccessService<'a> {
    pub const fn new(pool: &'a PgPool) -> Self {
        Self { pool }
    }

    async fn load_room(&self, room_id: Uuid) -> Result<ExamRoom, ExamError> {
        repo::rooms::find_room_by_id(self.pool, room_id)
            .await?
            .ok_or_else(|| ExamError::not_found("Ruangan ujian tidak ditemukan"))
    }

    pub async fn assert_can_supervise(
        &self,
        user: &AuthenticatedUser,
        room_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<ExamRoom, ExamError> {
        let room = self.load_room(room_id).await?;
        if has_permission(user, PERM_MANAGE_ALL) {
            return Ok(room);
        }
        if !has_permission(user, PERM_SUPERVISE) {
            return Err(room_forbidden());
        }
        let uid = user.user_uuid()?;
        let slot =
            repo::supervisors::find_supervisor_slot_for_user(self.pool, room_id, uid, now).await?;
        slot.map(|_| room).ok_or_else(room_forbidden)
    }

    pub async fn assert_can_view(
        &self,
        user: &AuthenticatedUser,
        room_id: Uuid,
    ) -> Result<ExamRoom, ExamError> {
        let room = self.load_room(room_id).await?;
        if has_permission(user, PERM_MANAGE_ALL) || has_permission(user, PERM_READ_ALL) {
            return Ok(room);
        }
        let uid = user.user_uuid()?;
        if runs_room(user, uid, &room) {
            return Ok(room);
        }
        if !has_permission(user, PERM_SUPERVISE) {
            return Err(room_forbidden());
        }
        let slots = repo::supervisors::list_supervisors(self.pool, room_id).await?;
        if slots.iter().any(|s| owns_slot(s, uid)) {
            Ok(room)
        } else {
            Err(room_forbidden())
        }
    }

    pub async fn assert_can_view_slot(
        &self,
        user: &AuthenticatedUser,
        room_id: Uuid,
        slot: &ExamRoomSupervisor,
    ) -> Result<ExamRoom, ExamError> {
        let room = self.assert_can_view(user, room_id).await?;
        let uid = user.user_uuid()?;
        if has_permission(user, PERM_MANAGE_ALL)
            || has_permission(user, PERM_READ_ALL)
            || runs_room(user, uid, &room)
            || owns_slot(slot, uid)
        {
            return Ok(room);
        }
        Err(room_forbidden())
    }

    pub async fn assert_can_write_slot(
        &self,
        user: &AuthenticatedUser,
        room_id: Uuid,
        slot: &ExamRoomSupervisor,
        now: DateTime<Utc>,
    ) -> Result<ExamRoom, ExamError> {
        let room = self.load_room(room_id).await?;
        if has_permission(user, PERM_MANAGE_ALL) {
            return Ok(room);
        }
        let uid = user.user_uuid()?;
        if runs_room(user, uid, &room) {
            return Ok(room);
        }
        if !has_permission(user, PERM_SUPERVISE) {
            return Err(room_forbidden());
        }
        let on_duty =
            repo::supervisors::find_supervisor_slot_for_user(self.pool, room_id, uid, now).await?;
        if on_duty.is_some_and(|s| s.id == slot.id) || owns_slot(slot, uid) {
            Ok(room)
        } else {
            Err(room_forbidden())
        }
    }

    pub async fn assert_can_act_as_technician(
        &self,
        user: &AuthenticatedUser,
        room_id: Uuid,
    ) -> Result<ExamRoom, ExamError> {
        let room = self.load_room(room_id).await?;
        if has_permission(user, PERM_MANAGE_ALL) {
            return Ok(room);
        }
        let uid = user.user_uuid()?;
        if runs_room(user, uid, &room) {
            Ok(room)
        } else {
            Err(room_forbidden())
        }
    }

    pub async fn assert_can_release(
        &self,
        user: &AuthenticatedUser,
        room_id: Uuid,
        now: DateTime<Utc>,
    ) -> Result<ExamRoom, ExamError> {
        let room = self.load_room(room_id).await?;
        if has_permission(user, PERM_MANAGE_ALL) {
            return Ok(room);
        }
        let uid = user.user_uuid()?;
        if runs_room(user, uid, &room) {
            return Ok(room);
        }
        if !has_permission(user, PERM_SUPERVISE) {
            return Err(room_forbidden());
        }
        let slot =
            repo::supervisors::find_supervisor_slot_for_user(self.pool, room_id, uid, now).await?;
        slot.map(|_| room).ok_or_else(room_forbidden)
    }

    pub fn assert_can_view_without_room(user: &AuthenticatedUser) -> Result<(), ExamError> {
        if has_permission(user, PERM_MANAGE_ALL)
            || has_permission(user, PERM_READ_ALL)
            || has_permission(user, PERM_SUPERVISE)
        {
            Ok(())
        } else {
            Err(room_forbidden())
        }
    }

    pub fn assert_can_act_without_room(user: &AuthenticatedUser) -> Result<(), ExamError> {
        if has_permission(user, PERM_MANAGE_ALL) || has_permission(user, PERM_SUPERVISE) {
            Ok(())
        } else {
            Err(room_forbidden())
        }
    }
}
