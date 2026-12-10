use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use crate::modules::enrollments::domain::dto::{PlacementDto, SetPlacementRequest};
use crate::modules::enrollments::repo::{self, SetPlacementOutcome};
use crate::shared::audit::record_audit;
use crate::shared::enums::AdmissionStatus;
use crate::state::AdmissionState;

fn map_placement_outcome(outcome: SetPlacementOutcome) -> Result<bool, AppError> {
    match outcome {
        SetPlacementOutcome::Updated { nis_cleared } => Ok(nis_cleared),
        SetPlacementOutcome::NotFound => Err(AppError::not_found("Pendaftar tidak ditemukan")),
        SetPlacementOutcome::AlreadyEnrollingOrEnrolled => Err(AppError::conflict(
            "ALREADY_ENROLLED",
            "Pendaftar sudah diproses menjadi santri",
        )),
        SetPlacementOutcome::NisLocked => Err(AppError::conflict(
            "NIS_LOCKED",
            "NIS sudah dikunci, tingkat kelas tidak bisa diubah",
        )),
    }
}

async fn audit_placement(state: &AdmissionState, actor_id: Uuid, dto: &PlacementDto) {
    let actor = actor_id.to_string();
    let res_id = dto.application_id.to_string();
    let payload = json!({
        "admissionType": dto.admission_type,
        "targetGradeId": dto.target_grade_id,
        "targetGradeLevel": dto.target_grade_level,
        "nisCleared": dto.nis_cleared,
    });
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.enrollment.set_placement",
        "admission_applications",
        Some(&res_id),
        Some(payload),
    )
    .await;
}

pub(in crate::modules::enrollments) async fn set_placement(
    state: &AdmissionState,
    application_id: Uuid,
    actor_id: Uuid,
    req: SetPlacementRequest,
) -> Result<PlacementDto, AppError> {
    let status = repo::find_placement_status(&state.pool, application_id)
        .await?
        .ok_or_else(|| AppError::not_found("Pendaftar tidak ditemukan"))?;
    if matches!(
        status,
        AdmissionStatus::Enrolling | AdmissionStatus::Enrolled
    ) {
        return Err(AppError::conflict(
            "ALREADY_ENROLLED",
            "Pendaftar sudah diproses menjadi santri",
        ));
    }
    let grades = state.reference_lookup.active_grades().await?;
    let grade = grades
        .into_iter()
        .find(|g| g.id == req.target_grade_id)
        .ok_or_else(|| AppError::bad_request("Tingkat kelas tidak ditemukan"))?;
    let outcome = repo::set_placement(
        &state.pool,
        application_id,
        req.admission_type,
        grade.id,
        grade.level,
    )
    .await?;
    let nis_cleared = map_placement_outcome(outcome)?;
    let dto = PlacementDto {
        application_id,
        admission_type: req.admission_type,
        target_grade_id: grade.id,
        target_grade_level: grade.level,
        nis_cleared,
    };
    audit_placement(state, actor_id, &dto).await;
    Ok(dto)
}
