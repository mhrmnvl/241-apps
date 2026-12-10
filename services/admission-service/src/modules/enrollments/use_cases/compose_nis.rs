use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use serde_json::json;
use uuid::Uuid;

use super::nis_plan::{fetch_year_and_code, plan_from_rows};
use crate::modules::enrollments::domain::dto_nis::{
    ComposeNisRequest, NisComposeDto, NisFailureDto,
};
use crate::modules::enrollments::domain::nis_policy::NisPlan;
use crate::modules::enrollments::repo::{self, ComposedNisTxResult, NisCandidateRow};
use crate::platform::student_enrollment::StudentEnrollmentPort;
use crate::shared::audit::record_audit;
use crate::shared::enums::AdmissionStatus;
use crate::state::AdmissionState;

const STUDENT_FAILURE: &str = "Gagal memperbarui NIS di data santri";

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

async fn park_student_nis(
    students: &dyn StudentEnrollmentPort,
    t: &SyncTarget,
    bearer: &str,
    failed_ids: &mut HashSet<Uuid>,
) {
    let hex = t.student_id.simple().to_string();
    let temp_nis = format!("T{}", &hex[..18]);
    if let Err(err) = students.update_nis(t.student_id, &temp_nis, bearer).await {
        tracing::error!(student_id = %t.student_id, error = %err, "parking NIS failed");
        failed_ids.insert(t.application_id);
    }
}

async fn apply_final_student_nis(
    students: &dyn StudentEnrollmentPort,
    t: &SyncTarget,
    bearer: &str,
    failed_ids: &mut HashSet<Uuid>,
) {
    match students.update_nis(t.student_id, &t.nis, bearer).await {
        Ok(()) => {
            failed_ids.remove(&t.application_id);
        }
        Err(err) => {
            tracing::error!(student_id = %t.student_id, error = %err, "setting final NIS failed");
            failed_ids.insert(t.application_id);
        }
    }
}

async fn sync_student_nis_two_pass(
    students: &dyn StudentEnrollmentPort,
    targets: &[SyncTarget],
    bearer: &str,
) -> Vec<NisFailureDto> {
    let mut failed_ids = HashSet::new();
    for t in targets {
        park_student_nis(students, t, bearer, &mut failed_ids).await;
    }
    for t in targets {
        apply_final_student_nis(students, t, bearer, &mut failed_ids).await;
    }
    targets
        .iter()
        .filter(|t| failed_ids.contains(&t.application_id))
        .map(|t| NisFailureDto {
            application_id: t.application_id,
            reason: STUDENT_FAILURE.to_owned(),
        })
        .collect()
}

fn collect_write_changes(
    candidates: &[NisCandidateRow],
    plan: &NisPlan,
    expected_changes: i64,
) -> Result<Vec<(Uuid, String)>, AppError> {
    if plan.changes != expected_changes {
        return Err(AppError::conflict(
            "NIS_PLAN_CHANGED",
            "Hasil susun NIS berubah, lihat pratinjau lagi",
        ));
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
        return Err(AppError::conflict(
            "ENROLLING_NIS_CHANGED",
            "Ada pendaftar Tertahan yang NIS-nya akan berubah, selesaikan dulu",
        ));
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
        return Err(AppError::bad_request("expectedChanges tidak boleh negatif"));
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
    let failed =
        sync_student_nis_two_pass(state.student_enrollment.as_ref(), &targets, bearer).await;
    let written = i64::try_from(tx_result.changes.len()).unwrap_or(0);
    let actor = actor_id.to_string();
    let ay_str = req.academic_year_id.to_string();
    record_audit(
        state.audit_log.as_ref(),
        Some(&actor),
        "admission.enrollment.compose_nis",
        "admission_applications",
        Some(&ay_str),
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
    use crate::platform::student_enrollment::{EnrollStudentPayload, EnrollStudentResult};

    struct StubSyncPort {
        calls: Mutex<Vec<(Uuid, String)>>,
        fail_nis: Mutex<Vec<String>>,
    }

    #[async_trait]
    impl StudentEnrollmentPort for StubSyncPort {
        async fn enroll(
            &self,
            _: &EnrollStudentPayload,
            _: &str,
        ) -> Result<EnrollStudentResult, AppError> {
            Err(AppError::internal("unused"))
        }

        async fn update_nis(&self, student_id: Uuid, nis: &str, _: &str) -> Result<(), AppError> {
            if let Ok(mut guard) = self.calls.lock() {
                guard.push((student_id, nis.to_owned()));
            }
            let should_fail = self
                .fail_nis
                .lock()
                .is_ok_and(|list| list.iter().any(|x| x == nis));
            if should_fail {
                Err(AppError::service_unavailable("boom"))
            } else {
                Ok(())
            }
        }
    }

    #[tokio::test]
    async fn sync_clears_park_failure_when_final_pass_succeeds_and_retains_final_failures() {
        let app_park_recovers = Uuid::new_v4();
        let st_park_recovers = Uuid::new_v4();
        let app_final_fails = Uuid::new_v4();
        let st_final_fails = Uuid::new_v4();
        let park_temp = format!("T{}", &st_park_recovers.simple().to_string()[..18]);

        let port = StubSyncPort {
            calls: Mutex::new(Vec::new()),
            fail_nis: Mutex::new(vec![park_temp.clone(), "262707002".to_owned()]),
        };
        let targets = vec![
            SyncTarget {
                application_id: app_park_recovers,
                student_id: st_park_recovers,
                nis: "262707001".to_owned(),
            },
            SyncTarget {
                application_id: app_final_fails,
                student_id: st_final_fails,
                nis: "262707002".to_owned(),
            },
        ];

        let failed = sync_student_nis_two_pass(&port, &targets, "tok").await;
        assert_eq!(failed.len(), 1);
        assert_eq!(failed[0].application_id, app_final_fails);

        let recorded = port.calls.lock().map(|g| g.clone()).unwrap_or_default();
        assert_eq!(recorded.len(), 4);
        assert!(recorded[0].1.starts_with('T') && recorded[0].1.len() == 19);
        assert!(recorded[1].1.starts_with('T') && recorded[1].1.len() == 19);
        assert_eq!(recorded[2].1, "262707001");
        assert_eq!(recorded[3].1, "262707002");
    }
}
