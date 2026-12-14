mod common;
#[path = "rdm_push_use_case_tests/fake_gateway.rs"]
mod fake_gateway;

use std::sync::Arc;

use assessment_service::app::build_router;
use assessment_service::config::RdmPushConfig;
use assessment_service::modules::rdm::gateway::{
    RdmClassWeights, RdmGatewayError, RdmReportRow, RdmRows, RdmStep, RdmTemplateKind,
};
use assessment_service::modules::rdm::push_lock::{
    RDM_PUSH_BUSY_MESSAGE, RdmPushLock, SingleFlightPushLock,
};
use assessment_service::modules::rdm::use_cases::push_rdm_helpers::RDM_RESEND_MESSAGE;
use assessment_service::shared::grading::SubmissionWeight;
use assessment_service::shared::types::AssessmentType;
use axum::http::{Method, StatusCode};
use common::{MockIdentityPort, TestResult, build_single_server_state, send_json};
use fake_gateway::{
    FakeRdmGateway, build_template_xlsx, make_detail, make_enr, mount_basic_peers, seed_submission,
    sub_row,
};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::MockServer;

const TEACHER_TOK: &str = "teacher-tok";
const OPERATOR_TOK: &str = "operator-tok";
const PLAIN_TOK: &str = "plain-tok";

fn build_http_app(
    pool: PgPool,
    mock_uri: &str,
    teacher_id: Uuid,
    operator_id: Uuid,
    gw: FakeRdmGateway,
    configured: bool,
) -> Result<(axum::Router, Arc<dyn RdmPushLock>), Box<dyn std::error::Error>> {
    let identity = Arc::new(
        MockIdentityPort::new()
            .with_user(TEACHER_TOK, teacher_id, &["assessment-items.rdm"])
            .with_user(
                OPERATOR_TOK,
                operator_id,
                &["assessment-items.rdm", "assessment-items.rdm-push-all"],
            )
            .with_user(PLAIN_TOK, Uuid::new_v4(), &["assessment-items.read"]),
    );
    let mut state = build_single_server_state(pool, mock_uri, identity)?;
    let lock: Arc<dyn RdmPushLock> = Arc::new(SingleFlightPushLock::new());
    state.rdm_config = if configured {
        RdmPushConfig::new(Some("http://rdm.local".to_owned()), Some([7_u8; 32]))
    } else {
        RdmPushConfig::default()
    };
    state.rdm_gateway = Arc::new(gw);
    state.rdm_push_lock = Arc::clone(&lock);
    Ok((build_router(state), lock))
}

#[sqlx::test(migrations = "./migrations")]
async fn rdm_push_routes_enforce_auth_permissions_and_unconfigured_503(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let (teacher, operator, sem, ta) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let (app, _) = build_http_app(
        pool,
        &server.uri(),
        teacher,
        operator,
        FakeRdmGateway::default(),
        false,
    )?;

    let (st, _) = send_json(
        &app,
        Method::GET,
        "/assessment-items/rdm/account",
        None,
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    let (st, _) = send_json(
        &app,
        Method::GET,
        "/assessment-items/rdm/account",
        Some(PLAIN_TOK),
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = send_json(
        &app,
        Method::GET,
        &format!("/assessment-items/rdm/push-status?semesterId={sem}"),
        Some(TEACHER_TOK),
        None,
        None,
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/assessment-items/rdm/push-all",
        Some(TEACHER_TOK),
        None,
        Some(json!({ "semesterId": sem, "confirmResend": false })),
    )
    .await?;
    assert_eq!(st, StatusCode::FORBIDDEN);

    let (st, body) = send_json(
        &app,
        Method::GET,
        "/assessment-items/rdm/account",
        Some(TEACHER_TOK),
        None,
        None,
    )
    .await?;
    assert_eq!(
        (st, body["data"]["configured"].as_bool()),
        (StatusCode::OK, Some(false))
    );
    let (st, _) = send_json(
        &app,
        Method::PUT,
        "/assessment-items/rdm/account",
        Some(TEACHER_TOK),
        None,
        Some(json!({ "username": "g1", "password": "pw" })),
    )
    .await?;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
    let (st, _) = send_json(
        &app,
        Method::POST,
        &format!("/assessment-items/rdm/push/{ta}"),
        Some(TEACHER_TOK),
        None,
        Some(json!({})),
    )
    .await?;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/assessment-items/rdm/push-all",
        Some(OPERATOR_TOK),
        None,
        Some(json!({ "semesterId": sem, "confirmResend": false })),
    )
    .await?;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn rdm_account_put_maps_400_502_and_200_envelopes(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let (teacher, operator) = (Uuid::new_v4(), Uuid::new_v4());
    let gw = FakeRdmGateway::default();
    let (app, _) = build_http_app(pool, &server.uri(), teacher, operator, gw.clone(), true)?;

    gw.inner.lock().map_err(|_| "lock")?.open_error =
        Some(RdmGatewayError::auth(RdmStep::Login, "Password salah"));
    let (st, body) = send_json(
        &app,
        Method::PUT,
        "/assessment-items/rdm/account",
        Some(TEACHER_TOK),
        None,
        Some(json!({ "username": "g1", "password": "bad" })),
    )
    .await?;
    assert_eq!(
        (st, body["statusCode"].as_u64()),
        (StatusCode::BAD_REQUEST, Some(400))
    );
    assert_eq!(body["message"], "RDM: Password salah");

    gw.inner.lock().map_err(|_| "lock")?.open_error = Some(RdmGatewayError::new(
        RdmStep::Login,
        "RDM tidak dapat dihubungi",
    ));
    let (st, body) = send_json(
        &app,
        Method::PUT,
        "/assessment-items/rdm/account",
        Some(TEACHER_TOK),
        None,
        Some(json!({ "username": "g1", "password": "pw" })),
    )
    .await?;
    assert_eq!(
        (st, body["statusCode"].as_u64()),
        (StatusCode::BAD_GATEWAY, Some(502))
    );
    assert_eq!(body["message"], "RDM: RDM tidak dapat dihubungi");

    gw.inner.lock().map_err(|_| "lock")?.open_error = None;
    let (st, body) = send_json(
        &app,
        Method::PUT,
        "/assessment-items/rdm/account",
        Some(TEACHER_TOK),
        None,
        Some(json!({ "username": "g1", "password": "pw" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        (
            body["data"]["configured"].as_bool(),
            body["data"]["username"].as_str()
        ),
        (Some(true), Some("g1"))
    );
    Ok(())
}

fn build_fake_gateway_with_rows() -> Result<FakeRdmGateway, Box<dyn std::error::Error>> {
    let gw = FakeRdmGateway::default();
    let row = RdmReportRow {
        student_id: "s1".to_owned(),
        nis: "1001".to_owned(),
        nisn: String::new(),
        score: "84".to_owned(),
        predicate: String::new(),
        description: String::new(),
        guidance_description: String::new(),
    };
    let unsent = RdmRows {
        rows: vec![row.clone()],
        sent: false,
        weights: RdmClassWeights {
            summative: 60.0,
            final_weight: 40.0,
        },
    };
    let sent = RdmRows {
        rows: vec![row],
        sent: true,
        weights: unsent.weights,
    };
    {
        let mut st = gw.inner.lock().map_err(|_| "lock")?;
        st.templates.insert(
            RdmTemplateKind::Sumatif,
            build_template_xlsx(RdmTemplateKind::Sumatif, 15, &[("1001", "", "Ahmad")])?,
        );
        st.templates.insert(
            RdmTemplateKind::Sas,
            build_template_xlsx(RdmTemplateKind::Sas, 1, &[("1001", "", "Ahmad")])?,
        );
        st.rows_queue.push_back(unsent.clone());
        st.rows_queue.push_back(unsent);
        st.rows_queue.push_back(sent);
    }
    Ok(gw)
}

async fn seed_http_push_env(
    pool: &PgPool,
    server: &MockServer,
    sem: Uuid,
    ta: Uuid,
    teacher: Uuid,
) -> Result<FakeRdmGateway, Box<dyn std::error::Error>> {
    let (cls, emp) = (Uuid::new_v4(), Uuid::new_v4());
    let enr = make_enr(cls, sem, Some("1001"), None, "Ahmad");
    let detail = make_detail(ta, sem, cls, emp, teacher, "IX.A", "Informatika");
    mount_basic_peers(
        server,
        &[detail],
        std::slice::from_ref(&enr),
        teacher,
        emp,
        "Bu Guru",
    )
    .await;
    sqlx::query("INSERT INTO assessment_items (teaching_assignment_id, name, type) VALUES ($1, 'UH 1', 'DAILY')")
        .bind(ta)
        .execute(pool)
        .await?;
    let weights = vec![
        SubmissionWeight {
            assessment_type: AssessmentType::Daily,
            weight: 60.0,
        },
        SubmissionWeight {
            assessment_type: AssessmentType::Final,
            weight: 40.0,
        },
    ];
    let rows = vec![
        sub_row(
            enr.id,
            Uuid::new_v4(),
            "UH 1",
            AssessmentType::Daily,
            Some(80.0),
            false,
        ),
        sub_row(
            enr.id,
            Uuid::new_v4(),
            "SAS",
            AssessmentType::Final,
            Some(90.0),
            false,
        ),
    ];
    seed_submission(pool, ta, weights, rows).await?;
    build_fake_gateway_with_rows()
}

#[sqlx::test(migrations = "./migrations")]
async fn rdm_push_single_batch_202_busy_409_and_status_200(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let (sem, ta, teacher, operator) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let gw = seed_http_push_env(&pool, &server, sem, ta, teacher).await?;
    let (app, lock) = build_http_app(pool, &server.uri(), teacher, operator, gw, true)?;
    let (st, _) = send_json(
        &app,
        Method::PUT,
        "/assessment-items/rdm/account",
        Some(TEACHER_TOK),
        None,
        Some(json!({ "username": "g1", "password": "pw" })),
    )
    .await?;
    assert_eq!(st, StatusCode::OK);
    let (st, body) = send_json(
        &app,
        Method::POST,
        &format!("/assessment-items/rdm/push/{ta}"),
        Some(TEACHER_TOK),
        None,
        Some(json!({})),
    )
    .await?;
    assert_eq!(
        (st, body["data"]["status"].as_str()),
        (StatusCode::OK, Some("SUCCESS"))
    );
    let (st, body) = send_json(
        &app,
        Method::POST,
        &format!("/assessment-items/rdm/push/{ta}"),
        Some(TEACHER_TOK),
        None,
        Some(json!({ "confirmResend": false })),
    )
    .await?;
    assert_eq!(
        (st, body["message"].as_str()),
        (StatusCode::CONFLICT, Some(RDM_RESEND_MESSAGE))
    );

    let held = lock.try_acquire()?;
    let (st, body) = send_json(
        &app,
        Method::POST,
        "/assessment-items/rdm/push-all",
        Some(OPERATOR_TOK),
        None,
        Some(json!({ "semesterId": sem, "confirmResend": false })),
    )
    .await?;
    assert_eq!(
        (st, body["message"].as_str()),
        (StatusCode::CONFLICT, Some(RDM_PUSH_BUSY_MESSAGE))
    );
    drop(held);

    let (st, body) = send_json(
        &app,
        Method::POST,
        "/assessment-items/rdm/push-all",
        Some(OPERATOR_TOK),
        None,
        Some(json!({ "semesterId": sem, "confirmResend": false })),
    )
    .await?;
    assert_eq!(
        (st, body["statusCode"].as_u64()),
        (StatusCode::ACCEPTED, Some(202))
    );
    assert!(body["data"]["batchId"].as_str().is_some());

    let (st, body) = send_json(
        &app,
        Method::GET,
        &format!("/assessment-items/rdm/push-status?semesterId={sem}"),
        Some(OPERATOR_TOK),
        None,
        None,
    )
    .await?;
    assert_eq!(
        (st, body["data"].as_array().map(Vec::len)),
        (StatusCode::OK, Some(1))
    );
    Ok(())
}
