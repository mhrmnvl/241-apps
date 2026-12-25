mod common;

use std::collections::BTreeSet;
use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::app::build_router;
use student_service::openapi::build_openapi_document;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use common::{MockIdentityPort, TestResult, build_single_server_state, sample_profile_summary};

const PERSONAL_KEYS: [&str; 5] = ["birthDate", "birthPlace", "email", "nik", "phone"];
const PARENT_NIK: &str = "3204010000030001";
const STUDENT_NIK: &str = "3204011204110001";

struct School {
    app: Router,
    student: Uuid,
    parent: Uuid,
    link: Uuid,
}

async fn mount_lookups(server: &MockServer, user_id: Uuid) {
    let mut profile = sample_profile_summary(user_id, "Ahmad Fauzi");
    profile.email = Some("ahmad@example.com".to_owned());
    for (endpoint, data) in [
        ("/profiles/by-ids", json!([profile])),
        ("/grades/by-ids", json!([])),
        ("/classrooms/by-ids", json!([])),
        ("/occupations/by-ids", json!([])),
        ("/educations/by-ids", json!([])),
    ] {
        Mock::given(method("POST"))
            .and(path(endpoint))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({ "statusCode": 200, "data": data })),
            )
            .mount(server)
            .await;
    }
}

impl School {
    async fn new(pool: PgPool, server: &MockServer) -> Result<Self, Box<dyn std::error::Error>> {
        let user_id = Uuid::new_v4();
        mount_lookups(server, user_id).await;
        let student: Uuid = sqlx::query_scalar(
            "INSERT INTO students (user_id, nis, nisn, status) \
             VALUES ($1, '241001', '0110000001', 'ACTIVE') RETURNING id",
        )
        .bind(user_id)
        .fetch_one(&pool)
        .await?;
        let parent: Uuid = sqlx::query_scalar(
            "INSERT INTO parents (name, nik, birth_place, birth_date, email, phone, occupation_id) \
             VALUES ('Mahmud', $1, 'Garut', DATE '1978-05-14', 'mahmud@example.com', \
                     '081234567890', gen_random_uuid()) RETURNING id",
        )
        .bind(PARENT_NIK)
        .fetch_one(&pool)
        .await?;
        let link: Uuid = sqlx::query_scalar(
            "INSERT INTO student_parents (student_id, parent_id, relation, is_primary) \
             VALUES ($1, $2, 'FATHER', true) RETURNING id",
        )
        .bind(student)
        .bind(parent)
        .fetch_one(&pool)
        .await?;
        let common = [
            "students.read",
            "students.update",
            "parents.read",
            "parents.update",
        ];
        let identities = MockIdentityPort::new()
            .with_user("staff", Uuid::new_v4(), &common)
            .with_user(
                "office",
                Uuid::new_v4(),
                &[common.as_slice(), &["students.read-personal"]].concat(),
            )
            .with_user("self", user_id, &["students.read-own"]);
        let state = build_single_server_state(pool, &server.uri(), Arc::new(identities))?;
        Ok(Self {
            app: build_router(state),
            student,
            parent,
            link,
        })
    }

    async fn send(
        &self,
        token: &str,
        verb: Method,
        uri: &str,
        body: Option<Value>,
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        let request = Request::builder()
            .method(verb)
            .uri(uri)
            .header("authorization", format!("Bearer {token}"))
            .header("content-type", "application/json")
            .body(body.map_or_else(Body::empty, |value| Body::from(value.to_string())))?;
        let response = self.app.clone().oneshot(request).await?;
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 2 * 1024 * 1024).await?;
        Ok((
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        ))
    }

    async fn get(&self, token: &str, uri: &str) -> Result<Value, Box<dyn std::error::Error>> {
        let (status, body) = self.send(token, Method::GET, uri, None).await?;
        assert_eq!(status, StatusCode::OK, "{uri}");
        Ok(body)
    }

    fn details(&self) -> [String; 3] {
        [
            format!("/students/{}", self.student),
            format!("/parents/{}", self.parent),
            format!("/student-parents/{}", self.link),
        ]
    }
}

fn personal_keys(value: &Value) -> BTreeSet<&str> {
    let mut found = BTreeSet::new();
    match value {
        Value::Array(items) => found.extend(items.iter().flat_map(personal_keys)),
        Value::Object(fields) => {
            for (key, inner) in fields {
                if PERSONAL_KEYS.contains(&key.as_str()) {
                    found.insert(key.as_str());
                }
                found.extend(personal_keys(inner));
            }
        }
        _ => {}
    }
    found
}

#[sqlx::test(migrations = "./migrations")]
async fn personal_data_needs_its_own_permission(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let school = School::new(pool, &server).await?;
    for uri in ["/students", "/parents", "/student-parents"] {
        let body = school.get("staff", uri).await?;
        assert_eq!(body["meta"]["total"], 1, "{uri}");
        assert!(personal_keys(&body).is_empty(), "{uri}: {body}");
    }
    for uri in school.details() {
        let body = school.get("staff", &uri).await?;
        assert!(personal_keys(&body).is_empty(), "{uri}: {body}");
        let body = school.get("office", &uri).await?;
        assert_eq!(personal_keys(&body), PERSONAL_KEYS.into(), "{uri}");
    }
    let own = school.get("self", "/students/me").await?;
    assert_eq!(own["data"]["personal"]["nik"], STUDENT_NIK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn lists_carry_personal_data_only_where_the_screen_shows_it(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let school = School::new(pool, &server).await?;
    let students = school.get("office", "/students").await?;
    assert!(personal_keys(&students).is_empty());
    let parents = school.get("office", "/parents").await?;
    assert_eq!(parents["data"][0]["personal"]["phone"], "081234567890");
    let links = school.get("office", "/student-parents").await?;
    assert_eq!(links["data"][0]["parent"]["personal"]["nik"], PARENT_NIK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_search_does_not_reveal_hidden_personal_data(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let school = School::new(pool, &server).await?;
    let searches = [
        ("/parents", PARENT_NIK),
        ("/parents", "mahmud@example.com"),
        ("/parents", "081234567890"),
        ("/student-parents", PARENT_NIK),
        ("/students", STUDENT_NIK),
    ];
    for (uri, text) in searches {
        let uri = format!("{uri}?search={text}");
        assert_eq!(
            school.get("staff", &uri).await?["meta"]["total"],
            0,
            "{uri}"
        );
    }
    for (uri, text) in &searches[..4] {
        let uri = format!("{uri}?search={text}");
        assert_eq!(
            school.get("office", &uri).await?["meta"]["total"],
            1,
            "{uri}"
        );
    }
    for uri in [
        "/parents?search=mahm",
        "/student-parents?search=mahm",
        "/students?search=fauz",
    ] {
        assert_eq!(school.get("staff", uri).await?["meta"]["total"], 1, "{uri}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_change_without_the_permission_keeps_and_hides_personal_data(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let school = School::new(pool, &server).await?;
    let [student, parent, link] = school.details();
    for (uri, change) in [
        (&student, json!({ "childOrder": 2 })),
        (&parent, json!({ "name": "Mahmud Hidayat" })),
        (&link, json!({ "isPrimary": true })),
    ] {
        let (status, body) = school
            .send("staff", Method::PATCH, uri, Some(change))
            .await?;
        assert_eq!(status, StatusCode::OK, "{uri}");
        assert!(personal_keys(&body).is_empty(), "{uri}: {body}");
    }
    let body = school.get("office", &parent).await?;
    assert_eq!(body["data"]["name"], "Mahmud Hidayat");
    assert_eq!(
        body["data"]["personal"],
        json!({
            "nik": PARENT_NIK, "birthPlace": "Garut", "birthDate": "1978-05-14",
            "email": "mahmud@example.com", "phone": "081234567890"
        })
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn an_export_needs_the_permission_for_personal_data(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let school = School::new(pool, &server).await?;
    for (token, expected) in [("staff", StatusCode::FORBIDDEN), ("office", StatusCode::OK)] {
        let (status, _) = school
            .send(token, Method::GET, "/students/export", None)
            .await?;
        assert_eq!(status, expected, "{token}");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn other_services_get_only_parents_with_a_phone_as_contacts(pool: PgPool) -> TestResult {
    let server = MockServer::start().await;
    let school = School::new(pool.clone(), &server).await?;
    sqlx::query(
        "WITH mother AS (
             INSERT INTO parents (name, nik, birth_place, birth_date, occupation_id)
             VALUES ('Siti', '3204010000000002', 'Garut', DATE '1980-02-01', gen_random_uuid())
             RETURNING id)
         INSERT INTO student_parents (student_id, parent_id, relation, is_primary)
         SELECT $1, mother.id, 'MOTHER', false FROM mother",
    )
    .bind(school.student)
    .execute(&pool)
    .await?;
    let request = Request::post("/students/personal-data/by-ids")
        .header("x-provisioning-token", common::PROVISIONING_TOKEN)
        .header("content-type", "application/json")
        .body(Body::from(json!({ "ids": [school.student] }).to_string()))?;
    let response = school.app.clone().oneshot(request).await?;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value = serde_json::from_slice(&to_bytes(response.into_body(), 65_536).await?)?;
    assert_eq!(body["data"][0]["mother"]["name"], "Siti");
    assert_eq!(
        body["data"][0]["parentContacts"],
        json!([{ "relation": "FATHER", "name": "Mahmud", "phone": "081234567890" }])
    );
    Ok(())
}

#[test]
fn only_the_personal_object_and_the_import_rows_hold_personal_fields() -> TestResult {
    let document = serde_json::to_value(build_openapi_document())?;
    let schemas = document["components"]["schemas"]
        .as_object()
        .ok_or("schemas missing")?;
    let holders: Vec<_> = schemas
        .iter()
        .filter(|(name, _)| !name.ends_with("Input"))
        .filter(|(_, schema)| !personal_keys(schema).is_empty())
        .map(|(name, _)| name.as_str())
        .collect();
    assert_eq!(
        holders,
        ["BulkImportStudentRowDto", "ParentContactDto", "PersonalDto"]
    );
    Ok(())
}
