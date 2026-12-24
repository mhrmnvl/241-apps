use jiff::Timestamp;
use jiff::civil::Date;
use uuid::Uuid;

use crate::clients::reference_lookup::ReferenceLookupPort;
use crate::modules::applicant::domain::dto::DocumentTypeWithDueDateDto;
use crate::modules::document_types::DocumentTypeRow;
use crate::shared::enums::AdmissionDocumentRequirement;
use crate::shared::time::{add_months_clamped, end_of_day_jakarta};

fn compute_due_date(
    start_date: Option<Date>,
    requirement: AdmissionDocumentRequirement,
    late_due_months: Option<i32>,
) -> Option<Timestamp> {
    if requirement != AdmissionDocumentRequirement::Later {
        return None;
    }
    let start = start_date?;
    let months = late_due_months.and_then(|m| u32::try_from(m).ok())?;
    Some(end_of_day_jakarta(add_months_clamped(start, months)))
}

pub(crate) async fn with_late_due_dates(
    types: &[DocumentTypeRow],
    academic_year_id: Option<Uuid>,
    lookup: &dyn ReferenceLookupPort,
) -> Vec<DocumentTypeWithDueDateDto> {
    let needs_date = types
        .iter()
        .any(|t| t.requirement == AdmissionDocumentRequirement::Later);
    let start_date = if needs_date && let Some(year_id) = academic_year_id {
        lookup
            .first_semester_of(year_id)
            .await
            .ok()
            .flatten()
            .and_then(|t| t.start_date)
    } else {
        None
    };

    types
        .iter()
        .map(|t| DocumentTypeWithDueDateDto {
            id: t.id,
            code: t.code.clone(),
            name: t.name.clone(),
            is_required: t.is_required,
            requirement: t.requirement,
            late_due_months: t.late_due_months,
            due_date: compute_due_date(start_date, t.requirement, t.late_due_months),
            sort_order: t.sort_order,
            is_active: t.is_active,
        })
        .collect()
}
