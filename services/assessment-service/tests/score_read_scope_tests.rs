mod common;
#[path = "assessment_http_tests/helpers.rs"]
#[allow(dead_code, reason = "the score write tests use the rest")]
mod helpers;

use axum::http::StatusCode;
use common::{MockIdentityPort, TestResult};
use helpers::{
    PlatformWorld, TestCtx, full_identity, get, make_assignment, make_enrollment, setup_app,
};
use serde_json::Value;
use sqlx::PgPool;
use uuid::Uuid;

const READ: &str = "student-scores.read";

struct Fixture {
    ctx: TestCtx,
    classroom: Uuid,
    semester: Uuid,
    enrollment: Uuid,
    math_item: Uuid,
    arabic_item: Uuid,
    arabic_score: Uuid,
}

async fn seed_score(
    pool: &PgPool,
    assignment: Uuid,
    enrollment: Uuid,
    score: f64,
) -> Result<(Uuid, Uuid), sqlx::Error> {
    let item: Uuid = sqlx::query_scalar(
        "INSERT INTO assessment_items (teaching_assignment_id, name, type)
         VALUES ($1, 'Tugas', 'ASSIGNMENT') RETURNING id",
    )
    .bind(assignment)
    .fetch_one(pool)
    .await?;
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO student_scores (enrollment_id, assessment_item_id, score)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(enrollment)
    .bind(item)
    .bind(score)
    .fetch_one(pool)
    .await?;
    Ok((item, id))
}

const READERS: [(&str, &[&str]); 8] = [
    ("math", &[READ]),
    ("arabic", &[READ]),
    ("stranger", &[READ]),
    ("homeroom", &[READ, "homeroom-records.manage"]),
    ("supervisor-only", &[READ]),
    ("writer", &[READ, "student-scores.manage"]),
    ("no-employee", &[READ]),
    ("principal", &[READ, "student-scores.read-all"]),
];

fn people(classroom: Uuid, semester: Uuid) -> (PlatformWorld, MockIdentityPort, [Uuid; 2]) {
    let mut world = PlatformWorld::default();
    let mut identity = MockIdentityPort::new();
    let assignments = [Uuid::new_v4(), Uuid::new_v4()];
    for (index, (token, perms)) in READERS.into_iter().enumerate() {
        let (user, employee) = (Uuid::new_v4(), Uuid::new_v4());
        identity = full_identity(identity, token, user, perms);
        if !["no-employee", "principal"].contains(&token) {
            world.employee_by_user.insert(user, employee);
        }
        if ["homeroom", "supervisor-only"].contains(&token) {
            world.supervisors.insert((employee, classroom, semester));
        }
        if let Some(&id) = assignments.get(index) {
            let subject = Uuid::new_v4();
            let assignment = make_assignment(id, employee, user, classroom, subject, semester);
            world.assignments.insert(id, assignment);
        }
    }
    (world, identity, assignments)
}

async fn setup(pool: PgPool) -> Result<Fixture, Box<dyn std::error::Error>> {
    let (classroom, semester, enrollment) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (mut world, identity, [math, arabic]) = people(classroom, semester);
    let (student, user) = (Uuid::new_v4(), Uuid::new_v4());
    world.enrollments.insert(
        enrollment,
        make_enrollment(
            enrollment, student, user, classroom, semester, "Zaki", "ACTIVE",
        ),
    );
    let ctx = setup_app(pool, world, identity).await?;
    let (math_item, _) = seed_score(&ctx.pool, math, enrollment, 80.0).await?;
    let (arabic_item, arabic_score) = seed_score(&ctx.pool, arabic, enrollment, 90.0).await?;
    Ok(Fixture {
        ctx,
        classroom,
        semester,
        enrollment,
        math_item,
        arabic_item,
        arabic_score,
    })
}

async fn scores(
    fx: &Fixture,
    token: &str,
    query: &str,
) -> Result<Vec<f64>, Box<dyn std::error::Error>> {
    let (status, body) = get(&fx.ctx, &format!("/student-scores?{query}"), token).await?;
    if status == StatusCode::FORBIDDEN {
        assert_eq!(body["code"], "CLASS_TEACHERS_ONLY");
        return Ok(Vec::new());
    }
    assert_eq!(status, StatusCode::OK, "{token} {query}: {body}");
    let rows = body["data"].as_array().ok_or("rows")?;
    assert_eq!(body["meta"]["total"].as_u64(), Some(rows.len() as u64));
    let mut found: Vec<f64> = rows.iter().filter_map(|r| r["score"].as_f64()).collect();
    found.sort_by(f64::total_cmp);
    Ok(found)
}

#[sqlx::test(migrations = "./migrations")]
async fn a_score_list_holds_only_the_subjects_the_reader_may_see(pool: PgPool) -> TestResult {
    let fx = setup(pool).await?;
    let class = format!("classroomId={}&semesterId={}", fx.classroom, fx.semester);
    let pupil = format!("enrollmentId={}", fx.enrollment);
    for (token, expected) in [
        ("math", &[80.0][..]),
        ("arabic", &[90.0][..]),
        ("homeroom", &[80.0, 90.0][..]),
        ("principal", &[80.0, 90.0][..]),
        ("stranger", &[][..]),
        ("supervisor-only", &[][..]),
        ("writer", &[][..]),
        ("no-employee", &[][..]),
    ] {
        for query in [&class, &pupil] {
            assert_eq!(
                scores(&fx, token, query).await?,
                expected,
                "{token} {query}"
            );
        }
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_teacher_must_name_a_class_a_pupil_or_an_item(pool: PgPool) -> TestResult {
    let fx = setup(pool).await?;
    for query in [
        String::new(),
        format!("classroomId={}", fx.classroom),
        format!("semesterId={}", fx.semester),
        format!("classroomId={}&semesterId={}", Uuid::new_v4(), fx.semester),
        format!("enrollmentId={}", Uuid::new_v4()),
        format!("assessmentItemId={}", Uuid::new_v4()),
        format!("assessmentItemId={}", fx.arabic_item),
    ] {
        let (status, _) = get(&fx.ctx, &format!("/student-scores?{query}"), "math").await?;
        assert_eq!(status, StatusCode::FORBIDDEN, "{query}");
    }
    let own = format!("assessmentItemId={}", fx.math_item);
    assert_eq!(scores(&fx, "math", &own).await?, [80.0]);
    let conflict = format!("{own}&enrollmentId={}", Uuid::new_v4());
    assert_eq!(scores(&fx, "math", &conflict).await?, [0.0; 0]);
    assert_eq!(scores(&fx, "principal", "").await?, [80.0, 90.0]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_roster_and_a_single_score_follow_the_same_scope(pool: PgPool) -> TestResult {
    let fx = setup(pool).await?;
    for (token, expected) in [
        ("arabic", StatusCode::OK),
        ("homeroom", StatusCode::OK),
        ("principal", StatusCode::OK),
        ("math", StatusCode::FORBIDDEN),
        ("stranger", StatusCode::FORBIDDEN),
        ("no-employee", StatusCode::FORBIDDEN),
    ] {
        for uri in [
            format!("/student-scores/roster?assessmentItemId={}", fx.arabic_item),
            format!("/student-scores/{}", fx.arabic_score),
        ] {
            let (status, body) = get(&fx.ctx, &uri, token).await?;
            assert_eq!(status, expected, "{token} {uri}");
            if status == StatusCode::FORBIDDEN {
                assert_eq!(body["data"], Value::Null);
            }
        }
    }
    Ok(())
}
