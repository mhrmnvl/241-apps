use std::collections::HashMap;

use platform_core::error::AppError;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::letters::domain::{LetterType, SignerRoleSlot, truncate_chars};
use crate::modules::letters::repo;
use crate::modules::letters::use_cases::resolve_user_names;
use crate::platform::student_lookup::StudentBiodataRef;
use crate::state::CounselingState;

pub(super) struct ResolvedSingleStudent {
    pub student_id: Uuid,
    pub student_user_id: Uuid,
    pub nis: Option<String>,
    pub name: String,
    pub classroom_name: Option<String>,
    pub parent_name_default: Option<String>,
}

fn pick_parent_name(biodata: Option<&StudentBiodataRef>) -> Option<String> {
    let bio = biodata?;
    [&bio.father, &bio.mother, &bio.guardian]
        .into_iter()
        .flatten()
        .map(|party| party.name.trim())
        .find(|name| !name.is_empty())
        .map(|name| truncate_chars(name, 150))
}

pub(super) async fn classroom_name_map(
    state: &CounselingState,
) -> Result<HashMap<Uuid, String>, AppError> {
    let classrooms = state.academic_lookup.list_classrooms().await?;
    Ok(classrooms
        .into_iter()
        .map(|c| (c.id, truncate_chars(c.name.trim(), 80)))
        .collect())
}

pub(super) async fn directory_classroom_map(
    state: &CounselingState,
) -> Result<HashMap<Uuid, Uuid>, AppError> {
    let directory = state.student_lookup.list_active_directory().await?;
    Ok(directory
        .into_iter()
        .filter_map(|d| d.active_classroom_id.map(|cid| (d.id, cid)))
        .collect())
}

pub(super) async fn resolve_single_student(
    state: &CounselingState,
    student_id: Uuid,
) -> Result<ResolvedSingleStudent, AppError> {
    let students = state.student_lookup.by_ids(&[student_id]).await?;
    let student = students
        .into_iter()
        .find(|s| s.id == student_id)
        .ok_or_else(|| {
            AppError::bad_request_code("STUDENT_NOT_FOUND", "Data santri tidak ditemukan")
        })?;
    let dir_map = directory_classroom_map(state).await?;
    let cls_map = classroom_name_map(state).await?;
    let classroom_name = dir_map
        .get(&student_id)
        .and_then(|cid| cls_map.get(cid))
        .filter(|name| !name.is_empty())
        .cloned();
    let names = resolve_user_names(state, &[student.user_id]).await?;
    let raw_name = names
        .get(&student.user_id)
        .map(String::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or(&student.nis);
    let biodata = state.student_lookup.biodata_by_ids(&[student_id]).await?;
    let parent_name_default = pick_parent_name(biodata.iter().find(|b| b.id == student_id));
    let nis = (!student.nis.trim().is_empty()).then(|| truncate_chars(student.nis.trim(), 30));
    Ok(ResolvedSingleStudent {
        student_id,
        student_user_id: student.user_id,
        nis,
        name: truncate_chars(raw_name, 150),
        classroom_name,
        parent_name_default,
    })
}

pub(super) async fn resolve_semester_and_ay(
    state: &CounselingState,
    requested_sem: Option<Uuid>,
    requested_ay: Option<String>,
) -> Result<(Option<Uuid>, Option<String>), AppError> {
    if requested_sem.is_some() {
        return Ok((requested_sem, requested_ay));
    }
    let active = state.academic_lookup.active_semester().await?;
    let sem_id = active.as_ref().map(|s| s.id);
    let ay_label = requested_ay.or_else(|| {
        active
            .and_then(|s| s.academic_year_name)
            .map(|v| truncate_chars(v.trim(), 30))
            .filter(|v| !v.is_empty())
    });
    Ok((sem_id, ay_label))
}

pub(super) async fn validate_explicit_signer(
    pool: &PgPool,
    signer_id: Option<Uuid>,
) -> Result<(), AppError> {
    if let Some(sid) = signer_id {
        repo::signers::find_active_signer_by_id(pool, sid)
            .await
            .map_err(|_| {
                AppError::bad_request_code(
                    "SIGNER_NOT_FOUND",
                    "Penandatangan surat tidak ditemukan",
                )
            })?;
    }
    Ok(())
}

pub(super) async fn resolve_default_signers(
    pool: &PgPool,
    letter_type: LetterType,
    primary: Option<Uuid>,
    secondary: Option<Uuid>,
) -> Result<(Option<Uuid>, Option<Uuid>), AppError> {
    validate_explicit_signer(pool, primary).await?;
    validate_explicit_signer(pool, secondary).await?;
    let resolved_primary = match primary {
        Some(id) => Some(id),
        None => repo::signers::find_default_signer_by_slot(pool, SignerRoleSlot::Principal)
            .await?
            .map(|s| s.id),
    };
    let resolved_secondary = match secondary {
        Some(id) => Some(id),
        None if matches!(
            letter_type,
            LetterType::WarningLetter | LetterType::StatementLetter
        ) =>
        {
            repo::signers::find_default_signer_by_slot(pool, SignerRoleSlot::StudentAffairs)
                .await?
                .map(|s| s.id)
        }
        None => None,
    };
    Ok((resolved_primary, resolved_secondary))
}
