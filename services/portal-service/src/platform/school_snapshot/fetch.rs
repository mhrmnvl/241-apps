use platform_core::service_client::ServiceClient;
use serde::Deserialize;
use uuid::Uuid;

use crate::platform::profile_lookup::ProfileLookupPort;
use crate::platform::school_snapshot::models::{
    SchoolAcademicSnapshot, SchoolEmployeeSnapshot, SchoolIdentitySnapshot,
    SchoolLeadershipMemberDto, SchoolStudentSnapshot,
};

pub(super) enum SliceOutcome<T> {
    Disabled,
    Fresh(Option<T>),
    Degraded(Option<T>),
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawEmployeeLeadership {
    user_id: Uuid,
    position_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawEmployeeSummary {
    total_employees: i64,
    teacher_count: i64,
    staff_count: i64,
    leadership: Vec<RawEmployeeLeadership>,
}

pub(super) async fn fetch_identity(
    client: &ServiceClient,
    identity_url: &str,
) -> SliceOutcome<SchoolIdentitySnapshot> {
    if identity_url.is_empty() {
        return SliceOutcome::Disabled;
    }
    match client
        .get_data::<Option<SchoolIdentitySnapshot>>(identity_url, "/school-units/profile")
        .await
    {
        Ok(profile) => SliceOutcome::Fresh(profile),
        Err(err) => {
            tracing::warn!(error = %err, "identity school profile snapshot failed; degrading");
            SliceOutcome::Degraded(None)
        }
    }
}

pub(super) async fn fetch_academic(
    client: &ServiceClient,
    academic_url: Option<&str>,
) -> SliceOutcome<SchoolAcademicSnapshot> {
    let Some(base_url) = academic_url else {
        return SliceOutcome::Disabled;
    };
    match client
        .get_data::<SchoolAcademicSnapshot>(base_url, "/academic-public/summary")
        .await
    {
        Ok(summary) => SliceOutcome::Fresh(Some(summary)),
        Err(err) => {
            tracing::warn!(error = %err, "academic public summary snapshot failed; degrading");
            SliceOutcome::Degraded(None)
        }
    }
}

pub(super) async fn fetch_student(
    client: &ServiceClient,
    student_url: Option<&str>,
) -> SliceOutcome<SchoolStudentSnapshot> {
    let Some(base_url) = student_url else {
        return SliceOutcome::Disabled;
    };
    match client
        .get_data::<SchoolStudentSnapshot>(base_url, "/students/public-summary")
        .await
    {
        Ok(summary) => SliceOutcome::Fresh(Some(summary)),
        Err(err) => {
            tracing::warn!(error = %err, "student public summary snapshot failed; degrading");
            SliceOutcome::Degraded(None)
        }
    }
}

pub(super) async fn fetch_employee(
    client: &ServiceClient,
    employee_url: Option<&str>,
    profile_lookup: &dyn ProfileLookupPort,
) -> SliceOutcome<SchoolEmployeeSnapshot> {
    let Some(base_url) = employee_url else {
        return SliceOutcome::Disabled;
    };
    let raw = match client
        .get_data::<RawEmployeeSummary>(base_url, "/employees/public-summary")
        .await
    {
        Ok(summary) => summary,
        Err(err) => {
            tracing::warn!(error = %err, "employee public summary snapshot failed; degrading");
            return SliceOutcome::Degraded(None);
        }
    };
    enrich_employee_leadership(raw, profile_lookup).await
}

async fn enrich_employee_leadership(
    raw: RawEmployeeSummary,
    profile_lookup: &dyn ProfileLookupPort,
) -> SliceOutcome<SchoolEmployeeSnapshot> {
    if raw.leadership.is_empty() {
        return SliceOutcome::Fresh(Some(SchoolEmployeeSnapshot {
            total_employees: raw.total_employees,
            teacher_count: raw.teacher_count,
            staff_count: raw.staff_count,
            leadership: Vec::new(),
        }));
    }
    let user_ids: Vec<Uuid> = raw.leadership.iter().map(|m| m.user_id).collect();
    match profile_lookup.find_by_user_ids(&user_ids).await {
        Ok(profiles) => {
            let leadership = raw
                .leadership
                .into_iter()
                .map(|m| SchoolLeadershipMemberDto {
                    user_id: m.user_id,
                    name: profiles.get(&m.user_id).map(|p| p.name.clone()),
                    position_name: m.position_name,
                })
                .collect();
            SliceOutcome::Fresh(Some(SchoolEmployeeSnapshot {
                total_employees: raw.total_employees,
                teacher_count: raw.teacher_count,
                staff_count: raw.staff_count,
                leadership,
            }))
        }
        Err(err) => {
            tracing::warn!(error = %err, "employee leadership profile lookup failed; degrading");
            let leadership = raw
                .leadership
                .into_iter()
                .map(|m| SchoolLeadershipMemberDto {
                    user_id: m.user_id,
                    name: None,
                    position_name: m.position_name,
                })
                .collect();
            SliceOutcome::Degraded(Some(SchoolEmployeeSnapshot {
                total_employees: raw.total_employees,
                teacher_count: raw.teacher_count,
                staff_count: raw.staff_count,
                leadership,
            }))
        }
    }
}
