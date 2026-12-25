use platform_core::error::AppError;
use uuid::Uuid;

use crate::platform::academic_lookup::{AcademicLookupPort, SemesterSummary};
use crate::platform::employee_lookup::EmployeeLookupPort;
use crate::platform::profile_lookup::ProfileLookupPort;
use crate::shared::types::{PrintSchoolHeader, SignerDto, SignersDto};

pub const DEFAULT_PASSING_SCORE: i32 = 70;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HomeroomSemester {
    pub id: Uuid,
    pub is_even: bool,
}

fn blank_signer() -> SignerDto {
    SignerDto {
        name: None,
        number_label: "NIP".to_owned(),
        number: None,
    }
}

async fn resolve_signer_by_user(
    profiles: &dyn ProfileLookupPort,
    employee: &dyn EmployeeLookupPort,
    user_id: Uuid,
) -> SignerDto {
    let user_ids = [user_id];
    let Ok((profile_map, numbers)) = tokio::try_join!(
        profiles.find_by_user_ids(&user_ids),
        employee.find_numbers(user_id),
    ) else {
        tracing::warn!(%user_id, "report card signers: profile or employee lookup failed");
        return blank_signer();
    };
    let nip = numbers
        .nip
        .map(|val| val.trim().to_owned())
        .filter(|val| !val.is_empty());
    SignerDto {
        name: profile_map
            .get(&user_id)
            .map(|profile| profile.name.clone()),
        number_label: "NIP".to_owned(),
        number: nip,
    }
}

async fn resolve_principal_signer(
    profiles: &dyn ProfileLookupPort,
    employee: &dyn EmployeeLookupPort,
    principal_role_code: Option<&str>,
) -> SignerDto {
    let Some(role_code) = principal_role_code
        .map(str::trim)
        .filter(|code| !code.is_empty())
    else {
        return blank_signer();
    };
    let Ok(user_ids) = profiles.find_user_ids_by_role(role_code).await else {
        tracing::warn!("report card signers: principal role lookup failed");
        return blank_signer();
    };
    let Some(user_id) = user_ids.into_iter().next() else {
        return blank_signer();
    };
    resolve_signer_by_user(profiles, employee, user_id).await
}

async fn resolve_homeroom_signer(
    academic: &dyn AcademicLookupPort,
    profiles: &dyn ProfileLookupPort,
    employee: &dyn EmployeeLookupPort,
    classroom_id: Option<Uuid>,
    semester_id: Option<Uuid>,
) -> SignerDto {
    let (Some(cls_id), Some(sem_id)) = (classroom_id, semester_id) else {
        return blank_signer();
    };
    let Ok(supervisor) = academic.find_homeroom_supervisor(cls_id, sem_id).await else {
        tracing::warn!(classroom_id = %cls_id, semester_id = %sem_id, "report card signers: homeroom teacher lookup failed");
        return blank_signer();
    };
    let Some(supervisor) = supervisor else {
        return blank_signer();
    };
    resolve_signer_by_user(profiles, employee, supervisor.user_id).await
}

pub async fn resolve_signers(
    academic: &dyn AcademicLookupPort,
    profiles: &dyn ProfileLookupPort,
    employee: &dyn EmployeeLookupPort,
    principal_role_code: Option<&str>,
    classroom_id: Option<Uuid>,
    semester_id: Option<Uuid>,
) -> SignersDto {
    let (principal, homeroom) = tokio::join!(
        resolve_principal_signer(profiles, employee, principal_role_code),
        resolve_homeroom_signer(academic, profiles, employee, classroom_id, semester_id),
    );
    SignersDto {
        principal,
        homeroom,
    }
}

pub async fn resolve_homeroom_semester(
    academic: &dyn AcademicLookupPort,
    semester_id: Option<Uuid>,
) -> Result<HomeroomSemester, AppError> {
    let semester = match semester_id {
        Some(id) => academic.find_semester(id).await?,
        None => academic
            .find_active_semester()
            .await?
            .map(|active| SemesterSummary {
                id: active.id,
                type_name: active.type_name,
                academic_year_name: active.academic_year_name,
            }),
    };
    let Some(semester) = semester else {
        return Err(AppError::not_found("NO_ACTIVE_SEMESTER"));
    };
    let is_even = semester
        .type_name
        .as_deref()
        .is_some_and(|name| name.to_ascii_lowercase().contains("genap"));
    Ok(HomeroomSemester {
        id: semester.id,
        is_even,
    })
}

pub async fn resolve_default_passing_score(
    academic: &dyn AcademicLookupPort,
) -> Result<i32, AppError> {
    let setting = academic.find_setting().await?;
    Ok(setting
        .and_then(|summary| summary.default_passing_score)
        .unwrap_or(DEFAULT_PASSING_SCORE))
}

pub async fn resolve_print_school_header(
    academic: &dyn AcademicLookupPort,
) -> Result<PrintSchoolHeader, AppError> {
    let setting = academic.find_setting().await?;
    let name = setting
        .as_ref()
        .and_then(|summary| summary.school_name.clone());
    let address_lines = setting
        .and_then(|summary| summary.school_address)
        .map_or_default(|raw| {
            raw.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(str::to_owned)
                .collect()
        });
    Ok(PrintSchoolHeader {
        name,
        address_lines,
    })
}
