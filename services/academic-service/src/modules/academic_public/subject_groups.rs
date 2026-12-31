use std::cmp::Ordering;
use std::collections::HashSet;

use uuid::Uuid;

use super::dto::{AcademicPublicSubjectDto, AcademicPublicSubjectGroupDto, RawGradeCurriculum};
use crate::shared::subject_order::SubjectPlaceRow;

pub(crate) fn cmp_name(left: &str, right: &str) -> Ordering {
    left.to_lowercase()
        .cmp(&right.to_lowercase())
        .then_with(|| left.cmp(right))
}

pub(crate) fn active_curriculum(
    curriculum: Option<&RawGradeCurriculum>,
) -> Option<&RawGradeCurriculum> {
    curriculum.filter(|curriculum| curriculum.is_active && !curriculum.is_deleted)
}

pub(crate) fn build_subject_groups(
    places: &[SubjectPlaceRow],
    curriculum: Option<&RawGradeCurriculum>,
    displayed_subject_ids: &mut HashSet<Uuid>,
) -> Vec<AcademicPublicSubjectGroupDto> {
    let mut groups: Vec<AcademicPublicSubjectGroupDto> = Vec::new();
    let Some(curriculum) = curriculum else {
        return groups;
    };
    let taught = places
        .iter()
        .filter(|place| !place.is_deleted && curriculum.subject_ids.contains(&place.subject_id));
    for place in taught {
        displayed_subject_ids.insert(place.subject_id);
        let subject = AcademicPublicSubjectDto {
            code: place.code.clone(),
            name: place.name.clone(),
        };
        match groups
            .iter_mut()
            .find(|group| group.label == place.group_name)
        {
            Some(group) => group.subjects.push(subject),
            None => groups.push(AcademicPublicSubjectGroupDto {
                label: place.group_name.clone(),
                subjects: vec![subject],
            }),
        }
    }
    groups
}
