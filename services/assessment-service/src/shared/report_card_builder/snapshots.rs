use std::collections::{HashMap, HashSet};

use serde::de::DeserializeOwned;
use serde_json::Value;
use service_kit::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use super::build_live_report_card_scoped;
use crate::shared::conduct_words::fill_missing_words;
use crate::shared::report_card_types::{PrintedStudentDto, ReportCardPrintPart};
use crate::state::AssessmentState;

#[derive(sqlx::FromRow)]
struct PublishedSnapshotRow {
    id: Uuid,
    enrollment_id: Uuid,
    print_snapshot: Option<Value>,
}

pub(crate) fn read_snapshot<T: DeserializeOwned>(
    card_id: Uuid,
    stored: Value,
) -> Result<T, AppError> {
    serde_json::from_value(stored).map_err(|_| {
        AppError::internal(format!(
            "the stored copy of report card {card_id} cannot be read"
        ))
    })
}

pub(crate) async fn apply_published_snapshots(
    pool: &PgPool,
    students: Vec<PrintedStudentDto>,
) -> Result<Vec<PrintedStudentDto>, AppError> {
    if students.is_empty() {
        return Ok(students);
    }
    let ids: Vec<Uuid> = students.iter().map(|s| s.enrollment_id).collect();
    let rows = sqlx::query_as::<_, PublishedSnapshotRow>(
        "SELECT id, enrollment_id, print_snapshot \
         FROM report_cards \
         WHERE enrollment_id = ANY($1) AND is_published = TRUE AND deleted_at IS NULL",
    )
    .bind(&ids)
    .fetch_all(pool)
    .await?;
    let mut card_of: HashMap<Uuid, PublishedSnapshotRow> = rows
        .into_iter()
        .map(|row| (row.enrollment_id, row))
        .collect();
    students
        .into_iter()
        .map(|mut student| {
            let Some(card) = card_of.remove(&student.enrollment_id) else {
                return Ok(student);
            };
            if let Some(stored) = card.print_snapshot {
                let mut frozen: PrintedStudentDto = read_snapshot(card.id, stored)?;
                fill_missing_words(&mut frozen.personality, &mut frozen.extracurriculars);
                frozen.is_draft = false;
                frozen.personal_data = student.personal_data;
                return Ok(frozen);
            }
            student.is_draft = false;
            Ok(student)
        })
        .collect()
}

fn strip_personal_data(student: &PrintedStudentDto) -> Result<Value, AppError> {
    let mut val = serde_json::to_value(student)
        .map_err(|err| AppError::internal(format!("serialize the report card snapshot: {err}")))?;
    if let Some(obj) = val.as_object_mut() {
        obj.remove("personalData");
    }
    Ok(val)
}

pub(crate) async fn build_frozen_snapshots(
    state: &AssessmentState,
    classroom_id: Uuid,
    semester_id: Uuid,
    enrollment_ids: &[Uuid],
) -> Result<HashMap<Uuid, Value>, AppError> {
    if enrollment_ids.is_empty() {
        return Ok(HashMap::new());
    }
    let data = build_live_report_card_scoped(
        state,
        classroom_id,
        Some(semester_id),
        None,
        Some(enrollment_ids),
        ReportCardPrintPart::Recap,
    )
    .await?;
    let wanted: HashSet<Uuid> = enrollment_ids.iter().copied().collect();
    let mut out = HashMap::with_capacity(wanted.len());
    for student in &data.students {
        if wanted.contains(&student.enrollment_id) {
            out.insert(student.enrollment_id, strip_personal_data(student)?);
        }
    }
    Ok(out)
}
