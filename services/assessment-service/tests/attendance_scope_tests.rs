mod common;
#[path = "homeroom_http_tests/helpers.rs"]
mod helpers;

use assessment_service::clients::academic_lookup::TeachingAssignmentDetail;
use axum::Router;
use axum::http::{Method, StatusCode};
use common::{MockIdentityPort, TestResult, send_json};
use helpers::{
    HomeroomWorld, TestCtx, make_classroom, make_enrollment, register_semester, setup_app,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;
use wiremock::matchers::{path, path_regex};
use wiremock::{Mock, Request, ResponseTemplate};

const READ: &str = "attendances.read";
const MANAGE: &str = "attendances.manage";
const PEOPLE: [(&str, &[&str]); 6] = [
    ("homeroom", &[READ, MANAGE]),
    ("teacher", &[READ]),
    ("stranger", &[READ, MANAGE]),
    ("no-employee", &[READ, MANAGE]),
    ("principal", &[READ, "attendances.read-all"]),
    (
        "operator",
        &[
            READ,
            MANAGE,
            "attendances.read-all",
            "attendances.manage-all",
        ],
    ),
];
const DATE: &str = "2026-08-12";

struct School {
    ctx: TestCtx,
    pool: PgPool,
    semester: Uuid,
    rooms: [Uuid; 3],
    pupils: [Uuid; 3],
    records: [Uuid; 3],
}

fn assignment(employee: Uuid, classroom: Uuid, semester: Uuid) -> TeachingAssignmentDetail {
    TeachingAssignmentDetail {
        id: Uuid::new_v4(),
        employee_id: employee,
        classroom_id: classroom,
        subject_id: Uuid::new_v4(),
        semester_id: semester,
        subject_code: None,
        subject_name: "Fikih".to_owned(),
        classroom_code: "VII-B".to_owned(),
        classroom_name: None,
        classroom_grade_id: Uuid::new_v4(),
        classroom_academic_year_id: Uuid::new_v4(),
        passing_score: None,
        employee_user_id: None,
    }
}

async fn answer_enrollments(ctx: &TestCtx, world: &HomeroomWorld) {
    let rows: Vec<Value> = world.enrollments.values().map(|row| json!(row)).collect();
    let by_id = world.enrollments.clone();
    Mock::given(path("/student-enrollments/search"))
        .respond_with(move |request: &Request| {
            let asked: Value = serde_json::from_slice(&request.body).unwrap_or(Value::Null);
            let wanted = &asked["classroomId"];
            let found: Vec<&Value> = rows
                .iter()
                .filter(|row| wanted.is_null() || row["classroomId"] == *wanted)
                .collect();
            ResponseTemplate::new(200).set_body_json(json!({ "data": found }))
        })
        .with_priority(1)
        .mount(&ctx.server)
        .await;
    Mock::given(path_regex("^/student-enrollments/summary/"))
        .respond_with(move |request: &Request| {
            let id = request.url.path().rsplit('/').next().unwrap_or_default();
            let found = id.parse().ok().and_then(|id: Uuid| by_id.get(&id));
            ResponseTemplate::new(200).set_body_json(json!({ "data": found }))
        })
        .with_priority(1)
        .mount(&ctx.server)
        .await;
    Mock::given(path("/student-enrollments/count-active"))
        .respond_with(|request: &Request| {
            let asked: Value = serde_json::from_slice(&request.body).unwrap_or(Value::Null);
            let count = asked["ids"].as_array().map_or(0, Vec::len);
            ResponseTemplate::new(200).set_body_json(json!({ "data": { "count": count } }))
        })
        .with_priority(1)
        .mount(&ctx.server)
        .await;
}

fn people(world: &mut HomeroomWorld, semester: Uuid, rooms: [Uuid; 3]) -> MockIdentityPort {
    let mut identity = MockIdentityPort::new();
    for (token, permissions) in PEOPLE {
        let (user, employee) = (Uuid::new_v4(), Uuid::new_v4());
        identity = identity.with_user(token, user, permissions);
        if token != "no-employee" {
            world.employee_by_user.insert(user, employee);
        }
        if token == "homeroom" {
            let (_, supervised) = make_classroom(rooms[0], "VII-A", "VII-A", Uuid::new_v4());
            world
                .supervised_by_employee
                .insert((employee, semester), vec![supervised]);
        }
        if ["homeroom", "teacher"].contains(&token) {
            let taught = assignment(employee, rooms[1], semester);
            world.teaching_assignments.insert(taught.id, taught);
        }
    }
    identity
}

async fn school(pool: PgPool) -> Result<School, Box<dyn std::error::Error>> {
    let (semester, year) = (Uuid::new_v4(), Uuid::new_v4());
    let rooms = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
    let mut world = HomeroomWorld::default();
    register_semester(&mut world, semester, year, "Ganjil", true);
    let mut pupils = Vec::new();
    let mut records = Vec::new();
    for (room, code) in rooms.into_iter().zip(["VII-A", "VII-B", "VII-C"]) {
        let (detail, summary) = make_classroom(room, code, code, Uuid::new_v4());
        world.classrooms.insert(room, detail);
        world
            .academic_year_classrooms
            .entry(year)
            .or_default()
            .push(summary);
        let pupil = Uuid::new_v4();
        let row = make_enrollment(pupil, room, semester, Uuid::new_v4(), code, "101");
        world.enrollments.insert(pupil, row);
        pupils.push(pupil);
        let record: Uuid = sqlx::query_scalar(
            "INSERT INTO attendances (enrollment_id, date, status) \
             VALUES ($1, $2::date, 'PRESENT') RETURNING id",
        )
        .bind(pupil)
        .bind(DATE)
        .fetch_one(&pool)
        .await?;
        records.push(record);
    }
    let identity = people(&mut world, semester, rooms);
    let ctx = setup_app(pool.clone(), world.clone(), identity).await?;
    answer_enrollments(&ctx, &world).await;
    Ok(School {
        ctx,
        pool,
        semester,
        rooms,
        pupils: pupils.try_into().map_err(|_| "three pupils")?,
        records: records.try_into().map_err(|_| "three records")?,
    })
}

async fn ask(
    app: &Router,
    uri: &str,
    token: &str,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_json(app, Method::GET, uri, Some(token), None, None).await
}

#[sqlx::test(migrations = "./migrations")]
async fn everyone_reads_the_attendance_of_the_own_classes_only(pool: PgPool) -> TestResult {
    let school = school(pool).await?;
    let term = format!("semesterId={}", school.semester);
    for (token, allowed) in [
        ("homeroom", [true, true, false]),
        ("teacher", [false, true, false]),
        ("stranger", [false; 3]),
        ("no-employee", [false; 3]),
        ("principal", [true; 3]),
        ("operator", [true; 3]),
    ] {
        for (index, may_read) in allowed.into_iter().enumerate() {
            let room = school.rooms[index];
            for uri in [
                format!("/attendances?classroomId={room}&{term}"),
                format!("/attendances?enrollmentId={}", school.pupils[index]),
                format!("/attendances/{}", school.records[index]),
                format!("/attendances/recap?classroomIds={room}&{term}"),
                format!("/attendances/recap/trend?classroomIds={room}&{term}"),
                format!("/attendances/suggestions?classroomId={room}&{term}&date={DATE}"),
            ] {
                let (status, body) = ask(&school.ctx.app, &uri, token).await?;
                if may_read {
                    assert_eq!(status, StatusCode::OK, "{token} {uri} {body}");
                } else {
                    assert_eq!(status, StatusCode::FORBIDDEN, "{token} {uri}");
                    assert_eq!(body["code"], "CLASS_TEACHERS_ONLY", "{token} {uri}");
                }
            }
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_list_without_a_class_or_with_one_foreign_class_is_refused(pool: PgPool) -> TestResult {
    let school = school(pool).await?;
    let [own, taught, foreign] = school.rooms;
    let term = format!("semesterId={}", school.semester);
    for uri in [
        "/attendances".to_owned(),
        format!("/attendances?{term}"),
        format!("/attendances?classroomId={own}"),
        format!("/attendances?enrollmentId={}", Uuid::new_v4()),
        format!("/attendances/recap?classroomIds={own},{foreign}&{term}"),
        format!("/attendances/recap/trend?classroomIds={foreign},{own}&{term}"),
    ] {
        let (status, _) = ask(&school.ctx.app, &uri, "homeroom").await?;
        assert_eq!(status, StatusCode::FORBIDDEN, "{uri}");
    }
    let (status, _) = ask(&school.ctx.app, "/attendances", "operator").await?;
    assert_eq!(status, StatusCode::OK);
    let both = format!("/attendances/recap?classroomIds={own},{taught}&{term}");
    let (status, _) = ask(&school.ctx.app, &both, "homeroom").await?;
    assert_eq!(status, StatusCode::OK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_homeroom_teacher_records_the_own_class_only(pool: PgPool) -> TestResult {
    let school = school(pool).await?;
    let [own, taught, foreign] = school.pupils;
    for (token, pupils, code) in [
        ("homeroom", vec![taught], "HOMEROOM_TEACHER_ONLY"),
        ("homeroom", vec![own, foreign], "HOMEROOM_TEACHER_ONLY"),
        ("stranger", vec![own], "HOMEROOM_TEACHER_ONLY"),
        ("no-employee", vec![own], "HOMEROOM_TEACHER_ONLY"),
        ("teacher", vec![taught], "FORBIDDEN"),
        ("principal", vec![own], "FORBIDDEN"),
    ] {
        let (status, body) = record(&school, token, &pupils).await?;
        assert_eq!(status, StatusCode::FORBIDDEN, "{token}");
        assert_eq!(body["code"], code, "{token}");
    }
    assert_eq!(sick_pupils(&school.pool).await?, 0);

    let (status, body) = record(&school, "homeroom", &[own]).await?;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(sick_pupils(&school.pool).await?, 1);
    let (status, body) = record(&school, "operator", &[own, taught, foreign]).await?;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(sick_pupils(&school.pool).await?, 3);
    Ok(())
}

async fn record(
    school: &School,
    token: &str,
    pupils: &[Uuid],
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let records: Vec<Value> = pupils
        .iter()
        .map(|id| json!({ "enrollmentId": id, "status": "SICK" }))
        .collect();
    let body = json!({ "date": DATE, "records": records });
    let uri = "/attendances/bulk";
    send_json(
        &school.ctx.app,
        Method::POST,
        uri,
        Some(token),
        None,
        Some(body),
    )
    .await
}

async fn sick_pupils(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query_scalar("SELECT COUNT(*) FROM attendances WHERE status = 'SICK'")
        .fetch_one(pool)
        .await
}

#[sqlx::test(migrations = "./migrations")]
async fn the_class_list_says_which_classes_may_be_recorded(pool: PgPool) -> TestResult {
    let school = school(pool).await?;
    for (token, expected) in [
        ("homeroom", &[("VII-A", true), ("VII-B", false)][..]),
        ("teacher", &[("VII-B", false)][..]),
        ("stranger", &[][..]),
        ("no-employee", &[][..]),
        (
            "principal",
            &[("VII-A", false), ("VII-B", false), ("VII-C", false)][..],
        ),
        (
            "operator",
            &[("VII-A", true), ("VII-B", true), ("VII-C", true)][..],
        ),
    ] {
        for uri in [
            "/attendances/classrooms".to_owned(),
            format!("/attendances/classrooms?semesterId={}", school.semester),
        ] {
            let (status, body) = ask(&school.ctx.app, &uri, token).await?;
            assert_eq!(status, StatusCode::OK, "{token} {body}");
            let found: Vec<(&str, bool)> = body["data"]
                .as_array()
                .ok_or("no classes")?
                .iter()
                .filter_map(|room| Some((room["code"].as_str()?, room["canManage"].as_bool()?)))
                .collect();
            assert_eq!(found, expected, "{token}");
        }
    }
    Ok(())
}
