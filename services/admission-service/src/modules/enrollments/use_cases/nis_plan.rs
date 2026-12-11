use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::enrollments::domain::nis_policy::{
    NisCandidate, NisPlan, plan_nis, school_year_code,
};
use crate::modules::enrollments::repo::{self, NisCandidateRow};
use crate::platform::reference_lookup::NamedRef;
use crate::state::AdmissionState;

pub(super) struct BuiltNisPlan {
    pub year: NamedRef,
    pub candidates: Vec<NisCandidateRow>,
    pub locked: bool,
    pub plan: NisPlan,
}

pub(super) async fn fetch_year_and_code(
    state: &AdmissionState,
    academic_year_id: Uuid,
) -> Result<(NamedRef, String), AppError> {
    let years = state
        .reference_lookup
        .list_academic_years(&[academic_year_id])
        .await?;
    let year = years
        .into_iter()
        .next()
        .ok_or_else(|| AppError::bad_request("Tahun ajaran tidak ditemukan"))?;
    let code = school_year_code(&year.name)?;
    Ok((year, code))
}

pub(super) fn plan_from_rows(
    candidates: &[NisCandidateRow],
    year_code: &str,
    locked: bool,
) -> Result<NisPlan, AppError> {
    let policy_candidates: Vec<NisCandidate> = candidates
        .iter()
        .map(|r| NisCandidate {
            application_id: r.application_id,
            full_name: r.full_name.clone(),
            registration_number: r.registration_number.clone(),
            grade_level: r.grade_level,
            current_nis: r.current_nis.clone(),
        })
        .collect();
    plan_nis(&policy_candidates, year_code, locked)
}

pub(super) async fn build_nis_plan(
    state: &AdmissionState,
    academic_year_id: Uuid,
) -> Result<BuiltNisPlan, AppError> {
    let (year, year_code) = fetch_year_and_code(state, academic_year_id).await?;
    let (candidates, locked) = tokio::try_join!(
        repo::find_nis_candidates(&state.pool, academic_year_id),
        repo::is_nis_locked(&state.pool, academic_year_id),
    )?;
    let plan = plan_from_rows(&candidates, &year_code, locked)?;
    Ok(BuiltNisPlan {
        year,
        candidates,
        locked,
        plan,
    })
}
