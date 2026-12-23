mod common;
#[path = "report_cards_and_rapor_tests/helpers.rs"]
mod helpers;

use std::sync::{Arc, Mutex};

use assessment_service::platform::academic_lookup::SubjectNameRef;
use axum::http::StatusCode;
use common::{MockIdentityPort, TestResult};
use helpers::{
    ReportWorld, TestCtx, get, make_assignment, make_classroom, make_enrollment, make_profile,
    register_semester, seed_submission, setup_app,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Default, Clone)]
struct LogLines(Arc<Mutex<Vec<u8>>>);

impl LogLines {
    fn capture(&self) -> tracing::subscriber::DefaultGuard {
        let writer = self.clone();
        tracing::subscriber::set_default(
            tracing_subscriber::fmt()
                .with_ansi(false)
                .with_writer(move || writer.clone())
                .finish(),
        )
    }

    fn text(&self) -> String {
        self.0
            .lock()
            .map_or_default(|bytes| String::from_utf8_lossy(&bytes).into_owned())
    }
}

impl std::io::Write for LogLines {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if let Ok(mut lines) = self.0.lock() {
            lines.extend_from_slice(bytes);
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

struct OneStudent {
    world: ReportWorld,
    semester: Uuid,
    classroom: Uuid,
    assignment: Uuid,
    user: Uuid,
    enrollment: Uuid,
}

fn one_student() -> OneStudent {
    let mut world = ReportWorld::default();
    let [year, semester, grade, classroom, subject, assignment] = [(); 6].map(|()| Uuid::new_v4());
    let [student, user, enrollment] = [(); 3].map(|()| Uuid::new_v4());
    register_semester(&mut world, semester, year, "Ganjil", "2026/2027", true);
    world.classrooms.insert(
        classroom,
        make_classroom(classroom, "7A", "Kelas 7A", grade, 7, "Kelas 7"),
    );
    world.subjects.insert(
        subject,
        SubjectNameRef {
            id: subject,
            code: None,
            name: "Matematika".to_owned(),
        },
    );
    world.teaching_assignments.insert(
        assignment,
        make_assignment(
            assignment,
            classroom,
            subject,
            semester,
            (grade, year),
            "Matematika",
            Some(75),
        ),
    );
    world.enrollments.insert(
        enrollment,
        make_enrollment(
            enrollment, student, classroom, semester, user, "Ahmad", "1001",
        ),
    );
    world.student_by_user.insert(user, student);
    world
        .profiles
        .insert(user, make_profile(user, "Ahmad", "MALE"));
    OneStudent {
        world,
        semester,
        classroom,
        assignment,
        user,
        enrollment,
    }
}

async fn publish_with_stored_rapor(
    pool: &PgPool,
    stored: Option<Value>,
) -> Result<(TestCtx, Uuid, [String; 3]), Box<dyn std::error::Error>> {
    let OneStudent {
        world,
        semester,
        classroom,
        assignment,
        user,
        enrollment,
    } = one_student();
    seed_submission(pool, assignment, &[(enrollment, 90.0, None)]).await?;
    let card_id: Uuid = sqlx::query_scalar(
        "INSERT INTO report_cards (enrollment_id, total_average, is_published, rapor_snapshot) \
         VALUES ($1, 90, TRUE, $2) RETURNING id",
    )
    .bind(enrollment)
    .bind(stored)
    .fetch_one(pool)
    .await?;
    let paths = [
        format!(
            "/report-card-formats/classrooms/{classroom}/enrollments/{enrollment}/data?semesterId={semester}&part=rapor"
        ),
        format!("/student-report-cards/{card_id}/detail"),
        format!("/student-report-cards/me/{card_id}/detail"),
    ];
    let identity = MockIdentityPort::new()
        .with_user(
            "admin",
            Uuid::new_v4(),
            &[
                "report-cards.read",
                "homeroom-records.read",
                "homeroom-records.read-all",
            ],
        )
        .with_user("student", user, &["report-cards.read-own"]);
    let ctx = setup_app(pool.clone(), world, identity, None).await?;
    Ok((ctx, card_id, paths))
}

#[sqlx::test(migrations = "./migrations")]
async fn unreadable_stored_rapor_is_an_error_that_names_only_the_card(pool: PgPool) -> TestResult {
    let stored = json!({ "studentName": 7, "personality": "Siti Rahasia" });
    let (ctx, card_id, paths) = publish_with_stored_rapor(&pool, Some(stored)).await?;
    for (path, token) in paths.iter().zip(["admin", "admin", "student"]) {
        let log = LogLines::default();
        let guard = log.capture();
        let (status, body) = get(&ctx.app, path, Some(token)).await?;
        drop(guard);
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{path}");
        assert_eq!(body["code"], "INTERNAL_SERVER_ERROR");
        assert!(body["data"].is_null(), "{body}");
        let lines = log.text();
        assert!(lines.contains(&card_id.to_string()), "{lines}");
        assert!(!lines.contains("Siti Rahasia"), "{lines}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn published_card_without_stored_rapor_shows_live_grades(pool: PgPool) -> TestResult {
    let (ctx, _, paths) = publish_with_stored_rapor(&pool, None).await?;
    let (status, printed) = get(&ctx.app, &paths[0], Some("admin")).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(printed["data"]["students"][0]["isDraft"], false);
    assert_eq!(printed["data"]["students"][0]["average"], 90.0);
    for (path, token) in paths[1..].iter().zip(["admin", "student"]) {
        assert_eq!(get(&ctx.app, path, Some(token)).await?.0, StatusCode::OK);
    }
    Ok(())
}
