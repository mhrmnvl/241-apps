use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::nis_plan::{BuiltNisPlan, build_nis_plan};
use crate::modules::enrollments::domain::dto_nis::{
    ComposeNisRequest, NisComposeDto, NisFailureDto,
};
use crate::modules::enrollments::repo;
use crate::shared::audit::record_audit;
use crate::shared::enums::AdmissionStatus;
use crate::state::AdmissionState;

const STUDENT_FAILURE: &str = "Gagal memperbarui NIS di data santri";

struct SyncTarget {
    application_id: Uuid,
    student_id: Uuid,
    nis: String,
}

fn collect_sync_targets(
    built: &BuiltNisPlan,
    changed_ids: &HashSet<Uuid>,
    sync_students: bool,
) -> Vec<SyncTarget> {
    let assigned: HashMap<Uuid, &str> = built
        .plan
        .assignments
        .iter()
        .map(|a| (a.application_id, a.nis.as_str()))
        .collect();
    built
        .candidates
        .iter()
        .filter_map(|row| {
            let nis = assigned
                .get(&row.application_id)
                .copied()
                .or(row.current_nis.as_deref())?;
            let student_id = row.student_id?;
            if row.status == AdmissionStatus::Enrolled
                && (sync_students || changed_ids.contains(&row.application_id))
            {
                Some(SyncTarget {
                    application_id: row.application_id,
                    student_id,
                    nis: nis.to_owned(),
                })
            } else {
                None
            }
        })
        .collect()
}

async fn park_student_nis(
    state: &AdmissionState,
    t: &SyncTarget,
    bearer: &str,
    failed_ids: &mut HashSet<Uuid>,
) {
    let hex = t.student_id.simple().to_string();
    let temp_nis = format!("T{}", &hex[..18]);
    if let Err(err) = state
        .student_enrollment
        .update_nis(t.student_id, &temp_nis, bearer)
        .await
    {
        tracing::error!(student_id = %t.student_id, error = %err, "parking NIS failed");
        failed_ids.insert(t.application_id);
    }
}

async fn apply_final_student_nis(
    state: &AdmissionState,
    t: &SyncTarget,
    bearer: &str,
    failed_ids: &mut HashSet<Uuid>,
) {
    if let Err(err) = state
        .student_enrollment
        .update_nis(t.student_id, &t.nis, bearer)
        .await
    {
        tracing::error!(student_id = %t.student_id, error = %err, "setting final NIS failed");
        failed_ids.insert(t.application_id);
    }
}

async fn sync_student_nis_two_pass(
    state: &AdmissionState,
    targets: &[SyncTarget],
    bearer: &str,
) -> Vec<NisFailureDto> {
    let mut failed_ids = HashSet::new();
    for t in targets {
        park_student_nis(state, t, bearer, &mut failed_ids).await;
    }
    for t in targets {
        apply_final_student_nis(state, t, bearer, &mut failed_ids).await;
    }
    targets
        .iter()
        .filter(|t| failed_ids.contains(&t.application_id))
        .map(|t| NisFailureDto {
            application_id: t.application_id,
            reason: STUDENT_FAILURE.to_owned(),
        })
        .collect()
}

fn collect_write_changes(
    built: &BuiltNisPlan,
    expected_changes: i64,
) -> Result<Vec<(Uuid, String)>, AppError> {
    if built.plan.changes != expected_changes {
        return Err(AppError::conflict(
            "NIS_PLAN_CHANGED",
            "Hasil susun NIS berubah, lihat pratinjau lagi",
        ));
    }
    let by_id: HashMap<Uuid, AdmissionStatus> = built
        .candidates
        .iter()
        .map(|c| (c.application_id, c.status))
        .collect();
    let held_changes = built.plan.assignments.iter().any(|a| {
        a.previous.as_deref().is_some_and(|p| p != a.nis)
            && by_id.get(&a.application_id) == Some(&AdmissionStatus::Enrolling)
    });
    if held_changes {
        return Err(AppError::conflict(
            "ENROLLING_NIS_CHANGED",
            "Ada pendaftar Tertahan yang NIS-nya akan berubah, selesaikan dulu",
        ));
    }
    Ok(built
        .plan
        .assignments
        .iter()
        .filter(|a| a.previous.as_deref() != Some(a.nis.as_str()))
        .map(|a| (a.application_id, a.nis.clone()))
        .collect())
}

pub(in crate::modules::enrollments) async fn compose_nis(
    state: &AdmissionState,
    actor_id: Uuid,
    bearer: &str,
    req: ComposeNisRequest,
) -> Result<NisComposeDto, AppError> {
    if req.expected_changes < 0 {
        return Err(AppError::bad_request("expectedChanges tidak boleh negatif"));
    }
    let built = build_nis_plan(state, req.academic_year_id).await?;
    let to_write = collect_write_changes(&built, req.expected_changes)?;
    repo::write_nis(&state.pool, req.academic_year_id, &to_write).await?;

    let changed_ids: HashSet<Uuid> = to_write.iter().map(|(id, _)| *id).collect();
    let targets = collect_sync_targets(&built, &changed_ids, req.sync_students.unwrap_or(false));
    let failed = sync_student_nis_two_pass(state, &targets, bearer).await;
    let written = i64::try_from(to_write.len()).unwrap_or(0);
    let actor = actor_id.to_string();
    let ay_str = req.academic_year_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.enrollment.compose_nis",
        "admission_applications",
        Some(&ay_str),
        Some(json!({ "written": written, "created": built.plan.created, "changed": built.plan.changes, "failedCount": failed.len() })),
    )
    .await;
    Ok(NisComposeDto {
        academic_year_id: req.academic_year_id,
        written,
        created: built.plan.created,
        changed: built.plan.changes,
        failed,
    })
}
