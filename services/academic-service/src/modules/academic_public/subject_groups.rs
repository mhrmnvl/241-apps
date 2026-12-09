use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use uuid::Uuid;

use super::dtos::{
    AcademicPublicSubjectDto, AcademicPublicSubjectGroupDto, RawActiveSubject,
    RawCurriculumSubject, RawGradeCurriculum, RawGradeSubjectLayout,
};

pub(crate) const DEFAULT_SUBJECT_GROUP_LABEL: &str = "Umum & Utama";

pub(crate) fn cmp_name(left: &str, right: &str) -> Ordering {
    left.to_lowercase()
        .cmp(&right.to_lowercase())
        .then_with(|| left.cmp(right))
}

pub(crate) fn group_layouts_by_grade(
    layouts: &[RawGradeSubjectLayout],
) -> HashMap<Uuid, Vec<&RawGradeSubjectLayout>> {
    let mut by_grade: HashMap<Uuid, Vec<&RawGradeSubjectLayout>> = HashMap::new();
    for layout in layouts {
        by_grade.entry(layout.grade_id).or_default().push(layout);
    }
    for rows in by_grade.values_mut() {
        rows.sort_by_key(|layout| layout.sort_order);
    }
    by_grade
}

pub(crate) fn resolve_grade_curriculum(
    curriculum: Option<&RawGradeCurriculum>,
) -> (Option<String>, Vec<&RawCurriculumSubject>) {
    let Some(cur) = curriculum.filter(|cur| cur.is_active && !cur.is_deleted) else {
        return (None, Vec::new());
    };
    let active_subjects = cur
        .curriculum_subjects
        .iter()
        .filter(|entry| !entry.is_deleted && !entry.subject.is_deleted)
        .collect();
    (Some(cur.name.clone()), active_subjects)
}

struct GradeGroupBuilder<'a> {
    groups: Vec<AcademicPublicSubjectGroupDto>,
    group_index: HashMap<String, usize>,
    seen_in_grade: HashSet<Uuid>,
    displayed_subject_ids: &'a mut HashSet<Uuid>,
}

impl<'a> GradeGroupBuilder<'a> {
    fn new(displayed_subject_ids: &'a mut HashSet<Uuid>) -> Self {
        Self {
            groups: Vec::new(),
            group_index: HashMap::new(),
            seen_in_grade: HashSet::new(),
            displayed_subject_ids,
        }
    }

    fn push(&mut self, label: &str, subject_id: Uuid, subject: &RawActiveSubject) {
        if !self.seen_in_grade.insert(subject_id) {
            return;
        }
        self.displayed_subject_ids.insert(subject_id);
        let item = AcademicPublicSubjectDto {
            code: subject.code.clone(),
            name: subject.name.clone(),
        };
        if let Some(&idx) = self.group_index.get(label) {
            self.groups[idx].subjects.push(item);
        } else {
            let idx = self.groups.len();
            self.group_index.insert(label.to_owned(), idx);
            self.groups.push(AcademicPublicSubjectGroupDto {
                label: label.to_owned(),
                subjects: vec![item],
            });
        }
    }
}

pub(crate) fn build_subject_groups(
    layouts: &[&RawGradeSubjectLayout],
    active_subjects_by_id: &HashMap<Uuid, &RawActiveSubject>,
    active_curriculum_subjects: &[&RawCurriculumSubject],
    displayed_subject_ids: &mut HashSet<Uuid>,
) -> Vec<AcademicPublicSubjectGroupDto> {
    let curriculum_subject_ids: HashSet<Uuid> = active_curriculum_subjects
        .iter()
        .map(|entry| entry.subject_id)
        .collect();
    let has_curriculum_subjects = !curriculum_subject_ids.is_empty();
    let mut builder = GradeGroupBuilder::new(displayed_subject_ids);

    for layout in layouts {
        let Some(subject) = active_subjects_by_id.get(&layout.subject_id) else {
            continue;
        };
        if has_curriculum_subjects && !curriculum_subject_ids.contains(&layout.subject_id) {
            continue;
        }
        let label = layout
            .parent_label
            .as_deref()
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .unwrap_or(DEFAULT_SUBJECT_GROUP_LABEL);
        builder.push(label, layout.subject_id, subject);
    }

    let mut unlaid_out: Vec<&RawCurriculumSubject> = active_curriculum_subjects.to_vec();
    unlaid_out.sort_by(|left, right| cmp_name(&left.subject.name, &right.subject.name));
    for entry in unlaid_out {
        builder.push(
            DEFAULT_SUBJECT_GROUP_LABEL,
            entry.subject_id,
            &entry.subject,
        );
    }
    builder.groups
}
