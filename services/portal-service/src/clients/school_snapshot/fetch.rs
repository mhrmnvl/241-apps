use platform_core::error::AppError;
use service_clients::academic::AcademicClient;
use service_clients::employee::{EmployeeClient, EmployeePublicSummary};
use service_clients::identity::IdentityClient;
use service_clients::student::StudentClient;
use uuid::Uuid;

use crate::clients::school_snapshot::models::{
    SchoolAcademicSnapshot, SchoolEmployeeSnapshot, SchoolIdentitySnapshot,
    SchoolLeadershipMemberDto, SchoolStudentSnapshot,
};
use platform_core::profiles::{NameProfile, ProfileLookup};

pub(super) enum SliceOutcome<T> {
    Disabled,
    Fresh(Option<T>),
    Degraded(Option<T>),
}

fn slice<T>(service: &str, answer: Result<Option<T>, AppError>) -> SliceOutcome<T> {
    match answer {
        Ok(value) => SliceOutcome::Fresh(value),
        Err(err) => {
            tracing::warn!(service, error = %err, "school snapshot slice failed; degrading");
            SliceOutcome::Degraded(None)
        }
    }
}

pub(super) async fn fetch_identity(
    client: Option<&IdentityClient>,
) -> SliceOutcome<SchoolIdentitySnapshot> {
    let Some(client) = client else {
        return SliceOutcome::Disabled;
    };
    slice("identity", client.school_profile().await)
}

pub(super) async fn fetch_academic(
    client: Option<&AcademicClient>,
) -> SliceOutcome<SchoolAcademicSnapshot> {
    let Some(client) = client else {
        return SliceOutcome::Disabled;
    };
    slice("academic", client.public_summary().await.map(Some))
}

pub(super) async fn fetch_student(
    client: Option<&StudentClient>,
) -> SliceOutcome<SchoolStudentSnapshot> {
    let Some(client) = client else {
        return SliceOutcome::Disabled;
    };
    slice("student", client.public_summary().await.map(Some))
}

pub(super) async fn fetch_employee(
    client: Option<&EmployeeClient>,
    profile_lookup: &dyn ProfileLookup<NameProfile>,
) -> SliceOutcome<SchoolEmployeeSnapshot> {
    let Some(client) = client else {
        return SliceOutcome::Disabled;
    };
    match client.public_summary().await {
        Ok(summary) => enrich_employee_leadership(summary, profile_lookup).await,
        Err(err) => slice("employee", Err(err)),
    }
}

async fn enrich_employee_leadership(
    raw: EmployeePublicSummary,
    profile_lookup: &dyn ProfileLookup<NameProfile>,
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
