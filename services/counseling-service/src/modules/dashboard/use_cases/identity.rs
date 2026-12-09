use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::dashboard::repo::profile_incidents_cases::ProfileCaseRow;
use crate::modules::dashboard::repo::profile_meta::StudentSnapshotRow;
use crate::platform::student_lookup::StudentBasicRef;
use crate::state::CounselingState;

pub(super) struct ResolvedIdentity {
    pub student_user_id: Option<Uuid>,
    pub student_nis: Option<String>,
    pub fallback_name: String,
    pub classroom_name: Option<String>,
}

pub(super) fn clean_opt(raw: Option<String>) -> Option<String> {
    raw.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

pub(super) async fn resolve_identity(
    state: &CounselingState,
    student_id: Uuid,
    basic: Option<StudentBasicRef>,
    snapshot: Option<StudentSnapshotRow>,
) -> Result<ResolvedIdentity, AppError> {
    if let Some(student) = basic {
        let (directory, classrooms) = tokio::try_join!(
            state.student_lookup.list_active_directory(),
            state.academic_lookup.list_classrooms(),
        )?;
        let classroom_id = directory
            .into_iter()
            .find(|d| d.id == student_id)
            .and_then(|d| d.active_classroom_id);
        let classroom_name = classroom_id.and_then(|cid| {
            classrooms
                .into_iter()
                .find(|c| c.id == cid)
                .and_then(|c| clean_opt(Some(c.name)))
        });
        let student_nis = clean_opt(Some(student.nis));
        let fallback_name = student_nis.clone().unwrap_or_else(|| "Santri".to_owned());
        return Ok(ResolvedIdentity {
            student_user_id: Some(student.user_id),
            student_nis,
            fallback_name,
            classroom_name,
        });
    }
    let snap = snapshot.ok_or_else(|| AppError::not_found("Data santri tidak ditemukan"))?;
    Ok(ResolvedIdentity {
        student_user_id: snap.student_user_id,
        student_nis: clean_opt(snap.student_nis),
        fallback_name: clean_opt(Some(snap.student_name)).unwrap_or_else(|| "Santri".to_owned()),
        classroom_name: clean_opt(snap.classroom_name),
    })
}

pub(super) async fn resolve_names(
    state: &CounselingState,
    student_user_id: Option<Uuid>,
    cases: &[ProfileCaseRow],
) -> Result<HashMap<Uuid, String>, AppError> {
    let mut ids: HashSet<Uuid> = cases
        .iter()
        .filter_map(|c| c.assigned_counselor_user_id)
        .collect();
    if let Some(uid) = student_user_id {
        ids.insert(uid);
    }
    if ids.is_empty() {
        return Ok(HashMap::new());
    }
    let unique: Vec<Uuid> = ids.into_iter().collect();
    state.profile_lookup.resolve_names(&unique).await
}
