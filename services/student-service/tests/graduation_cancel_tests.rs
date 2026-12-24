mod common;

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::modules::graduations;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use common::{MockIdentityPort, TestResult, build_single_server_state, sample_profile_summary};

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

struct School {
    app: Router,
    pool: PgPool,
    year: Uuid,
    student: Uuid,
    _server: MockServer,
}

impl School {
    async fn open(pool: PgPool) -> Outcome<Self> {
        let server = MockServer::start().await;
        let (year, user) = (Uuid::new_v4(), Uuid::new_v4());
        let years = json!([{ "id": year, "name": "2026/2027" }]);
        for (verb, route, data) in [
            ("GET", "/academic-years/active", years[0].clone()),
            ("POST", "/academic-years/by-ids", years),
            (
                "POST",
                "/profiles/batch",
                json!([sample_profile_summary(user, "Ahmad Fauzi")]),
            ),
        ] {
            Mock::given(method(verb))
                .and(path(route))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": data })))
                .mount(&server)
                .await;
        }
        let student = sqlx::query_scalar(
            "INSERT INTO students (user_id, nis, nisn, status) \
             VALUES ($1, '241001', '0091234567', 'ACTIVE') RETURNING id",
        )
        .bind(user)
        .fetch_one(&pool)
        .await?;
        sqlx::query(
            "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) \
             VALUES ($1, $2, $3, 'ACTIVE')",
        )
        .bind(student)
        .bind(Uuid::new_v4())
        .bind(Uuid::new_v4())
        .execute(&pool)
        .await?;
        let identity = MockIdentityPort::new().with_user(
            "admin",
            Uuid::new_v4(),
            &["graduations.create", "graduations.delete"],
        );
        let state = build_single_server_state(pool.clone(), &server.uri(), Arc::new(identity))?;
        Ok(Self {
            app: graduations::router()
                .merge(graduations::bulk_router())
                .with_state(state),
            pool,
            year,
            student,
            _server: server,
        })
    }

    async fn send(&self, verb: Method, uri: &str, body: &Value) -> Outcome<(StatusCode, Value)> {
        let request = Request::builder()
            .method(verb)
            .uri(uri)
            .header("authorization", "Bearer admin")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))?;
        let answer = self.app.clone().oneshot(request).await?;
        let status = answer.status();
        let bytes = to_bytes(answer.into_body(), 1024 * 1024).await?;
        Ok((status, serde_json::from_slice(&bytes).unwrap_or_default()))
    }

    async fn graduate(&self, certificate: &str) -> Outcome<(StatusCode, Value)> {
        let body = json!({
            "studentId": self.student,
            "academicYearId": self.year,
            "graduationDate": "2027-06-20",
            "certificateNo": certificate
        });
        self.send(Method::POST, "/student-graduations", &body).await
    }

    async fn graduate_in_bulk(&self) -> Outcome<Value> {
        let body = json!({ "students": [{ "studentId": self.student }] });
        let (status, answer) = self
            .send(Method::POST, "/student-graduations/bulk", &body)
            .await?;
        assert_eq!(status, StatusCode::CREATED);
        Ok(answer["data"].clone())
    }

    async fn cancel(&self) -> TestResult {
        let id: Uuid =
            sqlx::query_scalar("SELECT id FROM student_graduations WHERE deleted_at IS NULL")
                .fetch_one(&self.pool)
                .await?;
        let (status, _) = self
            .send(
                Method::DELETE,
                &format!("/student-graduations/{id}"),
                &Value::Null,
            )
            .await?;
        assert_eq!(status, StatusCode::NO_CONTENT);
        Ok(())
    }

    async fn statuses(&self) -> Outcome<(String, String, bool)> {
        Ok(sqlx::query_as(
            "SELECT s.status, e.status, e.ended_at IS NULL \
             FROM students s JOIN student_enrollments e ON e.student_id = s.id",
        )
        .fetch_one(&self.pool)
        .await?)
    }
}

fn studying() -> (String, String, bool) {
    ("ACTIVE".to_owned(), "ACTIVE".to_owned(), true)
}

fn graduated() -> (String, String, bool) {
    ("GRADUATED".to_owned(), "GRADUATED".to_owned(), false)
}

#[sqlx::test(migrations = "./migrations")]
async fn a_cancelled_graduation_returns_the_student_to_the_class(pool: PgPool) -> TestResult {
    let school = School::open(pool).await?;
    assert_eq!(school.graduate("DN-1").await?.0, StatusCode::CREATED);
    assert_eq!(school.statuses().await?, graduated());
    school.cancel().await?;
    assert_eq!(school.statuses().await?, studying());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_student_can_graduate_again_after_a_cancel(pool: PgPool) -> TestResult {
    let school = School::open(pool).await?;
    assert_eq!(school.graduate("DN-1").await?.0, StatusCode::CREATED);
    let (status, refusal) = school.graduate("DN-2").await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(refusal["code"], "DUPLICATE_GRADUATION");
    school.cancel().await?;

    let (status, answer) = school.graduate("DN-2").await?;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(answer["data"]["certificateNo"], "DN-2");
    assert_eq!(school.statuses().await?, graduated());
    school.cancel().await?;

    let result = school.graduate_in_bulk().await?;
    assert_eq!(
        (&result["graduated"], &result["skipped"]),
        (&json!(1), &json!(0))
    );
    assert_eq!(school.statuses().await?, graduated());
    let certificate: Option<String> =
        sqlx::query_scalar("SELECT certificate_no FROM student_graduations")
            .fetch_one(&school.pool)
            .await?;
    assert_eq!(certificate, None);

    let again = school.graduate_in_bulk().await?;
    assert_eq!(
        (&again["graduated"], &again["skipped"]),
        (&json!(0), &json!(1))
    );
    Ok(())
}
