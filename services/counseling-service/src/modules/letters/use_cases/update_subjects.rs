use platform_core::error::AppError;
use platform_core::patch::PatchField;
use uuid::Uuid;

use crate::modules::letters::domain::letter_inputs::validate_dispensation_subjects;
use crate::modules::letters::domain::{
    LetterSubjectInput, LetterSubjectKind, UpdateLetterInput, truncate_chars,
};
use crate::modules::letters::repo::draft_updates::DraftLetterPatch;
use crate::modules::letters::repo::{self, LetterRecord, NewLetterSubject};
use crate::modules::letters::use_cases::resolve_inputs::resolve_single_student;
use crate::modules::letters::use_cases::resolve_subjects::resolve_dispensation_subjects;
use crate::state::CounselingState;

pub(super) async fn resolve_non_dispensation_patch(
    state: &CounselingState,
    existing: &LetterRecord,
    validated: &UpdateLetterInput,
    patch: &mut DraftLetterPatch,
) -> Result<Option<Vec<Uuid>>, AppError> {
    if validated
        .subject_kind
        .is_some_and(|k| k != LetterSubjectKind::Student)
    {
        return Err(AppError::bad_request_code(
            "INVALID_SUBJECT_KIND",
            "Jenis surat ini wajib memilih subjek santri",
        ));
    }
    if matches!(validated.student_id, PatchField::Clear) {
        return Err(AppError::bad_request_code(
            "STUDENT_REQUIRED",
            "studentId tidak boleh dikosongkan",
        ));
    }
    if validated.subjects.as_ref().is_some_and(|s| !s.is_empty()) {
        return Err(AppError::bad_request(
            "Daftar subjek majemuk hanya berlaku untuk surat dispensasi",
        ));
    }
    let mut target_sid = existing.student_id;
    if let PatchField::Set(sid) = validated.student_id {
        let st = resolve_single_student(state, sid).await?;
        patch.student_id_patch = PatchField::Set(st.student_id);
        patch.student_user_id_patch = PatchField::Set(st.student_user_id);
        patch.student_nis_patch = st.nis.map_or(PatchField::Clear, PatchField::Set);
        patch.student_name_patch = PatchField::Set(st.name);
        patch.classroom_name_patch = st.classroom_name.map_or(PatchField::Clear, PatchField::Set);
        if !validated.parent_name.is_changed() {
            patch.parent_name_patch = st
                .parent_name_default
                .map_or(PatchField::Clear, PatchField::Set);
        }
        target_sid = Some(st.student_id);
    }
    Ok(target_sid.map(|sid| vec![sid]))
}

async fn apply_dispensation_subjects_patch(
    state: &CounselingState,
    kind: LetterSubjectKind,
    raw_subjects: Vec<LetterSubjectInput>,
    patch: &mut DraftLetterPatch,
) -> Result<Option<Vec<Uuid>>, AppError> {
    let valid_subjects = validate_dispensation_subjects(kind, raw_subjects)?;
    let rows: Vec<NewLetterSubject> =
        resolve_dispensation_subjects(state, kind, &valid_subjects).await?;
    let target_ids: Vec<Uuid> = rows.iter().filter_map(|s| s.student_id).collect();
    if kind == LetterSubjectKind::Student && rows.len() == 1 {
        let f = &rows[0];
        patch.student_id_patch = f.student_id.map_or(PatchField::Clear, PatchField::Set);
        patch.student_user_id_patch = f.student_user_id.map_or(PatchField::Clear, PatchField::Set);
        patch.student_nis_patch = f
            .student_nis_snapshot
            .clone()
            .map_or(PatchField::Clear, PatchField::Set);
        patch.student_name_patch = PatchField::Set(f.name_snapshot.clone());
        patch.classroom_name_patch = f
            .class_or_role_snapshot
            .as_deref()
            .map(|v| truncate_chars(v, 80))
            .map_or(PatchField::Clear, PatchField::Set);
    } else {
        patch.student_id_patch = PatchField::Clear;
        patch.student_user_id_patch = PatchField::Clear;
        patch.student_nis_patch = PatchField::Clear;
        patch.student_name_patch = PatchField::Clear;
        patch.classroom_name_patch = PatchField::Clear;
    }
    patch.subjects = Some(rows);
    Ok((kind == LetterSubjectKind::Student).then_some(target_ids))
}

pub(super) async fn resolve_dispensation_patch(
    state: &CounselingState,
    existing: &LetterRecord,
    validated: &UpdateLetterInput,
    patch: &mut DraftLetterPatch,
) -> Result<Option<Vec<Uuid>>, AppError> {
    let kind = validated.subject_kind.unwrap_or(existing.subject_kind);
    if let Some(raw_subjects) = validated.subjects.clone() {
        return apply_dispensation_subjects_patch(state, kind, raw_subjects, patch).await;
    }
    if validated
        .subject_kind
        .is_some_and(|k| k != existing.subject_kind)
    {
        return Err(AppError::bad_request(
            "Mengubah subjectKind pada surat dispensasi wajib menyertakan daftar subjects",
        ));
    }
    if kind == LetterSubjectKind::ExternalPerson {
        return Ok(None);
    }
    let current_subjects =
        repo::subjects::list_subjects_for_letter(&state.pool, existing.id).await?;
    Ok(Some(
        current_subjects
            .into_iter()
            .filter_map(|s| s.student_id)
            .collect(),
    ))
}
