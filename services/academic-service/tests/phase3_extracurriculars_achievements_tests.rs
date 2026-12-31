mod common;

use academic_service::clients::employee_lookup::EmployeeRef;
use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult, send_json};
use serde_json::{Value, json};
use service_kit::identity::Identity;
use sqlx::PgPool;
use uuid::Uuid;

fn parse_uuid(val: &Value) -> Result<Uuid, Box<dyn std::error::Error>> {
    let raw = val.as_str().ok_or("expected uuid string")?;
    Ok(Uuid::parse_str(raw)?)
}

async fn grant_extracurricular_users(app: &TestApp) {
    app.identity.grant("none", &[]).await;
    app.identity
        .grant("ekskul-read", &["extracurriculars.read"])
        .await;
    app.identity
        .grant(
            "ekskul-manage",
            &["extracurriculars.read", "extracurriculars.manage"],
        )
        .await;
}

async fn assert_extracurricular_unauth(app: &TestApp, sem_id: Uuid) -> TestResult {
    let list_uri = format!("/extracurriculars?semesterId={sem_id}");
    let roster_uri = format!("/extracurriculars/rosters?semesterId={sem_id}");
    let (s1, _) = send_json(&app.router, Method::GET, &list_uri, None, None, None).await?;
    let (s2, _) = send_json(&app.router, Method::GET, &roster_uri, None, None, None).await?;
    let (s3, _) = send_json(
        &app.router,
        Method::GET,
        &roster_uri,
        None,
        Some("wrong-token"),
        None,
    )
    .await?;
    assert_eq!(
        (s1, s2, s3),
        (
            StatusCode::UNAUTHORIZED,
            StatusCode::UNAUTHORIZED,
            StatusCode::UNAUTHORIZED,
        )
    );
    Ok(())
}

async fn assert_extracurricular_forbidden(app: &TestApp, sem_id: Uuid) -> TestResult {
    let list_uri = format!("/extracurriculars?semesterId={sem_id}");
    let item_uri = format!("/extracurriculars/{}", Uuid::new_v4());
    let sample = json!({ "name": "Pramuka", "schedules": [] });
    let (s1, _) = app.bearer(Method::GET, &list_uri, "none", None).await?;
    let (s2, _) = app
        .bearer(
            Method::POST,
            "/extracurriculars",
            "ekskul-read",
            Some(sample.clone()),
        )
        .await?;
    let (s3, _) = app
        .bearer(Method::PATCH, &item_uri, "ekskul-read", Some(sample))
        .await?;
    let (s4, _) = app
        .bearer(Method::DELETE, &item_uri, "ekskul-read", None)
        .await?;
    assert_eq!(
        (s1, s2, s3, s4),
        (
            StatusCode::FORBIDDEN,
            StatusCode::FORBIDDEN,
            StatusCode::FORBIDDEN,
            StatusCode::FORBIDDEN,
        )
    );
    Ok(())
}

async fn assert_extracurricular_bad_inputs(app: &TestApp) -> TestResult {
    let too_many: Vec<Value> = (0..15)
        .map(|_| json!({ "dayOfWeek": 1, "startTime": "14:00", "endTime": "15:00" }))
        .collect();
    let bad_payloads = [
        json!({ "name": "   ", "schedules": [] }),
        json!({ "name": "A".repeat(101), "schedules": [] }),
        json!({ "name": "Valid", "description": "B".repeat(501), "schedules": [] }),
        json!({ "name": "Valid", "schedules": [{ "dayOfWeek": 0, "startTime": "14:00", "endTime": "15:00" }] }),
        json!({ "name": "Valid", "schedules": [{ "dayOfWeek": 8, "startTime": "14:00", "endTime": "15:00" }] }),
        json!({ "name": "Valid", "schedules": [{ "dayOfWeek": 1, "startTime": "15:00", "endTime": "15:00" }] }),
        json!({ "name": "Valid", "schedules": [{ "dayOfWeek": 1, "startTime": "16:00", "endTime": "15:00" }] }),
        json!({ "name": "Valid", "schedules": [{ "dayOfWeek": 1, "startTime": "7:00", "endTime": "08:00" }] }),
        json!({ "name": "Valid", "schedules": [{ "dayOfWeek": 1, "startTime": "14:00", "endTime": "25:00" }] }),
        json!({ "name": "Valid", "schedules": [{ "dayOfWeek": 1, "startTime": "14:00", "endTime": "15:00", "place": "P".repeat(101) }] }),
        json!({ "name": "Valid", "schedules": too_many }),
    ];
    for payload in bad_payloads {
        let (st, _) = app
            .bearer(
                Method::POST,
                "/extracurriculars",
                "ekskul-manage",
                Some(payload),
            )
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    Ok(())
}

async fn create_initial_extracurriculars(app: &TestApp, emp_a: Uuid) -> TestResult {
    let (st_a, _) = app
        .bearer(
            Method::POST,
            "/extracurriculars",
            "ekskul-manage",
            Some(json!({
                "name": "  Pramuka  ",
                "description": "  Kepanduan  ",
                "supervisorEmployeeId": emp_a,
                "schedules": [
                    { "dayOfWeek": 6, "startTime": "15:00", "endTime": "16:30", "place": "  Lapangan  " },
                    { "dayOfWeek": 3, "startTime": "14:00", "endTime": "15:00", "place": "   " },
                    { "dayOfWeek": 6, "startTime": "08:00", "endTime": "09:30", "place": "Aula" }
                ]
            })),
        )
        .await?;
    let (st_dup, _) = app
        .bearer(
            Method::POST,
            "/extracurriculars",
            "ekskul-manage",
            Some(json!({ "name": "  pramuka ", "schedules": [] })),
        )
        .await?;
    let (st_b, _) = app
        .bearer(
            Method::POST,
            "/extracurriculars",
            "ekskul-manage",
            Some(json!({ "name": "Futsal", "description": "   ", "schedules": [] })),
        )
        .await?;
    assert_eq!(
        (st_a, st_dup, st_b),
        (
            StatusCode::NO_CONTENT,
            StatusCode::CONFLICT,
            StatusCode::NO_CONTENT,
        )
    );
    Ok(())
}

async fn assert_list_extracurriculars(
    app: &TestApp,
    sem_id: Uuid,
    emp_a: Uuid,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let list_uri = format!("/extracurriculars?semesterId={sem_id}");
    let (st_list, body) = app
        .bearer(Method::GET, &list_uri, "ekskul-read", None)
        .await?;
    assert_eq!(st_list, StatusCode::OK);
    let items = body["data"].as_array().ok_or("data array")?;
    assert_eq!(items.len(), 2);
    assert_eq!(
        (
            &items[0]["name"],
            &items[0]["description"],
            &items[0]["memberCount"]
        ),
        (&json!("Futsal"), &Value::Null, &json!(0))
    );
    assert_eq!(
        (
            &items[1]["name"],
            &items[1]["description"],
            &items[1]["supervisorEmployeeId"]
        ),
        (&json!("Pramuka"), &json!("Kepanduan"), &json!(emp_a))
    );
    let scheds = items[1]["schedules"].as_array().ok_or("schedules")?;
    assert_eq!(scheds.len(), 3);
    assert_eq!(
        (
            &scheds[0]["dayOfWeek"],
            &scheds[0]["startTime"],
            &scheds[0]["place"]
        ),
        (&json!(3), &json!("14:00"), &Value::Null)
    );
    assert_eq!(
        (
            &scheds[1]["dayOfWeek"],
            &scheds[1]["startTime"],
            &scheds[2]["startTime"]
        ),
        (&json!(6), &json!("08:00"), &json!("15:00"))
    );
    Ok((parse_uuid(&items[0]["id"])?, parse_uuid(&items[1]["id"])?))
}

async fn assert_missing_schedules_rejected(app: &TestApp, pramuka_id: Uuid) -> TestResult {
    let payload = json!({ "name": "Missing Schedules" });
    let (st_post, _) = app
        .bearer(
            Method::POST,
            "/extracurriculars",
            "ekskul-manage",
            Some(payload.clone()),
        )
        .await?;
    let (st_patch, _) = app
        .bearer(
            Method::PATCH,
            &format!("/extracurriculars/{pramuka_id}"),
            "ekskul-manage",
            Some(payload),
        )
        .await?;
    assert!(st_post.is_client_error());
    assert!(st_patch.is_client_error());
    Ok(())
}

async fn assert_patch_replaces_schedules(
    app: &TestApp,
    sem_id: Uuid,
    pramuka_id: Uuid,
    emp_b: Uuid,
) -> TestResult {
    let uri = format!("/extracurriculars/{pramuka_id}");
    let (st_clash, _) = app
        .bearer(
            Method::PATCH,
            &uri,
            "ekskul-manage",
            Some(json!({ "name": "FUTSAL", "schedules": [] })),
        )
        .await?;
    let (st_missing, _) = app
        .bearer(
            Method::PATCH,
            &format!("/extracurriculars/{}", Uuid::new_v4()),
            "ekskul-manage",
            Some(json!({ "name": "Other", "schedules": [] })),
        )
        .await?;
    let (st_ok, _) = app
        .bearer(
            Method::PATCH,
            &uri,
            "ekskul-manage",
            Some(json!({
                "name": "PRAMUKA",
                "description": "Updated",
                "supervisorEmployeeId": emp_b,
                "schedules": [{ "dayOfWeek": 5, "startTime": "13:30", "endTime": "15:00", "place": "Halaman" }]
            })),
        )
        .await?;
    assert_eq!(
        (st_clash, st_missing, st_ok),
        (
            StatusCode::CONFLICT,
            StatusCode::NOT_FOUND,
            StatusCode::NO_CONTENT,
        )
    );
    assert_patched_schedule_persisted(app, sem_id, emp_b).await
}

async fn assert_patched_schedule_persisted(app: &TestApp, sem_id: Uuid, emp_b: Uuid) -> TestResult {
    let (st, body) = app
        .bearer(
            Method::GET,
            &format!("/extracurriculars?semesterId={sem_id}"),
            "ekskul-read",
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    let row = &body["data"][1];
    assert_eq!(
        (&row["name"], &row["supervisorEmployeeId"]),
        (&json!("PRAMUKA"), &json!(emp_b))
    );
    let scheds = row["schedules"].as_array().ok_or("replaced schedules")?;
    assert_eq!(scheds.len(), 1);
    assert_eq!(
        (&scheds[0]["dayOfWeek"], &scheds[0]["place"]),
        (&json!(5), &json!("Halaman"))
    );
    Ok(())
}

async fn seed_roster_members(
    app: &TestApp,
    sem_id: Uuid,
    other_sem: Uuid,
    pramuka_id: Uuid,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let (e1, e2, e_other) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (st1, _) = app
        .bearer(
            Method::PUT,
            &format!("/extracurriculars/{pramuka_id}/members?semesterId={sem_id}"),
            "ekskul-manage",
            Some(json!({ "expectedEnrollmentIds":[], "enrollmentIds": [e1, e2] })),
        )
        .await?;
    let (st2, _) = app
        .bearer(
            Method::PUT,
            &format!("/extracurriculars/{pramuka_id}/members?semesterId={other_sem}"),
            "ekskul-manage",
            Some(json!({ "expectedEnrollmentIds":[], "enrollmentIds": [e_other] })),
        )
        .await?;
    assert_eq!((st1, st2), (StatusCode::OK, StatusCode::OK));
    Ok((e1, e2))
}

async fn assert_rosters_and_member_count(
    app: &TestApp,
    sem_id: Uuid,
    other_sem: Uuid,
    futsal_id: Uuid,
    pramuka_id: Uuid,
    emp_b: Uuid,
) -> TestResult {
    let (e1, e2) = seed_roster_members(app, sem_id, other_sem, pramuka_id).await?;
    let (st_l, b_l) = app
        .bearer(
            Method::GET,
            &format!("/extracurriculars?semesterId={sem_id}"),
            "ekskul-read",
            None,
        )
        .await?;
    assert_eq!(st_l, StatusCode::OK);
    assert_eq!(b_l["data"][1]["memberCount"], json!(2));

    let (st_r, b_r) = app
        .internal(
            Method::GET,
            &format!("/extracurriculars/rosters?semesterId={sem_id}"),
            None,
        )
        .await?;
    assert_eq!(st_r, StatusCode::OK);
    let rosters = b_r["data"].as_array().ok_or("rosters")?;
    assert_eq!(rosters.len(), 2);
    assert_eq!(
        (&rosters[0]["id"], &rosters[0]["enrollmentIds"]),
        (&json!(futsal_id), &json!([]))
    );
    let mut expected = vec![e1, e2];
    expected.sort();
    assert_eq!(
        (
            &rosters[1]["id"],
            &rosters[1]["name"],
            &rosters[1]["supervisorEmployeeId"],
            &rosters[1]["enrollmentIds"],
        ),
        (
            &json!(pramuka_id),
            &json!("PRAMUKA"),
            &json!(emp_b),
            &json!(expected),
        )
    );
    Ok(())
}

async fn assert_extracurricular_soft_delete(app: &TestApp, futsal_id: Uuid) -> TestResult {
    let uri = format!("/extracurriculars/{futsal_id}");
    let (st_del, _) = app
        .bearer(Method::DELETE, &uri, "ekskul-manage", None)
        .await?;
    let (st_again, _) = app
        .bearer(Method::DELETE, &uri, "ekskul-manage", None)
        .await?;
    let (st_reuse, _) = app
        .bearer(
            Method::POST,
            "/extracurriculars",
            "ekskul-manage",
            Some(json!({ "name": "Futsal", "schedules": [] })),
        )
        .await?;
    assert_eq!(
        (st_del, st_again, st_reuse),
        (
            StatusCode::NO_CONTENT,
            StatusCode::NOT_FOUND,
            StatusCode::NO_CONTENT,
        )
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn extracurriculars_crud_schedules_and_rosters(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool);
    grant_extracurricular_users(&app).await;
    let (sem_id, other_sem) = (Uuid::new_v4(), Uuid::new_v4());
    let (emp_a, emp_b) = (Uuid::new_v4(), Uuid::new_v4());

    assert_extracurricular_unauth(&app, sem_id).await?;
    assert_extracurricular_forbidden(&app, sem_id).await?;
    assert_extracurricular_bad_inputs(&app).await?;
    create_initial_extracurriculars(&app, emp_a).await?;
    let (futsal_id, pramuka_id) = assert_list_extracurriculars(&app, sem_id, emp_a).await?;
    assert_missing_schedules_rejected(&app, pramuka_id).await?;
    assert_patch_replaces_schedules(&app, sem_id, pramuka_id, emp_b).await?;
    assert_rosters_and_member_count(&app, sem_id, other_sem, futsal_id, pramuka_id, emp_b).await?;
    assert_extracurricular_soft_delete(&app, futsal_id).await
}

struct MembersFixture {
    sem_id: Uuid,
    other_sem: Uuid,
    extracurricular_a: Uuid,
    extracurricular_b: Uuid,
    extracurricular_unassigned: Uuid,
}

async fn grant_member_identities(app: &TestApp) -> (Uuid, Uuid) {
    app.identity.grant("none", &[]).await;
    app.identity
        .grant("read-only", &["extracurriculars.read"])
        .await;
    app.identity
        .grant("manager", &["extracurriculars.manage"])
        .await;
    app.identity
        .insert(
            "super-admin",
            Identity {
                user_id: Uuid::new_v4().to_string(),
                username: "sa".to_owned(),
                session_id: "sess-sa".to_owned(),
                roles: vec!["SUPER_ADMIN".to_owned()],
                permissions: Vec::new(),
            },
        )
        .await;
    let coach_a_user = app
        .identity
        .grant("coach-a", &["extracurricular-members.manage"])
        .await;
    app.identity
        .grant("coach-orphan", &["extracurricular-members.manage"])
        .await;
    let emp_a = Uuid::new_v4();
    let emp_b = Uuid::new_v4();
    app.employee_lookup
        .insert(EmployeeRef {
            id: emp_a,
            user_id: coach_a_user,
            nip: None,
        })
        .await;
    (emp_a, emp_b)
}

async fn setup_members_fixture(
    app: &TestApp,
    pool: &PgPool,
) -> Result<MembersFixture, sqlx::Error> {
    let (emp_a, emp_b) = grant_member_identities(app).await;
    let extracurricular_a: Uuid = sqlx::query_scalar(
        "INSERT INTO extracurriculars (name, supervisor_employee_id) VALUES ('Pramuka', $1) RETURNING id",
    )
    .bind(emp_a)
    .fetch_one(pool)
    .await?;
    let extracurricular_b: Uuid = sqlx::query_scalar(
        "INSERT INTO extracurriculars (name, supervisor_employee_id) VALUES ('PMR', $1) RETURNING id",
    )
    .bind(emp_b)
    .fetch_one(pool)
    .await?;
    let extracurricular_unassigned: Uuid = sqlx::query_scalar(
        "INSERT INTO extracurriculars (name, supervisor_employee_id) VALUES ('KIR', NULL) RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    Ok(MembersFixture {
        sem_id: Uuid::new_v4(),
        other_sem: Uuid::new_v4(),
        extracurricular_a,
        extracurricular_b,
        extracurricular_unassigned,
    })
}

async fn assert_get_members_authz(app: &TestApp, fx: &MembersFixture) -> TestResult {
    let uri = format!(
        "/extracurriculars/{}/members?semesterId={}",
        fx.extracurricular_a, fx.sem_id
    );
    let (s1, _) = send_json(&app.router, Method::GET, &uri, None, None, None).await?;
    let (s2, _) = app.bearer(Method::GET, &uri, "none", None).await?;
    let (s3, b3) = app.bearer(Method::GET, &uri, "read-only", None).await?;
    let (s4, _) = app.bearer(Method::GET, &uri, "coach-a", None).await?;
    assert_eq!(
        (s1, s2, s3, s4),
        (
            StatusCode::UNAUTHORIZED,
            StatusCode::FORBIDDEN,
            StatusCode::OK,
            StatusCode::OK,
        )
    );
    assert_eq!(b3["data"], json!([]));
    Ok(())
}

async fn assert_members_guards(app: &TestApp, fx: &MembersFixture) -> TestResult {
    let uri = format!(
        "/extracurriculars/{}/members?semesterId={}",
        fx.extracurricular_a, fx.sem_id
    );
    let missing_uri = format!(
        "/extracurriculars/{}/members?semesterId={}",
        Uuid::new_v4(),
        fx.sem_id
    );
    let (s_missing, _) = app
        .bearer(Method::GET, &missing_uri, "read-only", None)
        .await?;
    let (s_put_missing, _) = app
        .bearer(
            Method::PUT,
            &missing_uri,
            "manager",
            Some(json!({ "expectedEnrollmentIds":[], "enrollmentIds": [] })),
        )
        .await?;
    let (s_put_read, _) = app
        .bearer(
            Method::PUT,
            &uri,
            "read-only",
            Some(json!({ "expectedEnrollmentIds":[], "enrollmentIds": [] })),
        )
        .await?;
    let too_many: Vec<Uuid> = (0..2001).map(|_| Uuid::new_v4()).collect();
    let (s_too_many, _) = app
        .bearer(
            Method::PUT,
            &uri,
            "manager",
            Some(json!({ "expectedEnrollmentIds":[], "enrollmentIds": too_many })),
        )
        .await?;
    assert_eq!(
        (s_missing, s_put_missing, s_put_read, s_too_many),
        (
            StatusCode::NOT_FOUND,
            StatusCode::NOT_FOUND,
            StatusCode::FORBIDDEN,
            StatusCode::BAD_REQUEST,
        )
    );
    Ok(())
}

async fn assert_manager_and_super_admin_skip_employee(
    app: &TestApp,
    fx: &MembersFixture,
) -> Result<(Uuid, Uuid, Uuid, Uuid), Box<dyn std::error::Error>> {
    let uri_a = format!(
        "/extracurriculars/{}/members?semesterId={}",
        fx.extracurricular_a, fx.sem_id
    );
    let uri_other = format!(
        "/extracurriculars/{}/members?semesterId={}",
        fx.extracurricular_a, fx.other_sem
    );
    let (e1, e2, e3, e_other) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );

    let (st_mgr, b_mgr) = app
        .bearer(
            Method::PUT,
            &uri_a,
            "manager",
            Some(json!({ "expectedEnrollmentIds":[], "enrollmentIds": [e2, e1, e2] })),
        )
        .await?;
    assert_eq!(st_mgr, StatusCode::OK);
    let mut expected_12 = vec![e1, e2];
    expected_12.sort();
    assert_eq!(b_mgr["data"], json!(expected_12));
    assert_eq!(app.employee_lookup.call_count(), 0);

    let (st_sa, b_sa) = app
        .bearer(
            Method::PUT,
            &uri_other,
            "super-admin",
            Some(json!({ "expectedEnrollmentIds":[], "enrollmentIds": [e_other] })),
        )
        .await?;
    assert_eq!(st_sa, StatusCode::OK);
    assert_eq!(b_sa["data"], json!([e_other]));
    assert_eq!(app.employee_lookup.call_count(), 0);
    Ok((e1, e2, e3, e_other))
}

async fn assert_coach_own_and_denied_scopes(
    app: &TestApp,
    fx: &MembersFixture,
    e1: Uuid,
    e2: Uuid,
    e3: Uuid,
) -> TestResult {
    let uri_a = format!(
        "/extracurriculars/{}/members?semesterId={}",
        fx.extracurricular_a, fx.sem_id
    );
    let uri_b = format!(
        "/extracurriculars/{}/members?semesterId={}",
        fx.extracurricular_b, fx.sem_id
    );
    let uri_u = format!(
        "/extracurriculars/{}/members?semesterId={}",
        fx.extracurricular_unassigned, fx.sem_id
    );
    let (st_own, b_own) = app
        .bearer(
            Method::PUT,
            &uri_a,
            "coach-a",
            Some(json!({ "expectedEnrollmentIds":[e1,e2], "enrollmentIds": [e3, e1, e3] })),
        )
        .await?;
    assert_eq!(st_own, StatusCode::OK);
    let mut expected_13 = vec![e1, e3];
    expected_13.sort();
    assert_eq!(b_own["data"], json!(expected_13));
    assert_eq!(app.employee_lookup.call_count(), 1);

    let payload = json!({ "expectedEnrollmentIds":[], "enrollmentIds": [e1] });
    let (s1, _) = app
        .bearer(Method::PUT, &uri_b, "coach-a", Some(payload.clone()))
        .await?;
    let (s2, _) = app
        .bearer(Method::PUT, &uri_u, "coach-a", Some(payload.clone()))
        .await?;
    let (s3, _) = app
        .bearer(Method::PUT, &uri_u, "coach-orphan", Some(payload))
        .await?;
    assert_eq!([s1, s2, s3], [StatusCode::FORBIDDEN; 3]);
    Ok(())
}

async fn assert_coach_clearing_preserves_other_semester(
    app: &TestApp,
    fx: &MembersFixture,
    e1: Uuid,
    e_other: Uuid,
) -> TestResult {
    let uri_a = format!(
        "/extracurriculars/{}/members?semesterId={}",
        fx.extracurricular_a, fx.sem_id
    );
    let (st_clear, b_clear) = app
        .bearer(
            Method::PUT,
            &uri_a,
            "coach-a",
            Some(json!({ "expectedEnrollmentIds":[e1], "enrollmentIds": [] })),
        )
        .await?;
    assert_eq!(st_clear, StatusCode::OK);
    assert_eq!(b_clear["data"], json!([]));

    let (st_kept, b_kept) = app
        .bearer(
            Method::GET,
            &format!(
                "/extracurriculars/{}/members?semesterId={}",
                fx.extracurricular_a, fx.other_sem
            ),
            "read-only",
            None,
        )
        .await?;
    assert_eq!(st_kept, StatusCode::OK);
    assert_eq!(b_kept["data"], json!([e_other]));
    Ok(())
}

async fn assert_employee_503_fail_closed(
    app: &TestApp,
    fx: &MembersFixture,
    e1: Uuid,
    e3: Uuid,
) -> TestResult {
    let uri_a = format!(
        "/extracurriculars/{}/members?semesterId={}",
        fx.extracurricular_a, fx.sem_id
    );
    app.employee_lookup.set_fail_503(true);
    let (st_coach, _) = app
        .bearer(
            Method::PUT,
            &uri_a,
            "coach-a",
            Some(json!({ "expectedEnrollmentIds":[e1,e3], "enrollmentIds": [e1] })),
        )
        .await?;
    let calls_after_coach = app.employee_lookup.call_count();
    let (st_sa, b_sa) = app
        .bearer(
            Method::PUT,
            &uri_a,
            "super-admin",
            Some(json!({ "expectedEnrollmentIds":[e1,e3], "enrollmentIds": [e1] })),
        )
        .await?;
    let (st_mgr, b_mgr) = app
        .bearer(
            Method::PUT,
            &uri_a,
            "manager",
            Some(json!({ "expectedEnrollmentIds":[e1], "enrollmentIds": [e1] })),
        )
        .await?;
    app.employee_lookup.set_fail_503(false);

    assert_eq!(
        (st_coach, st_sa, st_mgr),
        (
            StatusCode::SERVICE_UNAVAILABLE,
            StatusCode::OK,
            StatusCode::OK,
        )
    );
    assert_eq!(
        (&b_sa["data"], &b_mgr["data"]),
        (&json!([e1]), &json!([e1]))
    );
    assert_eq!(app.employee_lookup.call_count(), calls_after_coach);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn extracurricular_members_authz_matrix(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    let fx = setup_members_fixture(&app, &pool).await?;
    assert_get_members_authz(&app, &fx).await?;
    assert_members_guards(&app, &fx).await?;
    let (e1, e2, e3, e_other) = assert_manager_and_super_admin_skip_employee(&app, &fx).await?;
    assert_coach_own_and_denied_scopes(&app, &fx, e1, e2, e3).await?;
    assert_employee_503_fail_closed(&app, &fx, e1, e3).await?;
    assert_coach_clearing_preserves_other_semester(&app, &fx, e1, e_other).await
}

struct AchievementFixture {
    sem_id: Uuid,
    other_sem: Uuid,
    field_active: Uuid,
    field_inactive: Uuid,
    field_deleted: Uuid,
    level_active: Uuid,
    level_inactive: Uuid,
    level_deleted: Uuid,
}

async fn grant_achievement_identities(app: &TestApp) {
    app.identity.grant("none", &[]).await;
    app.identity.grant("ach-read", &["achievements.read"]).await;
    app.identity
        .grant("ach-create", &["achievements.create"])
        .await;
    app.identity
        .grant(
            "ach-all",
            &[
                "achievements.read",
                "achievements.create",
                "achievements.update",
                "achievements.delete",
            ],
        )
        .await;
}

async fn setup_achievement_fixture(
    app: &TestApp,
    pool: &PgPool,
) -> Result<AchievementFixture, sqlx::Error> {
    grant_achievement_identities(app).await;
    let field_active: Uuid =
        sqlx::query_scalar("SELECT id FROM competition_fields WHERE name = 'Akademik' LIMIT 1")
            .fetch_one(pool)
            .await?;
    let field_inactive: Uuid = sqlx::query_scalar(
        "INSERT INTO competition_fields (name, is_active) VALUES ('Nonaktif Field', false) RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let field_deleted: Uuid = sqlx::query_scalar(
        "INSERT INTO competition_fields (name, deleted_at) VALUES ('Deleted Field', now()) RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let level_active: Uuid =
        sqlx::query_scalar("SELECT id FROM competition_levels WHERE name = 'Provinsi' LIMIT 1")
            .fetch_one(pool)
            .await?;
    let level_inactive: Uuid = sqlx::query_scalar(
        "INSERT INTO competition_levels (name, is_active) VALUES ('Nonaktif Level', false) RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let level_deleted: Uuid = sqlx::query_scalar(
        "INSERT INTO competition_levels (name, deleted_at) VALUES ('Deleted Level', now()) RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    Ok(AchievementFixture {
        sem_id: Uuid::new_v4(),
        other_sem: Uuid::new_v4(),
        field_active,
        field_inactive,
        field_deleted,
        level_active,
        level_inactive,
        level_deleted,
    })
}

async fn assert_achievement_authz(app: &TestApp, fx: &AchievementFixture) -> TestResult {
    let list_uri = format!("/achievements?semesterId={}", fx.sem_id);
    let item_uri = format!("/achievements/{}", Uuid::new_v4());
    let sample =
        json!({ "enrollmentId": Uuid::new_v4(), "semesterId": fx.sem_id, "name": "Juara" });
    let (s1, _) = send_json(&app.router, Method::GET, &list_uri, None, None, None).await?;
    let (s2, _) = send_json(
        &app.router,
        Method::POST,
        "/achievements/by-enrollments",
        None,
        None,
        Some(json!({ "semesterId": fx.sem_id, "enrollmentIds": [] })),
    )
    .await?;
    let (s3, _) = app.bearer(Method::GET, &list_uri, "none", None).await?;
    let (s4, _) = app
        .bearer(
            Method::POST,
            "/achievements",
            "ach-read",
            Some(sample.clone()),
        )
        .await?;
    let (s5, _) = app
        .bearer(Method::PATCH, &item_uri, "ach-create", Some(sample))
        .await?;
    let (s6, _) = app
        .bearer(Method::DELETE, &item_uri, "ach-create", None)
        .await?;
    assert_eq!(
        (s1, s2, s3, s4, s5, s6),
        (
            StatusCode::UNAUTHORIZED,
            StatusCode::UNAUTHORIZED,
            StatusCode::FORBIDDEN,
            StatusCode::FORBIDDEN,
            StatusCode::FORBIDDEN,
            StatusCode::FORBIDDEN,
        )
    );
    Ok(())
}

async fn assert_achievement_bad_inputs(app: &TestApp, fx: &AchievementFixture) -> TestResult {
    let e1 = Uuid::new_v4();
    let bad_payloads = [
        json!({ "enrollmentId": e1, "semesterId": fx.sem_id, "name": "   " }),
        json!({ "enrollmentId": e1, "semesterId": fx.sem_id, "name": "X".repeat(151) }),
        json!({ "enrollmentId": e1, "semesterId": fx.sem_id, "name": "Ok", "rank": "R".repeat(51) }),
        json!({ "enrollmentId": e1, "semesterId": fx.sem_id, "name": "Ok", "achievedOn": "not-a-date" }),
        json!({ "enrollmentId": e1, "semesterId": fx.sem_id, "name": "Ok", "fieldId": Uuid::new_v4() }),
        json!({ "enrollmentId": e1, "semesterId": fx.sem_id, "name": "Ok", "fieldId": fx.field_inactive }),
        json!({ "enrollmentId": e1, "semesterId": fx.sem_id, "name": "Ok", "fieldId": fx.field_deleted }),
        json!({ "enrollmentId": e1, "semesterId": fx.sem_id, "name": "Ok", "levelId": Uuid::new_v4() }),
        json!({ "enrollmentId": e1, "semesterId": fx.sem_id, "name": "Ok", "levelId": fx.level_inactive }),
        json!({ "enrollmentId": e1, "semesterId": fx.sem_id, "name": "Ok", "levelId": fx.level_deleted }),
    ];
    for payload in bad_payloads {
        let (st, _) = app
            .bearer(Method::POST, "/achievements", "ach-all", Some(payload))
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }
    Ok(())
}

async fn seed_achievements(
    app: &TestApp,
    fx: &AchievementFixture,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let (e1, e2) = (Uuid::new_v4(), Uuid::new_v4());
    let payloads = [
        json!({
            "enrollmentId": e1,
            "semesterId": fx.sem_id,
            "name": "  Olimpiade Matematika  ",
            "fieldId": fx.field_active,
            "levelId": fx.level_active,
            "rank": "  Juara 1  ",
            "achievedOn": "2026-10-15"
        }),
        json!({
            "enrollmentId": e2,
            "semesterId": fx.sem_id,
            "name": "Beta Lomba",
            "fieldId": fx.field_active,
            "levelId": fx.level_active,
            "achievedOn": "2026-11-20T00:00:00Z"
        }),
        json!({
            "enrollmentId": e1,
            "semesterId": fx.sem_id,
            "name": "Alpha Lomba",
            "achievedOn": "2026-11-20"
        }),
        json!({
            "enrollmentId": e1,
            "semesterId": fx.sem_id,
            "name": "Tanpa Tanggal",
            "rank": "   "
        }),
        json!({
            "enrollmentId": e1,
            "semesterId": fx.other_sem,
            "name": "Semester Lain"
        }),
    ];
    for payload in payloads {
        let (st, _) = app
            .bearer(Method::POST, "/achievements", "ach-all", Some(payload))
            .await?;
        assert_eq!(st, StatusCode::NO_CONTENT);
    }
    Ok(e1)
}

async fn verify_achievement_list_order(
    app: &TestApp,
    fx: &AchievementFixture,
) -> Result<(Uuid, Uuid), Box<dyn std::error::Error>> {
    let (st, body) = app
        .bearer(
            Method::GET,
            &format!("/achievements?semesterId={}", fx.sem_id),
            "ach-read",
            None,
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    let rows = body["data"].as_array().ok_or("achievements")?;
    assert_eq!(rows.len(), 4);
    assert_eq!(
        (
            &rows[0]["name"],
            &rows[0]["achievedOn"],
            &rows[1]["name"],
            &rows[1]["achievedOn"]
        ),
        (
            &json!("Alpha Lomba"),
            &json!("2026-11-20"),
            &json!("Beta Lomba"),
            &json!("2026-11-20")
        )
    );
    assert_eq!(
        (
            &rows[2]["name"],
            &rows[2]["fieldName"],
            &rows[2]["levelName"],
            &rows[2]["rank"]
        ),
        (
            &json!("Olimpiade Matematika"),
            &json!("Akademik"),
            &json!("Provinsi"),
            &json!("Juara 1")
        )
    );
    assert_eq!(
        (&rows[3]["name"], &rows[3]["achievedOn"], &rows[3]["rank"]),
        (&json!("Tanpa Tanggal"), &Value::Null, &Value::Null)
    );
    Ok((parse_uuid(&rows[0]["id"])?, parse_uuid(&rows[2]["id"])?))
}

async fn assert_achievements_by_enrollments(
    app: &TestApp,
    fx: &AchievementFixture,
    e1: Uuid,
) -> TestResult {
    let (st_empty, b_empty) = app
        .internal(
            Method::POST,
            "/achievements/by-enrollments",
            Some(json!({ "semesterId": fx.sem_id, "enrollmentIds": [] })),
        )
        .await?;
    assert_eq!(st_empty, StatusCode::OK);
    assert_eq!(b_empty["data"], json!([]));

    let too_many: Vec<Uuid> = (0..2001).map(|_| Uuid::new_v4()).collect();
    let (st_over, _) = app
        .internal(
            Method::POST,
            "/achievements/by-enrollments",
            Some(json!({ "semesterId": fx.sem_id, "enrollmentIds": too_many })),
        )
        .await?;
    assert_eq!(st_over, StatusCode::BAD_REQUEST);

    let (st_by, b_by) = app
        .internal(
            Method::POST,
            "/achievements/by-enrollments",
            Some(json!({ "semesterId": fx.sem_id, "enrollmentIds": [e1, e1] })),
        )
        .await?;
    assert_eq!(st_by, StatusCode::OK);
    let rows = b_by["data"].as_array().ok_or("by rows")?;
    assert_eq!(rows.len(), 3);
    assert_eq!(
        (&rows[0]["name"], &rows[1]["name"], &rows[2]["name"]),
        (
            &json!("Alpha Lomba"),
            &json!("Olimpiade Matematika"),
            &json!("Tanpa Tanggal"),
        )
    );
    Ok(())
}

async fn assert_achievement_patch(
    app: &TestApp,
    fx: &AchievementFixture,
    e1: Uuid,
    id_math: Uuid,
) -> TestResult {
    let math_uri = format!("/achievements/{id_math}");
    let (s_bad, _) = app
        .bearer(
            Method::PATCH,
            &math_uri,
            "ach-all",
            Some(json!({
                "enrollmentId": e1,
                "semesterId": fx.sem_id,
                "name": "Bad",
                "fieldId": fx.field_inactive
            })),
        )
        .await?;
    let (s_ok, _) = app
        .bearer(
            Method::PATCH,
            &math_uri,
            "ach-all",
            Some(json!({
                "enrollmentId": e1,
                "semesterId": fx.sem_id,
                "name": "Olimpiade Sains",
                "fieldId": fx.field_active,
                "levelId": fx.level_active,
                "rank": "Juara 2",
                "achievedOn": "2026-12-01"
            })),
        )
        .await?;
    assert_eq!(
        (s_bad, s_ok),
        (StatusCode::BAD_REQUEST, StatusCode::NO_CONTENT)
    );
    Ok(())
}

async fn assert_achievement_delete(
    app: &TestApp,
    fx: &AchievementFixture,
    e1: Uuid,
    id_alpha: Uuid,
) -> TestResult {
    let alpha_uri = format!("/achievements/{id_alpha}");
    let (s_del, _) = app
        .bearer(Method::DELETE, &alpha_uri, "ach-all", None)
        .await?;
    let (s_del2, _) = app
        .bearer(Method::DELETE, &alpha_uri, "ach-all", None)
        .await?;
    let (s_ghost, _) = app
        .bearer(
            Method::PATCH,
            &alpha_uri,
            "ach-all",
            Some(json!({ "enrollmentId": e1, "semesterId": fx.sem_id, "name": "Ghost" })),
        )
        .await?;
    assert_eq!(
        (s_del, s_del2, s_ghost),
        (
            StatusCode::NO_CONTENT,
            StatusCode::NOT_FOUND,
            StatusCode::NOT_FOUND,
        )
    );
    Ok(())
}

async fn assert_achievement_final_state(
    app: &TestApp,
    fx: &AchievementFixture,
    e1: Uuid,
) -> TestResult {
    let (st, body) = app
        .internal(
            Method::POST,
            "/achievements/by-enrollments",
            Some(json!({ "semesterId": fx.sem_id, "enrollmentIds": [e1] })),
        )
        .await?;
    assert_eq!(st, StatusCode::OK);
    let rows = body["data"].as_array().ok_or("final rows")?;
    assert_eq!(rows.len(), 2);
    assert_eq!(
        (&rows[0]["name"], &rows[0]["rank"], &rows[0]["achievedOn"]),
        (
            &json!("Olimpiade Sains"),
            &json!("Juara 2"),
            &json!("2026-12-01")
        )
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn achievements_crud_and_by_enrollments(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool.clone());
    let fx = setup_achievement_fixture(&app, &pool).await?;
    assert_achievement_authz(&app, &fx).await?;
    assert_achievement_bad_inputs(&app, &fx).await?;
    let e1 = seed_achievements(&app, &fx).await?;
    let (id_alpha, id_math) = verify_achievement_list_order(&app, &fx).await?;
    assert_achievements_by_enrollments(&app, &fx, e1).await?;
    assert_achievement_patch(&app, &fx, e1, id_math).await?;
    assert_achievement_delete(&app, &fx, e1, id_alpha).await?;
    assert_achievement_final_state(&app, &fx, e1).await
}

#[test]
fn extracurriculars_and_achievements_openapi_registers_all_twelve_operations() {
    let mut doc = utoipa::openapi::OpenApi::default();
    academic_service::modules::merge_openapi(&mut doc);

    let eks_root = doc.paths.paths.get("/extracurriculars");
    assert!(eks_root.is_some_and(|p| p.get.is_some() && p.post.is_some()));
    let eks_rosters = doc.paths.paths.get("/extracurriculars/rosters");
    assert!(eks_rosters.is_some_and(|p| p.get.is_some()));
    let eks_id = doc.paths.paths.get("/extracurriculars/{id}");
    assert!(eks_id.is_some_and(|p| p.patch.is_some() && p.delete.is_some()));
    let eks_members = doc.paths.paths.get("/extracurriculars/{id}/members");
    assert!(eks_members.is_some_and(|p| p.get.is_some() && p.put.is_some()));

    let ach_root = doc.paths.paths.get("/achievements");
    assert!(ach_root.is_some_and(|p| p.get.is_some() && p.post.is_some()));
    let ach_by = doc.paths.paths.get("/achievements/by-enrollments");
    assert!(ach_by.is_some_and(|p| p.post.is_some()));
    let ach_id = doc.paths.paths.get("/achievements/{id}");
    assert!(ach_id.is_some_and(|p| p.patch.is_some() && p.delete.is_some()));
}
