pub(crate) mod list;
pub(crate) mod makeup_participants;
pub(crate) mod makeups;
pub(crate) mod participants;
pub(crate) mod read;
pub(crate) mod sessions;
pub(crate) mod window;
pub(crate) mod write;

use std::collections::HashSet;
use std::str::FromStr;

use serde_json::Value;
use sqlx::{FromRow, PgPool, Postgres, Transaction};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::{ActivityEventRef, ExamDeliveryMode, ExamEventStatus};
use crate::modules::exam_schedules::domain::{
    ExamSchedule, ExamScheduleKind, ExamScheduleStatus, MakeupReason, ScheduleParticipant,
};
use crate::shared::access_code::ActivityTokenMode;
use crate::shared::policy::ExamType;

pub(crate) const SCHEDULE_SELECT: &str = "
    SELECT
        s.id,
        s.delivery_mode,
        s.package_id,
        p.title AS package_title,
        COALESCE(p.subject_id, a.subject_id) AS subject_id,
        s.classroom_id,
        s.semester_id,
        s.event_id,
        e.name AS event_name,
        s.starts_at,
        s.ends_at,
        s.duration_minutes,
        s.type AS exam_type,
        s.kind,
        s.makeup_of_id,
        s.token_rotation,
        s.activity_id,
        a.token_rotation AS activity_token_rotation,
        a.token_mode AS activity_token_mode,
        a.policy AS activity_policy,
        s.min_submit_minutes,
        s.status,
        s.created_by_id,
        s.created_at,
        s.updated_at
    FROM exam_schedules s
    LEFT JOIN exam_packages p ON p.id = s.package_id
    LEFT JOIN exam_events e ON e.id = s.event_id
    LEFT JOIN exam_activities a ON a.id = s.activity_id
";

#[derive(FromRow)]
pub(crate) struct ScheduleRow {
    id: Uuid,
    delivery_mode: String,
    package_id: Option<Uuid>,
    package_title: Option<String>,
    subject_id: Option<Uuid>,
    classroom_id: Uuid,
    semester_id: Uuid,
    event_id: Option<Uuid>,
    event_name: Option<String>,
    starts_at: jiff_sqlx::Timestamp,
    ends_at: jiff_sqlx::Timestamp,
    duration_minutes: i32,
    exam_type: String,
    kind: String,
    makeup_of_id: Option<Uuid>,
    token_rotation: i32,
    activity_id: Option<Uuid>,
    activity_token_rotation: Option<i32>,
    activity_token_mode: Option<String>,
    activity_policy: Option<Value>,
    min_submit_minutes: i32,
    status: String,
    created_by_id: Uuid,
    created_at: jiff_sqlx::Timestamp,
    updated_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
pub(crate) struct ParticipantRowDb {
    schedule_id: Uuid,
    student_id: Uuid,
    reason: String,
    note: Option<String>,
    added_by_id: Uuid,
    created_at: jiff_sqlx::Timestamp,
}

#[derive(FromRow)]
struct EventRefRow {
    semester_id: Uuid,
    exam_type: String,
    status: String,
    starts_at: jiff_sqlx::Timestamp,
    ends_at: jiff_sqlx::Timestamp,
}

fn parse_token_mode(raw: &str) -> Result<ActivityTokenMode, ExamError> {
    match raw {
        "ROTATING" => Ok(ActivityTokenMode::Rotating),
        "STATIC" => Ok(ActivityTokenMode::Static),
        _ => Err(ExamError::internal(format!("invalid token_mode: {raw}"))),
    }
}

impl ScheduleRow {
    pub(crate) fn into_entity(self) -> Result<ExamSchedule, ExamError> {
        let activity_token_mode = self
            .activity_token_mode
            .as_deref()
            .map(parse_token_mode)
            .transpose()?;
        Ok(ExamSchedule {
            id: self.id,
            delivery_mode: ExamDeliveryMode::from_str(&self.delivery_mode)?,
            package_id: self.package_id,
            package_title: self.package_title,
            subject_id: self.subject_id,
            classroom_id: self.classroom_id,
            semester_id: self.semester_id,
            event_id: self.event_id,
            event_name: self.event_name,
            starts_at: self.starts_at.to_jiff(),
            ends_at: self.ends_at.to_jiff(),
            duration_minutes: self.duration_minutes,
            exam_type: ExamType::from_str(&self.exam_type)?,
            kind: ExamScheduleKind::from_str(&self.kind)?,
            makeup_of_id: self.makeup_of_id,
            token_rotation: self.token_rotation,
            activity_id: self.activity_id,
            activity_token_rotation: self.activity_token_rotation,
            activity_token_mode,
            activity_policy: self.activity_policy,
            min_submit_minutes: self.min_submit_minutes,
            status: ExamScheduleStatus::from_str(&self.status)?,
            created_by_id: self.created_by_id,
            created_at: self.created_at.to_jiff(),
            updated_at: self.updated_at.to_jiff(),
        })
    }
}

impl ParticipantRowDb {
    pub(crate) fn into_entity(self) -> Result<ScheduleParticipant, ExamError> {
        Ok(ScheduleParticipant {
            schedule_id: self.schedule_id,
            student_id: self.student_id,
            reason: MakeupReason::from_str(&self.reason)?,
            note: self.note,
            added_by_id: self.added_by_id,
            created_at: self.created_at.to_jiff(),
        })
    }
}

pub(crate) fn dedup_uuids(ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(ids.len());
    ids.iter().copied().filter(|id| seen.insert(*id)).collect()
}

pub(crate) async fn lock_schedule_family(
    tx: &mut Transaction<'_, Postgres>,
    original_id: Uuid,
) -> Result<(), ExamError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(original_id.to_string())
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub(crate) async fn find_event_ref(
    pool: &PgPool,
    event_id: Uuid,
) -> Result<Option<ActivityEventRef>, ExamError> {
    let row: Option<EventRefRow> = sqlx::query_as(
        "SELECT semester_id, type AS exam_type, status, starts_at, ends_at
         FROM exam_events WHERE id = $1",
    )
    .bind(event_id)
    .fetch_optional(pool)
    .await?;
    row.map(|r| {
        Ok(ActivityEventRef {
            semester_id: r.semester_id,
            exam_type: ExamType::from_str(&r.exam_type)?,
            status: ExamEventStatus::from_str(&r.status)?,
            starts_at: r.starts_at.to_jiff(),
            ends_at: r.ends_at.to_jiff(),
        })
    })
    .transpose()
}
