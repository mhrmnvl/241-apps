#![allow(
    dead_code,
    reason = "shared fake gateway and fixtures for rdm push tests"
)]

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use assessment_service::clients::academic_lookup::TeachingAssignmentDetail;
use assessment_service::clients::enrollment_lookup::EnrollmentSummary;
use assessment_service::config::RdmPushConfig;
use assessment_service::modules::rdm::gateway::{
    RdmClassEntry, RdmClassWeights, RdmGateway, RdmGatewayError, RdmImportResult, RdmReportRow,
    RdmRows, RdmSession, RdmStep, RdmTemplateKind,
};
use assessment_service::modules::rdm::push_lock::SingleFlightPushLock;
use assessment_service::shared::grading::SubmissionWeight;
use assessment_service::shared::submission_rows::{SubmittedItemSnapshot, SubmittedScoreRow};
use assessment_service::shared::types::AssessmentType;
use assessment_service::state::AssessmentState;
use async_trait::async_trait;
use jiff::Timestamp;
use rust_xlsxwriter::Workbook;
use serde_json::json;
use sqlx::PgPool;
use sqlx::types::Json;
use tokio::sync::Notify;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::common::{MockIdentityPort, build_single_server_state};

pub(crate) struct FakeSessionState {
    pub classes: Vec<RdmClassEntry>,
    pub templates: HashMap<RdmTemplateKind, Vec<u8>>,
    pub rows_queue: VecDeque<RdmRows>,
    pub import_results: HashMap<RdmTemplateKind, RdmImportResult>,
    pub saved_weights: Vec<RdmClassWeights>,
    pub canceled: Vec<String>,
    pub sent_rows: Vec<Vec<RdmReportRow>>,
    pub import_calls: Vec<RdmTemplateKind>,
    pub open_calls: usize,
    pub open_error: Option<RdmGatewayError>,
    pub open_hold: Option<(Arc<Notify>, Arc<Notify>)>,
}

impl Default for FakeSessionState {
    fn default() -> Self {
        let mut import_results = HashMap::new();
        import_results.insert(
            RdmTemplateKind::Summative,
            RdmImportResult {
                imported: 1,
                rejected: 0,
                duplicates: 0,
            },
        );
        import_results.insert(
            RdmTemplateKind::Sas,
            RdmImportResult {
                imported: 1,
                rejected: 0,
                duplicates: 0,
            },
        );
        Self {
            classes: vec![RdmClassEntry {
                rdm_class_id: "cls-1".to_owned(),
                class_name: "IX.A".to_owned(),
                subject_name: "Informatika".to_owned(),
            }],
            templates: HashMap::new(),
            rows_queue: VecDeque::new(),
            import_results,
            saved_weights: Vec::new(),
            canceled: Vec::new(),
            sent_rows: Vec::new(),
            import_calls: Vec::new(),
            open_calls: 0,
            open_error: None,
            open_hold: None,
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct FakeRdmGateway {
    pub inner: Arc<Mutex<FakeSessionState>>,
}

struct FakeRdmSession {
    inner: Arc<Mutex<FakeSessionState>>,
}

#[async_trait]
impl RdmGateway for FakeRdmGateway {
    async fn open_session(
        &self,
        _username: &str,
        _password: &str,
    ) -> Result<Box<dyn RdmSession>, RdmGatewayError> {
        let hold = {
            let mut st = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
            st.open_calls += 1;
            if let Some(err) = st.open_error.clone() {
                return Err(err);
            }
            st.open_hold.clone()
        };
        if let Some((entered, release)) = hold {
            entered.notify_one();
            release.notified().await;
        }
        Ok(Box::new(FakeRdmSession {
            inner: Arc::clone(&self.inner),
        }))
    }
}

#[async_trait]
impl RdmSession for FakeRdmSession {
    async fn classes(&self) -> Result<Vec<RdmClassEntry>, RdmGatewayError> {
        Ok(self
            .inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .classes
            .clone())
    }

    async fn template(
        &self,
        kind: RdmTemplateKind,
        _rdm_class_id: &str,
    ) -> Result<Vec<u8>, RdmGatewayError> {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .templates
            .get(&kind)
            .cloned()
            .ok_or_else(|| RdmGatewayError::new(RdmStep::Template, "RDM_TEMPLATE_MISSING"))
    }

    async fn import_workbook(
        &self,
        kind: RdmTemplateKind,
        _rdm_class_id: &str,
        _file: &[u8],
        _file_name: &str,
    ) -> Result<RdmImportResult, RdmGatewayError> {
        let mut st = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        st.import_calls.push(kind);
        Ok(st
            .import_results
            .get(&kind)
            .copied()
            .unwrap_or(RdmImportResult {
                imported: 0,
                rejected: 0,
                duplicates: 0,
            }))
    }

    async fn rows(&self, _rdm_class_id: &str) -> Result<RdmRows, RdmGatewayError> {
        let mut st = self.inner.lock().unwrap_or_else(PoisonError::into_inner);
        st.rows_queue
            .pop_front()
            .ok_or_else(|| RdmGatewayError::new(RdmStep::Rows, "RDM_REPLY_UNKNOWN"))
    }

    async fn send(
        &self,
        _rdm_class_id: &str,
        rows: &[RdmReportRow],
    ) -> Result<(), RdmGatewayError> {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .sent_rows
            .push(rows.to_vec());
        Ok(())
    }

    async fn cancel_send(&self, rdm_class_id: &str) -> Result<(), RdmGatewayError> {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .canceled
            .push(rdm_class_id.to_owned());
        Ok(())
    }

    async fn save_weights(
        &self,
        _rdm_class_id: &str,
        weights: RdmClassWeights,
    ) -> Result<(), RdmGatewayError> {
        self.inner
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .saved_weights
            .push(weights);
        Ok(())
    }
}

pub(crate) fn build_template_xlsx(
    kind: RdmTemplateKind,
    sheet_count: usize,
    students: &[(&str, &str, &str)],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut wb = Workbook::new();
    let count = match kind {
        RdmTemplateKind::Sas => 1,
        RdmTemplateKind::Summative => sheet_count,
    };
    for idx in 1..=count {
        let name = match kind {
            RdmTemplateKind::Sas => "SAS 1".to_owned(),
            RdmTemplateKind::Summative => format!("SUM {idx}"),
        };
        let sheet = wb.add_worksheet();
        sheet.set_name(&name)?;
        sheet.write_string(1, 0, "Nama")?;
        sheet.write_string(1, 4, "IX.A/Informatika")?;
        sheet.write_string(2, 0, "Materi")?;
        sheet.write_string(4, 0, "KKTP")?;
        sheet.write_string(5, 0, "No")?;
        sheet.write_string(5, 2, "NIS")?;
        sheet.write_string(5, 3, "Nisn")?;
        sheet.write_string(5, 4, "Nama")?;
        sheet.write_string(5, 5, "Nilai")?;
        for (i, (nis, nisn, sname)) in students.iter().enumerate() {
            let row = 6 + u32::try_from(i)?;
            sheet.write_number(row, 0, f64::from(u32::try_from(i + 1)?))?;
            if !nis.is_empty() {
                sheet.write_string(row, 2, *nis)?;
            }
            if !nisn.is_empty() {
                sheet.write_string(row, 3, *nisn)?;
            }
            sheet.write_string(row, 4, *sname)?;
        }
    }
    Ok(wb.save_to_buffer()?)
}

pub(crate) fn make_detail(
    ta_id: Uuid,
    semester_id: Uuid,
    classroom_id: Uuid,
    employee_id: Uuid,
    user_id: Uuid,
    code: &str,
    subject: &str,
) -> TeachingAssignmentDetail {
    TeachingAssignmentDetail {
        id: ta_id,
        employee_id,
        employee_user_id: Some(user_id),
        classroom_id,
        classroom_code: code.to_owned(),
        classroom_name: Some(code.to_owned()),
        classroom_grade_id: Uuid::new_v4(),
        classroom_academic_year_id: Uuid::new_v4(),
        subject_id: Uuid::new_v4(),
        subject_code: Some("INF".to_owned()),
        subject_name: subject.to_owned(),
        semester_id,
        passing_score: Some(75),
    }
}

pub(crate) fn make_enr(
    classroom_id: Uuid,
    semester_id: Uuid,
    nis: Option<&str>,
    nisn: Option<&str>,
    name: &str,
) -> EnrollmentSummary {
    EnrollmentSummary {
        id: Uuid::new_v4(),
        student_id: Uuid::new_v4(),
        classroom_id,
        semester_id,
        status: Some("ACTIVE".to_owned()),
        student_user_id: Some(Uuid::new_v4()),
        student_nis: nis.map(str::to_owned),
        student_nisn: nisn.map(str::to_owned),
        student_gender: Some("MALE".to_owned()),
        student_name: Some(name.to_owned()),
        student_birth_place: None,
        student_birth_date: None,
    }
}

pub(crate) fn build_state_with_fake(
    pool: PgPool,
    server: &MockServer,
    gateway: FakeRdmGateway,
    configured: bool,
) -> Result<AssessmentState, Box<dyn std::error::Error>> {
    let mut state =
        build_single_server_state(pool, &server.uri(), Arc::new(MockIdentityPort::new()))?;
    state.rdm_config = if configured {
        RdmPushConfig::new(Some("http://rdm.local".to_owned()), Some([7_u8; 32]))
    } else {
        RdmPushConfig::default()
    };
    state.rdm_gateway = Arc::new(gateway);
    state.rdm_push_lock = Arc::new(SingleFlightPushLock::new());
    state.bulk_request_timeout = Duration::from_secs(60);
    Ok(state)
}

fn profile_json(user_id: Uuid, name: &str) -> serde_json::Value {
    json!({
        "data": [{
            "userId": user_id,
            "username": "guru01",
            "isActive": true,
            "name": name,
            "gender": "FEMALE",
            "nik": "3201000000000001",
            "birthPlace": "Garut",
            "birthDate": "1990-01-01"
        }]
    })
}

pub(crate) async fn mount_basic_peers(
    server: &MockServer,
    details: &[TeachingAssignmentDetail],
    enrollments: &[EnrollmentSummary],
    teacher_user_id: Uuid,
    teacher_employee_id: Uuid,
    teacher_name: &str,
) {
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{teacher_user_id}")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "employeeId": teacher_employee_id } })),
        )
        .mount(server)
        .await;
    for detail in details {
        Mock::given(method("GET"))
            .and(path(format!("/teaching-assignments/{}/exists", detail.id)))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "data": { "exists": true } })),
            )
            .mount(server)
            .await;
    }
    Mock::given(method("POST"))
        .and(path("/teaching-assignments/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": details })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/student-enrollments/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": enrollments })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/academic-settings/summary"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "defaultPassingScore": 75 } })),
        )
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/profiles/by-ids"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(profile_json(teacher_user_id, teacher_name)),
        )
        .mount(server)
        .await;
}

pub(crate) async fn seed_submission(
    pool: &PgPool,
    ta_id: Uuid,
    weights: Vec<SubmissionWeight>,
    rows: Vec<SubmittedScoreRow>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO score_submissions (teaching_assignment_id, weights, rows, submitted_at) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(ta_id)
    .bind(Json(weights))
    .bind(Json(rows))
    .bind(jiff_sqlx::Timestamp::from(Timestamp::now()))
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) fn sub_row(
    enrollment_id: Uuid,
    item_id: Uuid,
    name: &str,
    assessment_type: AssessmentType,
    score: Option<f64>,
    is_final_override: bool,
) -> SubmittedScoreRow {
    SubmittedScoreRow {
        enrollment_id,
        assessment_item_id: item_id,
        score,
        original_score: score,
        adjusted: false,
        note: None,
        item: SubmittedItemSnapshot {
            name: name.to_owned(),
            assessment_type,
            weight: 1.0,
            max_score: 100.0,
            is_final_override,
            material: Some(name.to_owned()),
        },
    }
}
