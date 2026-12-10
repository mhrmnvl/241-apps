use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

use super::build_live_rapor;
use crate::shared::rapor_types::{PrintedStudentDto, RaporPrintPart};
use crate::state::AssessmentState;

#[derive(sqlx::FromRow)]
struct PublishedSnapshotRow {
    enrollment_id: Uuid,
    rapor_snapshot: Option<Value>,
}

pub async fn apply_published_snapshots(
    pool: &PgPool,
    students: Vec<PrintedStudentDto>,
) -> Result<Vec<PrintedStudentDto>, AppError> {
    if students.is_empty() {
        return Ok(students);
    }
    let ids: Vec<Uuid> = students.iter().map(|s| s.enrollment_id).collect();
    let rows = sqlx::query_as::<_, PublishedSnapshotRow>(
        "SELECT enrollment_id, rapor_snapshot \
         FROM report_cards \
         WHERE enrollment_id = ANY($1) AND is_published = TRUE AND deleted_at IS NULL",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    let mut card_of: HashMap<Uuid, Option<Value>> = rows
        .into_iter()
        .map(|row| (row.enrollment_id, row.rapor_snapshot))
        .collect();
    let out = students
        .into_iter()
        .map(|mut student| {
            let Some(snapshot_opt) = card_of.remove(&student.enrollment_id) else {
                return student;
            };
            if let Some(snapshot_val) = snapshot_opt
                && let Ok(mut frozen) = serde_json::from_value::<PrintedStudentDto>(snapshot_val)
            {
                frozen.is_draft = false;
                frozen.biodata = student.biodata;
                return frozen;
            }
            student.is_draft = false;
            student
        })
        .collect();
    Ok(out)
}

fn strip_biodata(student: &PrintedStudentDto) -> Result<Value, AppError> {
    let mut val = serde_json::to_value(student)
        .map_err(|err| AppError::internal(format!("serialize rapor snapshot: {err}")))?;
    if let Some(obj) = val.as_object_mut() {
        obj.remove("biodata");
    }
    Ok(val)
}

pub async fn build_frozen_snapshots(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
    enrollment_ids: &[Uuid],
) -> Result<HashMap<Uuid, Value>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let data = build_live_rapor(
        state,
        classroom_id,
        Some(semester_id),
        None,
        RaporPrintPart::Rekap,
    )
    .await?;
    let wanted: HashSet<Uuid> = enrollment_ids.iter().copied().collect();
    let mut out = HashMap::with_capacity(wanted.len());
    for student in &data.students {
        if wanted.contains(&student.enrollment_id) {
            out.insert(student.enrollment_id, strip_biodata(student)?);
        }
    }
    Ok(out)
}

pub async fn clear_rapor_snapshot(pool: &PgPool, enrollment_id: Uuid) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE report_cards \
         SET rapor_snapshot = NULL, updated_at = NOW() \
         WHERE enrollment_id = $1 AND deleted_at IS NULL",
    )
    .bind(enrollment_id)
    .execute(pool)
    .await?;
    Ok(())
}
