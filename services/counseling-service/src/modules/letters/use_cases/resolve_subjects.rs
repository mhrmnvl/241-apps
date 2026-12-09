use std::collections::HashMap;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::letters::domain::{
    CreateLetterInput, LetterSubjectInput, LetterSubjectKind, LetterType, truncate_chars,
};
use crate::modules::letters::repo::NewLetterSubject;
use crate::modules::letters::use_cases::resolve_inputs::{
    classroom_name_map, directory_classroom_map, resolve_single_student,
};
use crate::modules::letters::use_cases::resolve_user_names;
use crate::platform::student_lookup::StudentBasicRef;
use crate::state::CounselingState;

pub(super) struct ResolvedSubjectFields {
    pub subject_kind: LetterSubjectKind,
    pub student_id: Option<Uuid>,
    pub student_user_id: Option<Uuid>,
    pub student_nis: Option<String>,
    pub student_name: Option<String>,
    pub classroom_name: Option<String>,
    pub parent_name: Option<String>,
    pub recipient_name: Option<String>,
    pub subjects: Vec<NewLetterSubject>,
    pub target_student_ids: Option<Vec<Uuid>>,
}

fn build_student_subject_row(
    idx: usize,
    item: &LetterSubjectInput,
    student: &StudentBasicRef,
    names: &HashMap<Uuid, String>,
    dir_map: &HashMap<Uuid, Uuid>,
    cls_map: &HashMap<Uuid, String>,
) -> NewLetterSubject {
    let full_name = names
        .get(&student.user_id)
        .map(String::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or(&student.nis);
    let class_name = dir_map.get(&student.id).and_then(|cid| cls_map.get(cid));
    let class_or_role = item
        .class_or_role
        .clone()
        .or_else(|| class_name.map(|c| truncate_chars(c, 100)));
    let nis = (!student.nis.trim().is_empty()).then(|| truncate_chars(student.nis.trim(), 30));
    NewLetterSubject {
        student_id: Some(student.id),
        student_user_id: Some(student.user_id),
        student_nis_snapshot: nis,
        name_snapshot: truncate_chars(full_name, 150),
        class_or_role_snapshot: class_or_role,
        institution_snapshot: item.institution.clone(),
        sort_order: item
            .sort_order
            .unwrap_or_else(|| i32::try_from(idx).unwrap_or(0)),
    }
}

async fn resolve_student_subjects(
    state: &CounselingState,
    inputs: &[LetterSubjectInput],
) -> Result<Vec<NewLetterSubject>, AppError> {
    let ids: Vec<Uuid> = inputs.iter().filter_map(|i| i.student_id).collect();
    let basic = state.student_lookup.by_ids(&ids).await?;
    let basic_map: HashMap<Uuid, StudentBasicRef> = basic.into_iter().map(|s| (s.id, s)).collect();
    for sid in &ids {
        if !basic_map.contains_key(sid) {
            return Err(AppError::bad_request_code(
                "STUDENT_NOT_FOUND",
                "Salah satu data santri subjek tidak ditemukan",
            ));
        }
    }
    let dir_map = directory_classroom_map(state).await?;
    let cls_map = classroom_name_map(state).await?;
    let user_ids: Vec<Uuid> = basic_map.values().map(|s| s.user_id).collect();
    let names = resolve_user_names(state, &user_ids).await?;
    let mut rows = Vec::with_capacity(inputs.len());
    for (idx, item) in inputs.iter().enumerate() {
        let sid = item
            .student_id
            .ok_or_else(|| AppError::bad_request("studentId wajib diisi untuk subjek santri"))?;
        rows.push(build_student_subject_row(
            idx,
            item,
            &basic_map[&sid],
            &names,
            &dir_map,
            &cls_map,
        ));
    }
    Ok(rows)
}

pub(super) async fn resolve_dispensation_subjects(
    state: &CounselingState,
    kind: LetterSubjectKind,
    inputs: &[LetterSubjectInput],
) -> Result<Vec<NewLetterSubject>, AppError> {
    match kind {
        LetterSubjectKind::Student => resolve_student_subjects(state, inputs).await,
        LetterSubjectKind::ExternalPerson => Ok(inputs
            .iter()
            .enumerate()
            .map(|(idx, item)| NewLetterSubject {
                student_id: None,
                student_user_id: None,
                student_nis_snapshot: None,
                name_snapshot: item.name.clone().unwrap_or_default(),
                class_or_role_snapshot: item.class_or_role.clone(),
                institution_snapshot: item.institution.clone(),
                sort_order: item
                    .sort_order
                    .unwrap_or_else(|| i32::try_from(idx).unwrap_or(0)),
            })
            .collect()),
    }
}

pub(super) async fn resolve_create_subjects(
    state: &CounselingState,
    input: &CreateLetterInput,
) -> Result<ResolvedSubjectFields, AppError> {
    let kind = input.subject_kind.unwrap_or(LetterSubjectKind::Student);
    if input.letter_type == LetterType::Dispensation {
        let raw_subjects = input.subjects.as_deref().unwrap_or(&[]);
        let resolved = resolve_dispensation_subjects(state, kind, raw_subjects).await?;
        let target_ids: Vec<Uuid> = resolved.iter().filter_map(|s| s.student_id).collect();
        let single =
            (kind == LetterSubjectKind::Student && resolved.len() == 1).then(|| &resolved[0]);
        return Ok(ResolvedSubjectFields {
            subject_kind: kind,
            student_id: single.and_then(|s| s.student_id),
            student_user_id: single.and_then(|s| s.student_user_id),
            student_nis: single.and_then(|s| s.student_nis_snapshot.clone()),
            student_name: single.map(|s| s.name_snapshot.clone()),
            classroom_name: single.and_then(|s| {
                s.class_or_role_snapshot
                    .as_deref()
                    .map(|v| truncate_chars(v, 80))
            }),
            parent_name: input.parent_name.clone(),
            recipient_name: input.recipient_name.clone(),
            subjects: resolved,
            target_student_ids: (kind == LetterSubjectKind::Student).then_some(target_ids),
        });
    }
    let sid = input
        .student_id
        .ok_or_else(|| AppError::bad_request_code("STUDENT_REQUIRED", "studentId wajib diisi"))?;
    let st = resolve_single_student(state, sid).await?;
    let parent_name = input.parent_name.clone().or(st.parent_name_default);
    let recipient_name = input.recipient_name.clone().or_else(|| {
        (input.letter_type == LetterType::ParentSummons).then(|| {
            parent_name
                .clone()
                .unwrap_or_else(|| truncate_chars(&format!("Orang Tua/Wali {}", st.name), 200))
        })
    });
    Ok(ResolvedSubjectFields {
        subject_kind: LetterSubjectKind::Student,
        student_id: Some(st.student_id),
        student_user_id: Some(st.student_user_id),
        student_nis: st.nis,
        student_name: Some(st.name),
        classroom_name: st.classroom_name,
        parent_name,
        recipient_name,
        subjects: Vec::new(),
        target_student_ids: Some(vec![st.student_id]),
    })
}
