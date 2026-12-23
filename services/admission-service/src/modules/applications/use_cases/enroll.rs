use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::detail_enrich::load_admin_detail;
use crate::modules::applicant::{ApplicationDetailDto, find_application_detail_by_id};
use crate::modules::applications::domain::dto::{
    EnrollApplicantRequest, EnrolledApplicationDto, EnrolledStudentSummaryDto,
};
use crate::modules::applications::domain::enroll_rules::build_enroll_payload;
use crate::modules::applications::repo::enroll_commands::{begin_enroll_tx, mark_enrolled};
use crate::modules::notifications;
use crate::shared::audit::record_audit;
use crate::shared::enums::{AdmissionNotificationType, AdmissionStatus, assert_transition};
use crate::state::AdmissionState;

struct ResolvedEnrollFields {
    nis: String,
    nisn: String,
    grade_id: Uuid,
    requested_nis: Option<String>,
}

fn resolve_enroll_fields(
    app: &ApplicationDetailDto,
    req: &EnrollApplicantRequest,
) -> Result<ResolvedEnrollFields, AppError> {
    let req_nis = req.nis.as_deref().map(str::trim).filter(|s| !s.is_empty());
    if req_nis.is_some_and(|s| s.chars().count() > 20) {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "nis")
            .with("max", 20));
    }
    let fallback_nis = app.nis.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let nis = req_nis
        .or(fallback_nis)
        .map(str::to_owned)
        .ok_or_else(|| AppError::bad_request("NIS_NOT_COMPOSED"))?;

    let req_nisn = req.nisn.as_deref().map(str::trim).filter(|s| !s.is_empty());
    if req_nisn.is_some_and(|s| s.chars().count() > 20) {
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", "nisn")
            .with("max", 20));
    }
    let fallback_nisn = app.nisn.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let nisn = req_nisn
        .or(fallback_nisn)
        .map(str::to_owned)
        .ok_or_else(|| AppError::bad_request("FIELD_REQUIRED").with("field", "nisn"))?;

    let grade_id = req
        .grade_id
        .or(app.target_grade_id)
        .ok_or_else(|| AppError::bad_request("FIELD_REQUIRED").with("field", "targetGrade"))?;

    Ok(ResolvedEnrollFields {
        nis,
        nisn,
        grade_id,
        requested_nis: req_nis.map(str::to_owned),
    })
}

async fn notify_and_audit_enroll(
    state: &AdmissionState,
    app_id: Uuid,
    actor_id: Uuid,
    student_id: Uuid,
    nis: &str,
) {
    notifications::notify_best_effort(
        &state.pool,
        app_id,
        AdmissionNotificationType::StatusChange,
        "Selamat bergabung sebagai santri",
        &format!(
            "Anda telah resmi terdaftar sebagai santri dengan NIS {nis}. Akun ini kini dapat digunakan untuk mengakses aplikasi akademik."
        ),
    )
    .await;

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
            .ok_or_else(|| AppError::not_found("APPLICANT_NOT_FOUND"))?;
    assert_transition(app.status, AdmissionStatus::Enrolling)?;

    let resolved = resolve_enroll_fields(&app, &req)?;
    let mut payload = build_enroll_payload(
        &app,
        &resolved.nis,
        &resolved.nisn,
        resolved.grade_id,
        req.classroom_id,
    )?;
    payload.nis = begin_enroll_tx(&state.pool, app.id, resolved.requested_nis.as_deref()).await?;

    let enrolled = state
        .student_enrollment
        .enroll(&payload, bearer_token)
        .await?;
    mark_enrolled(&state.pool, app.id, enrolled.student_id).await?;
    notify_and_audit_enroll(state, app.id, actor_id, enrolled.student_id, &payload.nis).await;

    let updated = load_admin_detail(state, app.id)
        .await?
        .ok_or_else(|| AppError::not_found("APPLICANT_NOT_FOUND"))?;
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
