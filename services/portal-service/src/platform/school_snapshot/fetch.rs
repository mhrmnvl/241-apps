use platform_core::error::AppError;
use service_clients::academic::AcademicClient;
use service_clients::hr::{EmployeePublicSummary, HrClient};
use service_clients::identity::IdentityClient;
use service_clients::student::StudentClient;
use uuid::Uuid;

use crate::platform::profile_lookup::ProfileLookupPort;
use crate::platform::school_snapshot::models::{
    SchoolAcademicSnapshot, SchoolHrSnapshot, SchoolIdentitySnapshot, SchoolLeadershipMemberDto,
    SchoolStudentSnapshot,
};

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

pub(super) async fn fetch_hr(
    client: Option<&HrClient>,
    profile_lookup: &dyn ProfileLookupPort,
) -> SliceOutcome<SchoolHrSnapshot> {
    let Some(client) = client else {
        return SliceOutcome::Disabled;
    };
    match client.public_summary().await {
        Ok(summary) => enrich_hr_leadership(summary, profile_lookup).await,
        Err(err) => slice("hr", Err(err)),
    }
}

async fn enrich_hr_leadership(
    raw: EmployeePublicSummary,
    profile_lookup: &dyn ProfileLookupPort,
) -> SliceOutcome<SchoolHrSnapshot> {
    if raw.leadership.is_empty() {
        return SliceOutcome::Fresh(Some(SchoolHrSnapshot {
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
            SliceOutcome::Fresh(Some(SchoolHrSnapshot {
                total_employees: raw.total_employees,
                teacher_count: raw.teacher_count,
                staff_count: raw.staff_count,
                leadership,
            }))
        }
        Err(err) => {
            tracing::warn!(error = %err, "hr leadership profile lookup failed; degrading");
            let leadership = raw
                .leadership
                .into_iter()
                .map(|m| SchoolLeadershipMemberDto {
                    user_id: m.user_id,
                    name: None,
                    position_name: m.position_name,
                })
                .collect();
            SliceOutcome::Degraded(Some(SchoolHrSnapshot {
                total_employees: raw.total_employees,
                teacher_count: raw.teacher_count,
                staff_count: raw.staff_count,
                leadership,
            }))
        }
    }
}
