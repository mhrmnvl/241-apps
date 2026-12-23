use std::collections::{HashMap, HashSet};

use platform_core::error::{AppError, Refusal};
use serde_json::json;
use uuid::Uuid;

use crate::modules::applications::{EnrollApplicantRequest, enroll_applicant};
use crate::modules::enrollments::domain::dto::{
    ProcessEnrollmentItemDto, ProcessEnrollmentOutcome, ProcessEnrollmentsDto,
    ProcessEnrollmentsRequest, ProcessNisnInput,
};
use crate::modules::enrollments::repo;
use crate::shared::audit::record_audit;
use crate::shared::enums::AdmissionStatus;
use crate::shared::http_utils::require_trimmed_non_empty;
use crate::shared::response::normalize_optional_note;
use crate::state::AdmissionState;

const MAX_BATCH_ENROLL: usize = 50;

fn parse_batch_ids(raw: &[Uuid]) -> Result<Vec<Uuid>, AppError> {
    if raw.is_empty() || raw.len() > MAX_BATCH_ENROLL {
        return Err(AppError::bad_request("INVALID_SELECTION_SIZE").with("max", MAX_BATCH_ENROLL));
    }
    let mut seen = HashSet::with_capacity(raw.len());
    let mut ids = Vec::with_capacity(raw.len());
    for id in raw {
        if seen.insert(*id) {
            ids.push(*id);
        }
    }
    Ok(ids)
}

fn parse_nisn_map(entries: Option<&[ProcessNisnInput]>) -> Result<HashMap<Uuid, String>, AppError> {
    let mut map = HashMap::new();
    for entry in entries.unwrap_or(&[]) {
        let clean = require_trimmed_non_empty(
            &entry.nisn,
            20, "nisn")?;
        map.insert(entry.application_id, clean);
    }
    Ok(map)
}

fn not_enrolled(
    application_id: Uuid,
    outcome: ProcessEnrollmentOutcome,
    refusal: Refusal,
) -> ProcessEnrollmentItemDto {
    ProcessEnrollmentItemDto {
        application_id,
        outcome,
        refusal: Some(refusal),
    }
}

fn skipped(application_id: Uuid, refusal: Refusal) -> ProcessEnrollmentItemDto {
    not_enrolled(application_id, ProcessEnrollmentOutcome::Skipped, refusal)
}

fn map_enroll_err(application_id: Uuid, err: AppError) -> ProcessEnrollmentItemDto {
    if let AppError::BadRequest(refusal) = err {
        return skipped(application_id, refusal);
    }
    tracing::error!(application_id = %application_id, error = %err, "enrollment failed");
    let refusal = match err {
        AppError::Conflict(refusal)
        | AppError::Forbidden(refusal)
        | AppError::NotFound(refusal)
        | AppError::ServiceUnavailable(refusal) => refusal,
        _ => Refusal::new("PROCESSING_FAILED"),
    };
    not_enrolled(application_id, ProcessEnrollmentOutcome::Failed, refusal)
}

struct EligibleProcessInput {
    nis: String,
    nisn: String,
    existing_nisn_missing: bool,
    grade_id: Uuid,
}

fn check_process_eligibility(
    application_id: Uuid,
    row: &repo::ProcessState,
    typed_nisn: Option<&str>,
) -> Result<EligibleProcessInput, ProcessEnrollmentItemDto> {
    if !matches!(
        row.status,
        AdmissionStatus::Accepted | AdmissionStatus::Enrolling
    ) {
        return Err(skipped(
            application_id,
            Refusal::new("APPLICANT_NOT_ACCEPTED"),
        ));
    }
    let Some(nis) = normalize_optional_note(row.nis.as_deref()) else {
        return Err(skipped(application_id, Refusal::new("NIS_NOT_COMPOSED")));
    };
    let Some(grade_id) = row.target_grade_id else {
        return Err(skipped(
            application_id,
            Refusal::new("FIELD_REQUIRED").with("field", "targetGrade"),
        ));
    };
    let existing_nisn = normalize_optional_note(row.nisn.as_deref());
    let Some(nisn) = existing_nisn
        .clone()
        .or_else(|| typed_nisn.map(str::to_owned))
    else {
        return Err(skipped(
            application_id,
            Refusal::new("FIELD_REQUIRED").with("field", "nisn"),
        ));
    };
    Ok(EligibleProcessInput {
        nis,
        nisn,
        existing_nisn_missing: existing_nisn.is_none(),
        grade_id,
    })
}

async fn process_one(
    state: &AdmissionState,
    application_id: Uuid,
    typed_nisn: Option<&str>,
    bearer: &str,
    actor_id: Uuid,
) -> ProcessEnrollmentItemDto {
    let row = match repo::find_process_state(&state.pool, application_id).await {
        Ok(Some(r)) => r,
        Ok(None) => return skipped(application_id, Refusal::new("APPLICANT_NOT_FOUND")),
        Err(err) => return map_enroll_err(application_id, err),
    };
    let ready = match check_process_eligibility(application_id, &row, typed_nisn) {
        Ok(r) => r,
        Err(skip_item) => return skip_item,
    };
    if ready.existing_nisn_missing
        && let Err(err) = repo::set_nisn(&state.pool, application_id, &ready.nisn).await
    {
        return map_enroll_err(application_id, err);
    }
    let req = EnrollApplicantRequest {
        nis: Some(ready.nis),
        nisn: Some(ready.nisn),
        grade_id: Some(ready.grade_id),
        classroom_id: None,
    };
    match enroll_applicant(state, application_id, req, bearer, actor_id).await {
        Ok(_) => ProcessEnrollmentItemDto {
            application_id,
            outcome: ProcessEnrollmentOutcome::Enrolled,
            refusal: None,
        },
        Err(err) => map_enroll_err(application_id, err),
    }
}

pub(in crate::modules::enrollments) async fn process_enrollments(
    state: &AdmissionState,
    actor_id: Uuid,
    bearer: &str,
    req: ProcessEnrollmentsRequest,
) -> Result<ProcessEnrollmentsDto, AppError> {
    let ids = parse_batch_ids(&req.application_ids)?;
    let nisn_map = parse_nisn_map(req.nisn.as_deref())?;
    let mut results = Vec::with_capacity(ids.len());
    for application_id in &ids {
        let item = process_one(
            state,
            *application_id,
            nisn_map.get(application_id).map(String::as_str),
            bearer,
            actor_id,
        )
        .await;
        results.push(item);
    }
    let actor = actor_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.enrollment.process",
        "admission_applications",
        None,
        Some(json!({ "count": ids.len() })),
    )
    .await;
    Ok(ProcessEnrollmentsDto { results })
}
