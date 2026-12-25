use std::collections::HashSet;

use platform_core::error::AppError;
use uuid::Uuid;

use super::super::dtos_push::{RdmLastPushDto, RdmPushStatus, RdmPushStatusRowDto, RdmRowStatus};
use super::super::repo::{account_repo, push_repo};
use super::push_rdm_helpers::list_rdm_targets;
use crate::shared::grading_query::find_latest_submissions;
use crate::state::AssessmentState;

fn map_status_row(
    target: crate::platform::academic_lookup::TeachingAssignmentDetail,
    snapshots: &std::collections::HashMap<
        Uuid,
        crate::shared::submission_rows::ScoreSubmissionRecord,
    >,
    last_pushes: &std::collections::HashMap<Uuid, push_repo::RdmPushRecord>,
    profiles: &std::collections::HashMap<Uuid, crate::platform::profile_lookup::ProfileSummary>,
    verified: &HashSet<Uuid>,
) -> RdmPushStatusRowDto {
    let last_push = last_pushes.get(&target.id).map(|rec| RdmLastPushDto {
        status: rec.status,
        step: rec.step,
        refusal: rec.refusal.clone(),
        batch_id: rec.batch_id,
        created_at: rec.created_at,
    });
    let teacher_name = target
        .employee_user_id
        .and_then(|uid| profiles.get(&uid))
        .map(|p| p.name.clone());
    let account_verified = target
        .employee_user_id
        .is_some_and(|uid| verified.contains(&uid));
    let has_snapshot = snapshots.contains_key(&target.id);
    let status = match last_push.as_ref().map(|push| push.status) {
        Some(RdmPushStatus::Success) => RdmRowStatus::Success,
        Some(RdmPushStatus::Failed) => RdmRowStatus::Failed,
        Some(RdmPushStatus::Skipped) => RdmRowStatus::Skipped,
        None if account_verified && has_snapshot => RdmRowStatus::Ready,
        None => RdmRowStatus::NotReady,
    };
    RdmPushStatusRowDto {
        teaching_assignment_id: target.id,
        class_name: target.classroom_name.unwrap_or(target.classroom_code),
        subject_name: target.subject_name,
        teacher_name,
        account_verified,
        has_snapshot,
        status,
        last_push,
    }
}

pub async fn list_status(
    state: &AssessmentState,
    semester_id: Uuid,
) -> Result<Vec<RdmPushStatusRowDto>, AppError> {
    let targets = list_rdm_targets(state, semester_id).await?;
    if targets.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Uuid> = targets.iter().map(|t| t.id).collect();
    let mut seen_users = HashSet::new();
    let user_ids: Vec<Uuid> = targets
        .iter()
        .filter_map(|t| t.employee_user_id)
        .filter(|id| seen_users.insert(*id))
        .collect();
    let (snapshots, last_pushes, profiles, accounts) = tokio::try_join!(
        find_latest_submissions(&state.pool, &ids),
        push_repo::latest_pushes_for(&state.pool, &ids),
        state.profiles.find_by_user_ids(&user_ids),
        account_repo::find_accounts_by_users(&state.pool, &user_ids),
    )?;
    let verified: HashSet<Uuid> = accounts
        .into_iter()
        .filter(|(_, acc)| acc.verified_at.is_some())
        .map(|(uid, _)| uid)
        .collect();
    Ok(targets
        .into_iter()
        .map(|target| map_status_row(target, &snapshots, &last_pushes, &profiles, &verified))
        .collect())
}
