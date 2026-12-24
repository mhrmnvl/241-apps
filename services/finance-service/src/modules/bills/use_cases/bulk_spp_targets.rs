use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::bills::dto::BulkSppRequest;
use crate::modules::fee_configs::{FeeTypeRow, find_fee_type_by_id};
use crate::platform::student_lookup::{
    EnrollmentSearchQuery, StudentLookupRef, StudentSearchQuery, StudentStatusFilter,
};
use crate::shared::enums::BillingCycle;
use crate::shared::money::assert_positive_rupiah;
use crate::state::FinanceState;

pub(super) async fn load_and_validate_spp_fee_type(
    state: &FinanceState,
    fee_type_id: Uuid,
) -> Result<FeeTypeRow, AppError> {
    let fee_type = find_fee_type_by_id(&state.pool, fee_type_id)
        .await?
        .ok_or_else(|| AppError::not_found("FEE_TYPE_NOT_FOUND"))?;
    if !fee_type.is_active {
        return Err(AppError::bad_request("FEE_TYPE_INACTIVE").with("feeTypeCode", &fee_type.code));
    }
    if fee_type.billing_cycle != BillingCycle::Monthly {
        return Err(AppError::bad_request("BULK_SPP_NEEDS_MONTHLY_FEE"));
    }
    assert_positive_rupiah(fee_type.default_amount, "defaultAmount")?;
    Ok(fee_type)
}

pub(super) struct TargetStudent {
    pub student_id: Uuid,
    pub user_id: Uuid,
    pub nis: String,
    pub full_name: String,
}

impl From<StudentLookupRef> for TargetStudent {
    fn from(student: StudentLookupRef) -> Self {
        let name = student.full_name.as_deref().map_or("", str::trim);
        let full_name = if name.is_empty() { &student.nis } else { name }.to_owned();
        Self {
            student_id: student.id,
            user_id: student.user_id,
            nis: student.nis,
            full_name,
        }
    }
}

pub(super) async fn resolve_targets(
    state: &FinanceState,
    req: &BulkSppRequest,
) -> Result<Vec<TargetStudent>, AppError> {
    let explicit: Option<HashSet<Uuid>> = req
        .user_ids
        .as_ref()
        .map(|ids| ids.iter().copied().collect());
    if let (Some(classroom_id), Some(semester_id)) = (req.classroom_id, req.semester_id) {
        return resolve_from_enrollments(state, classroom_id, semester_id, explicit.as_ref()).await;
    }
    if req.classroom_id.is_some() || req.grade_id.is_some() || explicit.is_none() {
        return resolve_from_student_search(
            state,
            req.grade_id,
            req.classroom_id,
            explicit.as_ref(),
        )
        .await;
    }
    resolve_from_explicit_user_ids(state, req.user_ids.as_deref().unwrap_or_default()).await
}

async fn resolve_from_enrollments(
    state: &FinanceState,
    classroom_id: Uuid,
    semester_id: Uuid,
    explicit: Option<&HashSet<Uuid>>,
) -> Result<Vec<TargetStudent>, AppError> {
    let enrollments = state
        .student_lookup
        .search_enrollments(&EnrollmentSearchQuery {
            student_id: None,
            classroom_id: Some(classroom_id),
            semester_id: Some(semester_id),
            limit: Some(2000),
        })
        .await?;
    let mut seen = HashSet::new();
    let mut targets = Vec::new();
    for enr in enrollments {
        let Some(user_id) = enr.student_user_id else {
            continue;
        };
        if enr.status.as_deref().is_some_and(|s| s != "ACTIVE") {
            continue;
        }
        if explicit.is_some_and(|set| !set.contains(&user_id)) || !seen.insert(user_id) {
            continue;
        }
        let nis = enr.student_nis.unwrap_or_default();
        let full_name = enr
            .student_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map_or_else(
                || {
                    if nis.is_empty() {
                        enr.student_id.to_string()
                    } else {
                        nis.clone()
                    }
                },
                str::to_owned,
            );
        targets.push(TargetStudent {
            student_id: enr.student_id,
            user_id,
            nis,
            full_name,
        });
    }
    Ok(targets)
}

async fn resolve_from_student_search(
    state: &FinanceState,
    grade_id: Option<Uuid>,
    classroom_id: Option<Uuid>,
    explicit: Option<&HashSet<Uuid>>,
) -> Result<Vec<TargetStudent>, AppError> {
    let students = state
        .student_lookup
        .search_students(&StudentSearchQuery {
            search: None,
            status: Some(StudentStatusFilter::Active),
            grade_id,
            classroom_id,
        })
        .await?;
    let mut seen = HashSet::new();
    let mut targets = Vec::new();
    for student in students {
        if explicit.is_some_and(|set| !set.contains(&student.user_id))
            || !seen.insert(student.user_id)
        {
            continue;
        }
        targets.push(student.into());
    }
    Ok(targets)
}

async fn resolve_from_explicit_user_ids(
    state: &FinanceState,
    raw_user_ids: &[Uuid],
) -> Result<Vec<TargetStudent>, AppError> {
    let mut seen = HashSet::new();
    let unique_user_ids: Vec<Uuid> = raw_user_ids
        .iter()
        .copied()
        .filter(|id| seen.insert(*id))
        .collect();
    let students = state
        .student_lookup
        .find_by_user_ids(&unique_user_ids)
        .await?;
    let mut by_user: HashMap<Uuid, _> = students.into_iter().map(|s| (s.user_id, s)).collect();
    unique_user_ids
        .into_iter()
        .map(|user_id| {
            by_user
                .remove(&user_id)
                .map(TargetStudent::from)
                .ok_or_else(|| AppError::not_found("STUDENT_NOT_FOUND").with("userId", user_id))
        })
        .collect()
}
