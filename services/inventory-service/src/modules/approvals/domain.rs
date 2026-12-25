use platform_core::error::AppError;
use uuid::Uuid;

pub(crate) use super::dto::{
    APPROVE_ACTION_ID, ApprovalConsequenceDto, ApprovalConsequenceStatus, ApprovalConsequenceType,
    ApprovalDecision, ApprovalLogDto, ApprovalProcessAction, ApprovalProcessResultDto,
    ApprovalStepDto, ApprovalWorkflowDto, CreateWorkflowStepInput, PendingApprovalDto,
    PendingApprovalLoanDetailsDto, PendingApprovalLoanItemAssetDto, PendingApprovalLoanItemDto,
    PendingApprovalLoanItemUnitDto, PendingApprovalsQuery, REJECT_ACTION_ID, RoleUsageDto,
};

impl ApprovalConsequenceType {
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::FinalApproval => "FINAL_APPROVAL",
            Self::Rejection => "REJECTION",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "NONE" => Ok(Self::None),
            "FINAL_APPROVAL" => Ok(Self::FinalApproval),
            "REJECTION" => Ok(Self::Rejection),
            _ => Err(AppError::internal(format!(
                "invalid consequence type: {raw}"
            ))),
        }
    }
}

impl ApprovalConsequenceStatus {
    pub(crate) fn as_db(self) -> &'static str {
        match self {
            Self::NotRequired => "NOT_REQUIRED",
            Self::Pending => "PENDING",
            Self::Completed => "COMPLETED",
            Self::Failed => "FAILED",
        }
    }

    pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
        match raw {
            "NOT_REQUIRED" => Ok(Self::NotRequired),
            "PENDING" => Ok(Self::Pending),
            "COMPLETED" => Ok(Self::Completed),
            "FAILED" => Ok(Self::Failed),
            _ => Err(AppError::internal(format!(
                "invalid consequence status: {raw}"
            ))),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct NormalizedWorkflowStep {
    pub step_sequence: i32,
    pub approver_role_code: String,
    pub is_mandatory: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlannedOutcome {
    Reject,
    ApproveStep,
    ApproveFinal,
}

impl PlannedOutcome {
    pub(crate) fn process_action(self) -> ApprovalProcessAction {
        match self {
            Self::Reject => ApprovalProcessAction::Reject,
            Self::ApproveStep => ApprovalProcessAction::ApproveStep,
            Self::ApproveFinal => ApprovalProcessAction::ApproveFinal,
        }
    }

    pub(crate) fn action_id(self) -> Uuid {
        match self {
            Self::Reject => REJECT_ACTION_ID,
            Self::ApproveStep | Self::ApproveFinal => APPROVE_ACTION_ID,
        }
    }

    pub(crate) fn consequence_type(self) -> ApprovalConsequenceType {
        match self {
            Self::Reject => ApprovalConsequenceType::Rejection,
            Self::ApproveStep => ApprovalConsequenceType::None,
            Self::ApproveFinal => ApprovalConsequenceType::FinalApproval,
        }
    }

    pub(crate) fn consequence_status(self) -> ApprovalConsequenceStatus {
        match self {
            Self::ApproveStep => ApprovalConsequenceStatus::NotRequired,
            Self::Reject | Self::ApproveFinal => ApprovalConsequenceStatus::Completed,
        }
    }
}

fn normalize_step(step: &CreateWorkflowStepInput) -> Result<NormalizedWorkflowStep, AppError> {
    if step.step_sequence < 1 {
        return Err(AppError::bad_request("WORKFLOW_STEP_SEQUENCE_TOO_LOW"));
    }
    let role_code = step.approver_role_code.trim().to_uppercase();
    if role_code.is_empty() || role_code.chars().count() > 50 {
        return Err(AppError::bad_request("INVALID_APPROVER_ROLE"));
    }
    Ok(NormalizedWorkflowStep {
        step_sequence: step.step_sequence,
        approver_role_code: role_code,
        is_mandatory: step.is_mandatory,
    })
}

pub(crate) fn validate_workflow_steps(
    steps: &[CreateWorkflowStepInput],
) -> Result<Vec<NormalizedWorkflowStep>, AppError> {
    if steps.is_empty() {
        return Err(AppError::bad_request("WORKFLOW_STEPS_REQUIRED"));
    }
    let mut normalized = steps
        .iter()
        .map(normalize_step)
        .collect::<Result<Vec<_>, _>>()?;
    normalized.sort_by_key(|step| step.step_sequence);

    let mut seen_optional = false;
    for (idx, step) in normalized.iter().enumerate() {
        let expected =
            i32::try_from(idx + 1).map_err(|_| AppError::bad_request("TOO_MANY_WORKFLOW_STEPS"))?;
        if step.step_sequence != expected {
            return Err(AppError::bad_request("WORKFLOW_STEP_SEQUENCE_BROKEN"));
        }
        if idx == 0 && !step.is_mandatory {
            return Err(AppError::bad_request("FIRST_WORKFLOW_STEP_OPTIONAL"));
        }
        if !step.is_mandatory {
            seen_optional = true;
        } else if seen_optional {
            return Err(AppError::bad_request("MANDATORY_STEP_AFTER_OPTIONAL"));
        }
    }
    Ok(normalized)
}

pub(crate) fn plan_approval_outcome(
    decision: ApprovalDecision,
    forward_to_next: Option<bool>,
    next_step_mandatory: Option<bool>,
) -> Result<PlannedOutcome, AppError> {
    if decision == ApprovalDecision::Reject {
        return Ok(PlannedOutcome::Reject);
    }
    match (next_step_mandatory, forward_to_next) {
        (None, Some(true)) => Err(AppError::bad_request("NO_NEXT_APPROVER")),
        (Some(true), _) | (Some(false), Some(true)) => Ok(PlannedOutcome::ApproveStep),
        (None | Some(false), _) => Ok(PlannedOutcome::ApproveFinal),
    }
}

pub(crate) fn check_separation_of_duties(
    requester_id: Option<Uuid>,
    prior_approvers: &[Uuid],
    caller_id: Uuid,
) -> Result<(), AppError> {
    if requester_id == Some(caller_id) {
        return Err(AppError::forbidden("OWN_REQUEST_APPROVAL"));
    }
    if prior_approvers.contains(&caller_id) {
        return Err(AppError::forbidden("REPEATED_APPROVER"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use platform_core::error::AppError;
    use uuid::Uuid;

    use super::{
        APPROVE_ACTION_ID, ApprovalDecision, CreateWorkflowStepInput, NormalizedWorkflowStep,
        PlannedOutcome, REJECT_ACTION_ID, check_separation_of_duties, plan_approval_outcome,
        validate_workflow_steps,
    };

    fn step(seq: i32, role: &str, mandatory: bool) -> CreateWorkflowStepInput {
        CreateWorkflowStepInput {
            step_sequence: seq,
            approver_role_code: role.to_owned(),
            is_mandatory: mandatory,
        }
    }

    fn is_bad_request_code(err: &Result<impl std::fmt::Debug, AppError>, expected: &str) -> bool {
        matches!(
            err,
            Err(AppError::BadRequest(refusal)) if refusal.code == expected
        )
    }

    #[test]
    fn validate_workflow_steps_rejects_empty_gaps_duplicates_optional_first_and_mandatory_after_optional()
     {
        assert_eq!(
            APPROVE_ACTION_ID.to_string(),
            "00000000-0000-0000-0000-000000000001"
        );
        assert_eq!(
            REJECT_ACTION_ID.to_string(),
            "00000000-0000-0000-0000-000000000002"
        );

        let invalid_cases = [
            (vec![], "WORKFLOW_STEPS_REQUIRED"),
            (vec![step(0, "L1", true)], "WORKFLOW_STEP_SEQUENCE_TOO_LOW"),
            (vec![step(2, "L1", true)], "WORKFLOW_STEP_SEQUENCE_BROKEN"),
            (
                vec![step(1, "L1", true), step(3, "L2", true)],
                "WORKFLOW_STEP_SEQUENCE_BROKEN",
            ),
            (
                vec![step(1, "L1", true), step(1, "L2", true)],
                "WORKFLOW_STEP_SEQUENCE_BROKEN",
            ),
            (vec![step(1, "L1", false)], "FIRST_WORKFLOW_STEP_OPTIONAL"),
            (
                vec![
                    step(1, "L1", true),
                    step(2, "L2", false),
                    step(3, "L3", true),
                ],
                "MANDATORY_STEP_AFTER_OPTIONAL",
            ),
            (vec![step(1, "   ", true)], "INVALID_APPROVER_ROLE"),
            (
                vec![step(1, &"R".repeat(51), true)],
                "INVALID_APPROVER_ROLE",
            ),
        ];
        for (case, code) in &invalid_cases {
            let res = validate_workflow_steps(case);
            assert!(
                is_bad_request_code(&res, code),
                "expected {code} for {case:?}, got {res:?}"
            );
        }
    }

    #[test]
    fn validate_workflow_steps_sorts_the_steps_and_normalizes_the_roles() {
        let valid = validate_workflow_steps(&[
            step(2, " approver_l2 ", false),
            step(1, "  inventory_admin ", true),
        ]);
        assert_eq!(
            valid.ok(),
            Some(vec![
                NormalizedWorkflowStep {
                    step_sequence: 1,
                    approver_role_code: "INVENTORY_ADMIN".to_owned(),
                    is_mandatory: true,
                },
                NormalizedWorkflowStep {
                    step_sequence: 2,
                    approver_role_code: "APPROVER_L2".to_owned(),
                    is_mandatory: false,
                },
            ])
        );
    }

    #[test]
    fn plan_approval_outcome_covers_forward_final_reject_and_no_next_error() {
        assert_eq!(
            plan_approval_outcome(ApprovalDecision::Reject, None, None).ok(),
            Some(PlannedOutcome::Reject)
        );
        assert_eq!(
            plan_approval_outcome(ApprovalDecision::Reject, Some(true), Some(true)).ok(),
            Some(PlannedOutcome::Reject)
        );
        assert_eq!(
            plan_approval_outcome(ApprovalDecision::Approve, None, None).ok(),
            Some(PlannedOutcome::ApproveFinal)
        );
        assert_eq!(
            plan_approval_outcome(ApprovalDecision::Approve, Some(false), None).ok(),
            Some(PlannedOutcome::ApproveFinal)
        );
        let no_next = plan_approval_outcome(ApprovalDecision::Approve, Some(true), None);
        assert!(is_bad_request_code(&no_next, "NO_NEXT_APPROVER"));

        assert_eq!(
            plan_approval_outcome(ApprovalDecision::Approve, None, Some(true)).ok(),
            Some(PlannedOutcome::ApproveStep)
        );
        assert_eq!(
            plan_approval_outcome(ApprovalDecision::Approve, Some(false), Some(true)).ok(),
            Some(PlannedOutcome::ApproveStep)
        );
        assert_eq!(
            plan_approval_outcome(ApprovalDecision::Approve, Some(true), Some(true)).ok(),
            Some(PlannedOutcome::ApproveStep)
        );

        assert_eq!(
            plan_approval_outcome(ApprovalDecision::Approve, None, Some(false)).ok(),
            Some(PlannedOutcome::ApproveFinal)
        );
        assert_eq!(
            plan_approval_outcome(ApprovalDecision::Approve, Some(false), Some(false)).ok(),
            Some(PlannedOutcome::ApproveFinal)
        );
        assert_eq!(
            plan_approval_outcome(ApprovalDecision::Approve, Some(true), Some(false)).ok(),
            Some(PlannedOutcome::ApproveStep)
        );
    }

    #[test]
    fn separation_of_duties_blocks_self_approval_and_same_approver_second_step() {
        let requester = Uuid::new_v4();
        let approver_1 = Uuid::new_v4();
        let approver_2 = Uuid::new_v4();

        assert!(matches!(
            check_separation_of_duties(Some(requester), &[], requester),
            Err(AppError::Forbidden { .. })
        ));
        assert!(matches!(
            check_separation_of_duties(Some(requester), &[approver_1], approver_1),
            Err(AppError::Forbidden { .. })
        ));
        assert!(check_separation_of_duties(Some(requester), &[], approver_1).is_ok());
        assert!(check_separation_of_duties(Some(requester), &[approver_1], approver_2).is_ok());
        assert!(check_separation_of_duties(None, &[], approver_1).is_ok());
    }
}
