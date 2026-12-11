pub(crate) mod advance;
pub(crate) mod mutations;
pub(crate) mod presets;
pub(crate) mod read;
pub(crate) mod readiness;
pub(crate) mod write;

use std::collections::HashSet;
use std::str::FromStr;

use serde_json::Value;
use sqlx::{FromRow, Postgres, Transaction};
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_activities::domain::{
    ActivityStatus, ActivityTokenMode, ExamActivity, ExamDeliveryMode, ExamOfflineKind,
};
use crate::shared::policy::{ExamType, default_policy, parse_policy};

pub(super) const ACTIVITY_COLS: &str = "id, semester_id, event_id, grade_id, subject_id, package_id, \
    type, token_mode, token_rotation, preset_id, policy, starts_at, ends_at, duration_minutes, \
    delivery_mode, offline_kind, max_score, auto_status, status, created_by_id";

#[derive(Debug, FromRow)]
pub(super) struct ActivityRow {
    pub(super) id: Uuid,
    pub(super) semester_id: Uuid,
    pub(super) event_id: Option<Uuid>,
    pub(super) grade_id: Uuid,
    pub(super) subject_id: Uuid,
    pub(super) package_id: Option<Uuid>,
    #[sqlx(rename = "type")]
    pub(super) exam_type: String,
    pub(super) token_mode: String,
    pub(super) token_rotation: i32,
    pub(super) preset_id: Option<Uuid>,
    pub(super) policy: Value,
    pub(super) starts_at: jiff_sqlx::Timestamp,
    pub(super) ends_at: jiff_sqlx::Timestamp,
    pub(super) duration_minutes: i32,
    pub(super) delivery_mode: String,
    pub(super) offline_kind: Option<String>,
    pub(super) max_score: f64,
    pub(super) auto_status: bool,
    pub(super) status: String,
    pub(super) created_by_id: Uuid,
}

impl ActivityRow {
    pub(super) fn into_entity(self) -> Result<ExamActivity, ExamError> {
        let exam_type = ExamType::from_str(&self.exam_type)
            .map_err(|err| ExamError::internal(format!("corrupt activity type: {err}")))?;
        let policy = parse_policy(&self.policy, default_policy(exam_type))
            .map_err(|err| ExamError::internal(format!("corrupt activity policy: {err}")))?;
        let offline_kind = self
            .offline_kind
            .as_deref()
            .map(ExamOfflineKind::from_str)
            .transpose()?;
        Ok(ExamActivity {
            id: self.id,
            semester_id: self.semester_id,
            event_id: self.event_id,
            grade_id: self.grade_id,
            subject_id: self.subject_id,
            package_id: self.package_id,
            exam_type,
            token_mode: ActivityTokenMode::from_str(&self.token_mode)?,
            token_rotation: self.token_rotation,
            preset_id: self.preset_id,
            policy,
            starts_at: self.starts_at.to_jiff(),
            ends_at: self.ends_at.to_jiff(),
            duration_minutes: self.duration_minutes,
            delivery_mode: ExamDeliveryMode::from_str(&self.delivery_mode)?,
            offline_kind,
            max_score: self.max_score,
            auto_status: self.auto_status,
            status: ActivityStatus::from_str(&self.status)?,
            created_by_id: self.created_by_id,
        })
    }
}

pub(super) fn dedup_uuids(ids: &[Uuid]) -> Vec<Uuid> {
    let mut seen = HashSet::with_capacity(ids.len());
    ids.iter().copied().filter(|id| seen.insert(*id)).collect()
}

pub(super) async fn missing_classrooms_tx(
    tx: &mut Transaction<'_, Postgres>,
    activity_id: Uuid,
    classroom_ids: &[Uuid],
) -> Result<Vec<Uuid>, ExamError> {
    let existing: Vec<Uuid> = sqlx::query_scalar(
        "SELECT classroom_id FROM exam_schedules WHERE activity_id = $1 AND kind = 'REGULAR'",
    )
    .bind(activity_id)
    .fetch_all(&mut **tx)
    .await?;
    let have: HashSet<Uuid> = existing.into_iter().collect();
    Ok(dedup_uuids(classroom_ids)
        .into_iter()
        .filter(|id| !have.contains(id))
        .collect())
}

pub(super) async fn create_schedules_tx(
    tx: &mut Transaction<'_, Postgres>,
    activity: &ExamActivity,
    package_id: Option<Uuid>,
    classroom_ids: &[Uuid],
) -> Result<(), ExamError> {
    if let Some(pid) = package_id {
        sqlx::query(
            "UPDATE exam_packages SET status = 'LOCKED', locked_at = NOW(), updated_at = NOW()
             WHERE id = $1 AND status = 'APPROVED' AND deleted_at IS NULL",
        )
        .bind(pid)
        .execute(&mut **tx)
        .await?;
        let locked: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM exam_packages WHERE id = $1 AND status = 'LOCKED' AND deleted_at IS NULL",
        )
        .bind(pid)
        .fetch_optional(&mut **tx)
        .await?;
        if locked.is_none() {
            return Err(ExamError::conflict(
                "PACKAGE_NOT_APPROVED",
                "Paket belum disetujui dan tidak bisa dijadwalkan",
            ));
        }
    }
    let unique = dedup_uuids(classroom_ids);
    if unique.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO exam_schedules (
            package_id, delivery_mode, classroom_id, semester_id, event_id,
            starts_at, ends_at, duration_minutes, type, created_by_id, activity_id
         )
         SELECT $1, $2, cid, $4, $5, $6, $7, $8, $9, $10, $11
         FROM UNNEST($3::uuid[]) AS cid",
    )
    .bind(package_id)
    .bind(activity.delivery_mode.as_str())
    .bind(&unique)
    .bind(activity.semester_id)
    .bind(activity.event_id)
    .bind(jiff_sqlx::Timestamp::from(activity.starts_at))
    .bind(jiff_sqlx::Timestamp::from(activity.ends_at))
    .bind(activity.duration_minutes)
    .bind(activity.exam_type.as_str())
    .bind(activity.created_by_id)
    .bind(activity.id)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub(super) async fn write_audit_tx(
    tx: &mut Transaction<'_, Postgres>,
    activity_id: Uuid,
    actor_id: Uuid,
    action: &str,
    before: Option<Value>,
    after: Option<Value>,
) -> Result<(), ExamError> {
    sqlx::query(
        "INSERT INTO exam_activity_audit_logs (activity_id, actor_id, action, before, after)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(activity_id)
    .bind(actor_id)
    .bind(action)
    .bind(before)
    .bind(after)
    .execute(&mut **tx)
    .await?;
    Ok(())
}
