use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::detail_enrich::load_admin_detail;
use crate::modules::applicant::{ApplicationDetailDto, find_application_detail_by_id};
use crate::modules::applications::domain::dto::{
    EnrollApplicantRequest, EnrolledApplicationDto, EnrolledStudentSummaryDto,
};
use crate::modules::applications::domain::enroll_rules::build_enroll_payload;
use crate::modules::applications::repo::decision_commands::{
    mark_enrolled, set_enrolling, set_nis,
};
use crate::modules::notifications;
use crate::shared::audit::record_audit;
use crate::shared::enums::{AdmissionNotificationType, AdmissionStatus, assert_transition};
use crate::state::AdmissionState;

fn resolve_enroll_fields(
    app: &ApplicationDetailDto,
    req: &EnrollApplicantRequest,
) -> Result<(String, String, Uuid, bool), AppError> {
    let req_nis = req.nis.as_deref().map(str::trim).filter(|s| !s.is_empty());
    if req_nis.is_some_and(|s| s.chars().count() > 20) {
        return Err(AppError::bad_request("NIS maksimal 20 karakter"));
    }
    let nis = req_nis
        .or_else(|| app.nis.as_deref().filter(|s| !s.trim().is_empty()))
        .map(str::to_owned)
        .ok_or_else(|| AppError::bad_request("NIS belum disusun"))?;

    let req_nisn = req.nisn.as_deref().map(str::trim).filter(|s| !s.is_empty());
    if req_nisn.is_some_and(|s| s.chars().count() > 20) {
        return Err(AppError::bad_request("NISN maksimal 20 karakter"));
    }
    let nisn = req_nisn
        .or_else(|| app.nisn.as_deref().filter(|s| !s.trim().is_empty()))
        .map(str::to_owned)
        .ok_or_else(|| AppError::bad_request("NISN belum diisi"))?;

    let grade_id = req
        .grade_id
        .or(app.target_grade_id)
        .ok_or_else(|| AppError::bad_request("Tingkat kelas tujuan belum diisi"))?;

    let should_save_nis = req_nis.is_some() && req_nis != app.nis.as_deref();
    Ok((nis, nisn, grade_id, should_save_nis))
}

async fn notify_and_audit_enroll(
    state: &AdmissionState,
    app_id: Uuid,
    actor_id: Uuid,
    student_id: Uuid,
    nis: &str,
) -> Result<(), AppError> {
    notifications::notify(
        &state.pool,
        app_id,
        AdmissionNotificationType::StatusChange,
        "Selamat bergabung sebagai santri",
        &format!(
            "Anda telah resmi terdaftar sebagai santri dengan NIS {nis}. Akun ini kini dapat digunakan untuk mengakses aplikasi akademik."
        ),
    )
    .await?;

    let actor = actor_id.to_string();
    let res_id = app_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.application.enroll",
        "admission_applications",
        Some(&res_id),
        Some(json!({ "studentId": student_id, "nis": nis })),
    )
    .await;
    Ok(())
}

pub async fn enroll_applicant(
    state: &AdmissionState,
    application_id: Uuid,
    req: EnrollApplicantRequest,
    bearer_token: &str,
    actor_id: Uuid,
) -> Result<EnrolledApplicationDto, AppError> {
    let app =
        find_application_detail_by_id(&state.pool, state.reference_lookup.as_ref(), application_id)
            .await?
            .ok_or_else(|| AppError::not_found("Pendaftar tidak ditemukan"))?;
    assert_transition(app.status, AdmissionStatus::Enrolling)?;

    let (nis, nisn, grade_id, should_save_nis) = resolve_enroll_fields(&app, &req)?;
    let payload = build_enroll_payload(&app, &nis, &nisn, grade_id, req.classroom_id)?;
    if should_save_nis {
        set_nis(&state.pool, app.id, &nis).await?;
    }
    if app.status == AdmissionStatus::Accepted {
        set_enrolling(&state.pool, app.id).await?;
    }

    let enrolled = state
        .student_enrollment
        .enroll(&payload, bearer_token)
        .await?;
    mark_enrolled(&state.pool, app.id, enrolled.student_id).await?;
    notify_and_audit_enroll(state, app.id, actor_id, enrolled.student_id, &nis).await?;

    let updated = load_admin_detail(state, app.id)
        .await?
        .ok_or_else(|| AppError::not_found("Pendaftar tidak ditemukan"))?;
    Ok(EnrolledApplicationDto {
        application: updated,
        student: EnrolledStudentSummaryDto {
            id: enrolled.student_id,
            parents_linked: enrolled.parents_linked,
            enrollment_created: enrolled.enrollment_created,
            already_enrolled: enrolled.already_enrolled,
        },
    })
}
