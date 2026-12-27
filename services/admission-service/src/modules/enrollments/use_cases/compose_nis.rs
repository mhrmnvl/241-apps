use std::collections::{HashMap, HashSet};

use serde_json::json;
use service_kit::error::{AppError, Refusal};
use uuid::Uuid;

use super::nis_plan::{fetch_year_and_code, plan_from_rows};
use crate::clients::student_enrollment::{StudentEnrollmentPort, StudentNis};
use crate::modules::enrollments::domain::dto_nis::{
    ComposeNisRequest, NisComposeDto, NisFailureDto,
};
use crate::modules::enrollments::domain::nis_policy::NisPlan;
use crate::modules::enrollments::repo::{self, ComposedNisTxResult, NisCandidateRow};
use crate::shared::enums::AdmissionStatus;
use crate::state::AdmissionState;
use service_kit::audit_log::audit;

struct SyncTarget {
    application_id: Uuid,
    student_id: Uuid,
    nis: String,
}

fn collect_sync_targets(
    result: &ComposedNisTxResult,
    changed_ids: &HashSet<Uuid>,
    sync_students: bool,
) -> Vec<SyncTarget> {
    let assigned: HashMap<Uuid, &str> = result
        .plan
        .assignments
        .iter()
        .map(|a| (a.application_id, a.nis.as_str()))
        .collect();
    result
        .candidates
        .iter()
        .filter_map(|row| {
            let nis = assigned
                .get(&row.application_id)
                .copied()
                .or(row.current_nis.as_deref())?;
            let student_id = row.student_id?;
            if row.status == AdmissionStatus::Enrolled
                && (sync_students || changed_ids.contains(&row.application_id))
            {
                Some(SyncTarget {
                    application_id: row.application_id,
                    student_id,
                    nis: nis.to_owned(),
                })
            } else {
                None
            }
        })
        .collect()
}

async fn sync_student_nis(
    students: &dyn StudentEnrollmentPort,
    targets: &[SyncTarget],
    bearer: &str,
) -> Vec<NisFailureDto> {
    if targets.is_empty() {
        return Vec::new();
    }
    let entries: Vec<StudentNis> = targets
        .iter()
        .map(|target| StudentNis {
            student_id: target.student_id,
            nis: target.nis.clone(),
        })
        .collect();
    let saved: HashSet<Uuid> = match students.save_nis(&entries, bearer).await {
        Ok(ids) => ids.into_iter().collect(),
        Err(err) => {
            tracing::error!(students = entries.len(), error = %err, "saving NIS failed");
            HashSet::new()
        }
    };
    targets
        .iter()
        .filter(|target| !saved.contains(&target.student_id))
        .map(|target| NisFailureDto {
            application_id: target.application_id,
            refusal: Refusal::new("STUDENT_NIS_NOT_UPDATED"),
        })
        .collect()
}

fn collect_write_changes(
    candidates: &[NisCandidateRow],
    plan: &NisPlan,
    expected_changes: i64,
) -> Result<Vec<(Uuid, String)>, AppError> {
    if plan.changes != expected_changes {
        return Err(AppError::conflict("NIS_PLAN_CHANGED"));
    }
    let by_id: HashMap<Uuid, AdmissionStatus> = candidates
        .iter()
        .map(|c| (c.application_id, c.status))
        .collect();
    let held_changes = plan.assignments.iter().any(|a| {
        a.previous.as_deref().is_some_and(|p| p != a.nis)
            && by_id.get(&a.application_id) == Some(&AdmissionStatus::Enrolling)
    });
    if held_changes {
        return Err(AppError::conflict("ENROLLING_NIS_CHANGED"));
    }
    Ok(plan
        .assignments
        .iter()
        .filter(|a| a.previous.as_deref() != Some(a.nis.as_str()))
        .map(|a| (a.application_id, a.nis.clone()))
        .collect())
}

pub(in crate::modules::enrollments) async fn compose_nis(
    state: &AdmissionState,
    actor_id: Uuid,
    bearer: &str,
    req: ComposeNisRequest,
) -> Result<NisComposeDto, AppError> {
    if req.expected_changes < 0 {
        return Err(AppError::bad_request("INVALID_REQUEST").with("field", "expectedChanges"));
    }
    let (_, year_code) = fetch_year_and_code(state, req.academic_year_id).await?;
    let tx_result = repo::execute_nis_compose_tx(&state.pool, req.academic_year_id, |c, locked| {
        let plan = plan_from_rows(c, &year_code, locked)?;
        let changes = collect_write_changes(c, &plan, req.expected_changes)?;
        Ok((plan, changes))
    })
    .await?;

    let changed_ids: HashSet<Uuid> = tx_result.changes.iter().map(|(id, _)| *id).collect();
    let targets =
        collect_sync_targets(&tx_result, &changed_ids, req.sync_students.unwrap_or(false));
    let failed = sync_student_nis(state.student_enrollment.as_ref(), &targets, bearer).await;
    let written = i64::try_from(tx_result.changes.len()).unwrap_or(0);
    let actor = actor_id.to_string();
    let ay_str = req.academic_year_id.to_string();
    audit(
        state.audit_log.as_ref(),
        Some(actor),
        "admission-enrollments.compose-nis",
        Some(ay_str),
        Some(json!({
            "written": written,
            "created": tx_result.plan.created,
            "changed": tx_result.plan.changes,
            "failedCount": failed.len()
        })),
    )
    .await;
    Ok(NisComposeDto {
        academic_year_id: req.academic_year_id,
        written,
        created: tx_result.plan.created,
        changed: tx_result.plan.changes,
        failed,
    })
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use async_trait::async_trait;

    use super::*;
    use crate::clients::student_enrollment::{EnrollStudentPayload, EnrollStudentResult};

    struct StubStudents {
        lists: Mutex<Vec<Vec<StudentNis>>>,
        answer: Option<Vec<Uuid>>,
    }

    impl StubStudents {
        fn answering(answer: Option<Vec<Uuid>>) -> Self {
            Self {
                lists: Mutex::new(Vec::new()),
                answer,
            }
        }

        fn sent(&self) -> Vec<Vec<StudentNis>> {
            self.lists.lock().map_or_default(|lists| lists.clone())
        }
    }

    #[async_trait]
    impl StudentEnrollmentPort for StubStudents {
        async fn enroll(
            &self,
            _: &EnrollStudentPayload,
            _: &str,
        ) -> Result<EnrollStudentResult, AppError> {
            Err(AppError::internal("unused"))
        }

        async fn save_nis(&self, students: &[StudentNis], _: &str) -> Result<Vec<Uuid>, AppError> {
            if let Ok(mut lists) = self.lists.lock() {
                lists.push(students.to_vec());
            }
            self.answer
                .clone()
                .ok_or_else(|| AppError::service_unavailable("UPSTREAM_UNREACHABLE"))
        }
    }

    fn target(nis: &str) -> SyncTarget {
        SyncTarget {
            application_id: Uuid::new_v4(),
            student_id: Uuid::new_v4(),
            nis: nis.to_owned(),
        }
    }

    #[tokio::test]
    async fn all_numbers_go_in_one_list_and_only_unsaved_students_are_reported() {
        let targets = [target("262707001"), target("262707002")];
        let students = StubStudents::answering(Some(vec![targets[0].student_id]));

        let failed = sync_student_nis(&students, &targets, "tok").await;

        assert_eq!(failed.len(), 1);
        assert_eq!(failed[0].application_id, targets[1].application_id);
        let sent = students.sent();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0][0].nis, "262707001");
        assert_eq!(sent[0][1].nis, "262707002");
    }

    #[tokio::test]
    async fn an_unreachable_service_reports_everyone_and_no_targets_ask_nothing() {
        let students = StubStudents::answering(None);
        assert_eq!(
            sync_student_nis(&students, &[target("1"), target("2")], "tok")
                .await
                .len(),
            2
        );
        assert_eq!(sync_student_nis(&students, &[], "tok").await.len(), 0);
        assert_eq!(students.sent().len(), 1);
    }
}
