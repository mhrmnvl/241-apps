use jiff::civil::Date;
use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::ethics::EthicsSeverity;
use crate::modules::incidents::domain::{
    CreateIncidentInput, IncidentKind, IncidentStatus, UpdateIncidentInput,
};
use crate::modules::incidents::repo::IncidentRecord;
use crate::modules::incidents::repo::queries::find_by_id;

pub(in crate::modules::incidents) struct NewIncident<'a> {
    pub kind: IncidentKind,
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub student_nis_snapshot: Option<&'a str>,
    pub student_name_snapshot: &'a str,
    pub classroom_id: Option<Uuid>,
    pub classroom_name_snapshot: Option<&'a str>,
    pub semester_id: Option<Uuid>,
    pub ethics_rule_id: Option<Uuid>,
    pub occurred_on: Date,
    pub occurred_time: Option<&'a str>,
    pub severity: EthicsSeverity,
    pub points: i32,
    pub summary: &'a str,
    pub chronology: Option<&'a str>,
    pub location: Option<&'a str>,
    pub action_taken: Option<&'a str>,
    pub reported_by_user_id: Uuid,
    pub recorded_by_user_id: Uuid,
}

impl<'a> NewIncident<'a> {
    #[expect(
        clippy::too_many_arguments,
        reason = "Maps validated incident input and resolved external snapshots for SQL insert"
    )]
    pub(in crate::modules::incidents) fn from_input(
        input: &'a CreateIncidentInput,
        student_user_id: Uuid,
        student_nis_snapshot: Option<&'a str>,
        student_name_snapshot: &'a str,
        classroom_id: Option<Uuid>,
        classroom_name_snapshot: Option<&'a str>,
        semester_id: Option<Uuid>,
        severity: EthicsSeverity,
        points: i32,
        reported_by_user_id: Uuid,
        recorded_by_user_id: Uuid,
    ) -> Self {
        Self {
            kind: input.kind,
            student_id: input.student_id,
            student_user_id,
            student_nis_snapshot,
            student_name_snapshot,
            classroom_id,
            classroom_name_snapshot,
            semester_id,
            ethics_rule_id: input.ethics_rule_id,
            occurred_on: input.occurred_on,
            occurred_time: input.occurred_time.as_deref(),
            severity,
            points,
            summary: &input.summary,
            chronology: input.chronology.as_deref(),
            location: input.location.as_deref(),
            action_taken: input.action_taken.as_deref(),
            reported_by_user_id,
            recorded_by_user_id,
        }
    }
}

pub(in crate::modules::incidents) async fn insert(
    pool: &PgPool,
    row: &NewIncident<'_>,
) -> Result<IncidentRecord, AppError> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO student_incidents
            (kind, student_id, student_user_id, student_nis_snapshot, student_name_snapshot,
             classroom_id, classroom_name_snapshot, semester_id, ethics_rule_id,
             occurred_on, occurred_time, severity, points, summary, chronology,
             location, action_taken, reported_by_user_id, recorded_by_user_id)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19)
         RETURNING id",
    )
    .bind(row.kind.as_db())
    .bind(row.student_id)
    .bind(row.student_user_id)
    .bind(row.student_nis_snapshot)
    .bind(row.student_name_snapshot)
    .bind(row.classroom_id)
    .bind(row.classroom_name_snapshot)
    .bind(row.semester_id)
    .bind(row.ethics_rule_id)
    .bind(jiff_sqlx::Date::from(row.occurred_on))
    .bind(row.occurred_time)
    .bind(row.severity.as_db())
    .bind(row.points)
    .bind(row.summary)
    .bind(row.chronology)
    .bind(row.location)
    .bind(row.action_taken)
    .bind(row.reported_by_user_id)
    .bind(row.recorded_by_user_id)
    .fetch_one(pool)
    .await?;
    find_by_id(pool, id).await
}

pub(in crate::modules::incidents) async fn update(
    pool: &PgPool,
    id: Uuid,
    input: &UpdateIncidentInput,
) -> Result<IncidentRecord, AppError> {
    let updated_id: Option<Uuid> = sqlx::query_scalar(
        "UPDATE student_incidents
         SET ethics_rule_id = CASE WHEN $2 THEN $3 ELSE ethics_rule_id END,
             occurred_on = COALESCE($4, occurred_on),
             occurred_time = CASE WHEN $5 THEN $6 ELSE occurred_time END,
             severity = COALESCE($7, severity),
             points = COALESCE($8, points),
             summary = COALESCE($9, summary),
             chronology = CASE WHEN $10 THEN $11 ELSE chronology END,
             location = CASE WHEN $12 THEN $13 ELSE location END,
             action_taken = CASE WHEN $14 THEN $15 ELSE action_taken END,
             status = COALESCE($16, status),
             updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL
         RETURNING id",
    )
    .bind(id)
    .bind(input.ethics_rule_id.is_changed())
    .bind(input.ethics_rule_id.value().copied())
    .bind((input.occurred_on).map(jiff_sqlx::Date::from))
    .bind(input.occurred_time.is_changed())
    .bind(input.occurred_time.value())
    .bind(input.severity.map(EthicsSeverity::as_db))
    .bind(input.points)
    .bind(&input.summary)
    .bind(input.chronology.is_changed())
    .bind(input.chronology.value())
    .bind(input.location.is_changed())
    .bind(input.location.value())
    .bind(input.action_taken.is_changed())
    .bind(input.action_taken.value())
    .bind(input.status.map(IncidentStatus::as_db))
    .fetch_optional(pool)
    .await?;
    let updated_id =
        updated_id.ok_or_else(|| AppError::not_found("Catatan insiden tidak ditemukan"))?;
    find_by_id(pool, updated_id).await
}

pub(in crate::modules::incidents) async fn soft_delete(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), AppError> {
    let affected = sqlx::query(
        "UPDATE student_incidents
         SET deleted_at = now(), updated_at = now()
         WHERE id = $1 AND deleted_at IS NULL",
    )
    .bind(id)
    .execute(pool)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(AppError::not_found("Catatan insiden tidak ditemukan"));
    }
    Ok(())
}
