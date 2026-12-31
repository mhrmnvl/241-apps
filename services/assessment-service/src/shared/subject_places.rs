use std::collections::{HashMap, HashSet};

use service_kit::error::AppError;
use uuid::Uuid;

use crate::clients::academic_lookup::AcademicLookupPort;
use crate::shared::report_card_layout::SubjectPlacementDto;
use crate::shared::report_card_types::UnscoredSubjectDto;

fn unavailable() -> AppError {
    AppError::service_unavailable("SUBJECT_ORDER_UNAVAILABLE")
}

pub(crate) async fn load_subject_places(
    academic: &dyn AcademicLookupPort,
    wanted: HashSet<Uuid>,
) -> Result<HashMap<Uuid, SubjectPlacementDto>, AppError> {
    if wanted.is_empty() {
        return Ok(HashMap::new());
    }
    let ids: Vec<Uuid> = wanted.iter().copied().collect();
    let places: HashMap<Uuid, SubjectPlacementDto> = academic
        .list_subject_places(&ids)
        .await
        .map_err(|_| unavailable())?
        .into_iter()
        .map(|place| {
            let placement = SubjectPlacementDto {
                subject_id: place.subject_id,
                parent_label: place.parent_label,
                sort_order: place.sort_order,
            };
            (place.subject_id, placement)
        })
        .collect();
    if wanted.iter().all(|id| places.contains_key(id)) {
        Ok(places)
    } else {
        Err(unavailable())
    }
}

pub(crate) fn sorted_places(
    places: impl IntoIterator<Item = SubjectPlacementDto>,
) -> Vec<SubjectPlacementDto> {
    let mut sorted: Vec<SubjectPlacementDto> = places.into_iter().collect();
    sorted.sort_by_key(|place| (place.sort_order, place.subject_id));
    sorted
}

pub(crate) async fn load_class_subjects(
    academic: &dyn AcademicLookupPort,
    classroom_id: Uuid,
    semester_id: Uuid,
) -> Result<Vec<UnscoredSubjectDto>, AppError> {
    let assignments = academic
        .list_teaching_assignments_by_classroom(classroom_id, semester_id)
        .await?;
    let mut seen = HashSet::with_capacity(assignments.len());
    let mut subjects: Vec<UnscoredSubjectDto> = assignments
        .into_iter()
        .filter(|assignment| seen.insert(assignment.subject_id))
        .map(|assignment| UnscoredSubjectDto {
            subject_id: assignment.subject_id,
            name: assignment.subject_name,
        })
        .collect();
    subjects.sort_by(|a, b| (&a.name, a.subject_id).cmp(&(&b.name, b.subject_id)));
    Ok(subjects)
}
