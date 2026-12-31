#![allow(dead_code, reason = "shared across integration tests")]

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use sqlx::PgPool;
use student_service::app::build_router;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::matchers::{method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::common::{MockIdentityPort, RecordedAuditLog, build_single_server_state};

pub(crate) type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(crate) const FULL: usize = 0;
pub(crate) const OPEN: usize = 1;
pub(crate) const SOURCE: usize = 2;
pub(crate) const FIRST_FREE: usize = 3;
pub(crate) const NO_SEATS: usize = FIRST_FREE + ENTRIES.len();

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Entry {
    BulkCreate,
    Transfer,
    BulkTransfer,
    NewStudent,
    NewWithParents,
    ImportNew,
    ImportExisting,
    Admission,
    Promotion,
}

pub(crate) const ENTRIES: [Entry; 9] = [
    Entry::BulkCreate,
    Entry::Transfer,
    Entry::BulkTransfer,
    Entry::NewStudent,
    Entry::NewWithParents,
    Entry::ImportNew,
    Entry::ImportExisting,
    Entry::Admission,
    Entry::Promotion,
];

impl Entry {
    fn creates_account(self) -> bool {
        matches!(
            self,
            Self::NewStudent | Self::NewWithParents | Self::ImportNew
        )
    }

    pub(crate) fn needs_active_semester(self) -> bool {
        self.creates_account() || matches!(self, Self::ImportExisting | Self::Admission)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Room {
    pub id: Uuid,
    pub code: String,
    pub capacity: i32,
}

pub(crate) struct World {
    pub pool: PgPool,
    pub server: MockServer,
    pub app: Router,
    pub audit_log: Arc<RecordedAuditLog>,
    pub rooms: Vec<Room>,
    pub source_year: Uuid,
    pub target_year: Uuid,
    pub source_semester: Uuid,
    pub semester: Uuid,
}

#[derive(Debug)]
pub(crate) struct PlacementRequest {
    verb: Method,
    uri: String,
    body: Value,
}

pub(crate) fn ok(data: &Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({ "statusCode": 200, "data": data }))
}

fn semester_json(id: Uuid, year: Uuid) -> Value {
    json!({ "id": id, "academicYearId": year, "academicYearName": "2026/2027", "typeCode": "ODD", "isActive": true, "sequence": 1 })
}

pub(crate) fn profile_json() -> Value {
    json!({
        "id": Uuid::new_v4(), "userId": Uuid::new_v4(), "name": "Siswa", "nik": "3204011111111111",
        "gender": "MALE", "birthPlace": "Bandung", "birthDate": "2011-04-12"
    })
}

impl World {
    pub(crate) async fn start(pool: PgPool, has_active_semester: bool) -> TestResult<Self> {
        let server = MockServer::start().await;
        let identity = Arc::new(MockIdentityPort::new().with_user(
            "admin",
            Uuid::new_v4(),
            &[
                "students.create",
                "students.update",
                "enrollments.create",
                "enrollments.update",
                "semesters.create",
            ],
        ));
        let audit_log = RecordedAuditLog::shared();
        let mut state = build_single_server_state(pool.clone(), &server.uri(), identity)?;
        state.audit_log = audit_log.clone();
        let rooms = (0..=NO_SEATS)
            .map(|index| Room {
                id: Uuid::new_v4(),
                code: format!("8-R{index}"),
                capacity: match index {
                    OPEN | SOURCE => 30,
                    NO_SEATS => 0,
                    _ => 1,
                },
            })
            .collect();
        let world = Self {
            pool,
            server,
            app: build_router(state),
            audit_log,
            rooms,
            source_year: Uuid::new_v4(),
            target_year: Uuid::new_v4(),
            source_semester: Uuid::new_v4(),
            semester: Uuid::new_v4(),
        };
        world.mount_classes().await;
        world.mount_semesters(has_active_semester).await;
        world.mount_identity().await;
        let occupant = world.student().await?;
        world.enroll(occupant, FULL, world.semester).await?;
        Ok(world)
    }

    async fn mount_classes(&self) {
        let details: Vec<Value> = self
            .rooms
            .iter()
            .enumerate()
            .map(|(index, room)| {
                let is_source = index == SOURCE;
                json!({
                    "id": room.id,
                    "code": room.code,
                    "gradeId": Uuid::new_v4(),
                    "academicYearId": if is_source { self.source_year } else { self.target_year },
                    "capacity": room.capacity,
                    "gradeLevel": if is_source { 7 } else { 8 }
                })
            })
            .collect();
        let this_year: Vec<&Value> = details
            .iter()
            .filter(|detail| detail["academicYearId"] == json!(self.target_year))
            .collect();
        self.get("/classrooms/list", &json!(this_year)).await;
        self.get("/grades/active", &json!([])).await;
        Mock::given(method("POST"))
            .and(path("/classrooms/by-ids"))
            .respond_with(move |request: &wiremock::Request| {
                let body: Value = serde_json::from_slice(&request.body).unwrap_or_default();
                let ids = body["ids"].as_array().cloned().unwrap_or_default();
                let found: Vec<&Value> = details
                    .iter()
                    .filter(|detail| ids.contains(&detail["id"]))
                    .collect();
                ok(&json!(found))
            })
            .mount(&self.server)
            .await;
    }

    async fn mount_semesters(&self, has_active_semester: bool) {
        let target = semester_json(self.semester, self.target_year);
        let active = has_active_semester.then(|| target.clone());
        self.get("/semesters/active", &json!(active)).await;
        let year_path = "/semesters/by-academic-year";
        let target_path = format!("{year_path}/{}", self.target_year);
        self.get(&target_path, &json!([target])).await;
        let source = semester_json(self.source_semester, self.source_year);
        let source_path = format!("{year_path}/{}", self.source_year);
        self.get(&source_path, &json!([source])).await;
    }

    async fn mount_identity(&self) {
        for endpoint in ["/profiles/by-ids", "/semesters/by-ids", "/grades/by-ids"] {
            Mock::given(method("POST"))
                .and(path(endpoint))
                .respond_with(ok(&json!([])))
                .mount(&self.server)
                .await;
        }
        Mock::given(method("POST"))
            .and(path("/accounts"))
            .respond_with(|_: &wiremock::Request| ok(&json!({ "id": Uuid::new_v4() })))
            .mount(&self.server)
            .await;
        Mock::given(method("DELETE"))
            .and(path_regex("^/accounts/[^/]+(/take-back)?$"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&self.server)
            .await;
        Mock::given(method("POST"))
            .and(path_regex("^/accounts/[^/]+/roles$"))
            .respond_with(ok(&json!({})))
            .mount(&self.server)
            .await;
        Mock::given(method("PATCH"))
            .and(path_regex("^/accounts/[^/]+/profile$"))
            .respond_with(ok(&profile_json()))
            .mount(&self.server)
            .await;
    }

    pub(crate) async fn get(&self, endpoint: &str, data: &Value) {
        Mock::given(path(endpoint))
            .respond_with(ok(data))
            .mount(&self.server)
            .await;
    }

    pub(crate) async fn student(&self) -> TestResult<Uuid> {
        let digits = Uuid::new_v4().as_u128() % 10_000_000_000;
        Ok(sqlx::query_scalar(
            "INSERT INTO students (user_id, nis, nisn, status) VALUES ($1, $2, $2, 'ACTIVE') RETURNING id",
        )
        .bind(Uuid::new_v4())
        .bind(format!("{digits:010}"))
        .fetch_one(&self.pool)
        .await?)
    }

    pub(crate) async fn enroll(
        &self,
        student: Uuid,
        room: usize,
        semester: Uuid,
    ) -> TestResult<Uuid> {
        Ok(sqlx::query_scalar(
            "INSERT INTO student_enrollments (student_id, classroom_id, semester_id, status) \
             VALUES ($1, $2, $3, 'ACTIVE') RETURNING id",
        )
        .bind(student)
        .bind(self.rooms[room].id)
        .bind(semester)
        .fetch_one(&self.pool)
        .await?)
    }

    pub(crate) async fn snapshot(&self) -> TestResult<String> {
        Ok(sqlx::query_scalar(
            "SELECT concat( \
               (SELECT string_agg(concat(id, nis, nisn, grade_id), ',' ORDER BY id) FROM students), '|', \
               (SELECT string_agg(concat(id, classroom_id, semester_id, status, deleted_at), ',' ORDER BY id) \
                FROM student_enrollments), '|', (SELECT count(*) FROM parents))",
        )
        .fetch_one(&self.pool)
        .await?)
    }

    pub(crate) async fn occupancy(&self, room: usize) -> TestResult<i64> {
        Ok(sqlx::query_scalar(
            "SELECT count(*) FROM student_enrollments \
             WHERE classroom_id = $1 AND semester_id = $2 AND status = 'ACTIVE' AND deleted_at IS NULL",
        )
        .bind(self.rooms[room].id)
        .bind(self.semester)
        .fetch_one(&self.pool)
        .await?)
    }

    pub(crate) async fn identity_calls(&self, verb: &str, suffix: &str) -> usize {
        let requests = self.server.received_requests().await.unwrap_or_default();
        requests
            .iter()
            .filter(|request| request.method.as_str() == verb)
            .filter(|request| request.url.path().starts_with("/accounts"))
            .filter(|request| request.url.path().ends_with(suffix))
            .count()
    }

    pub(crate) fn promotion(&self, moves: &[(Uuid, Uuid)]) -> Value {
        let students: Vec<Value> = moves
            .iter()
            .map(|(student, target)| {
                json!({
                    "studentId": student,
                    "sourceClassroomId": self.rooms[SOURCE].id,
                    "targetClassroomId": target,
                    "action": "PROMOTE"
                })
            })
            .collect();
        json!({
            "sourceAcademicYearId": self.source_year,
            "targetAcademicYearId": self.target_year,
            "students": students
        })
    }

    pub(crate) async fn prepare(
        &self,
        entry: Entry,
        class: (Uuid, &str),
    ) -> TestResult<PlacementRequest> {
        let (uri, body) = match entry {
            Entry::BulkCreate | Entry::Transfer | Entry::BulkTransfer | Entry::Promotion => {
                self.registered_request(entry, class.0).await?
            }
            _ => self.person_request(entry, class).await?,
        };
        let verb = if entry == Entry::Transfer {
            Method::PATCH
        } else {
            Method::POST
        };
        Ok(PlacementRequest { verb, uri, body })
    }

    async fn registered_request(
        &self,
        entry: Entry,
        class_id: Uuid,
    ) -> TestResult<(String, Value)> {
        let student = self.student().await?;
        if entry == Entry::BulkCreate {
            let body = json!({ "enrollments": [{ "studentId": student, "classroomId": class_id, "semesterId": self.semester }] });
            return Ok(("/student-enrollments/bulk".to_owned(), body));
        }
        if entry == Entry::Promotion {
            self.enroll(student, SOURCE, self.source_semester).await?;
            let body = self.promotion(&[(student, class_id)]);
            return Ok(("/student-promotions".to_owned(), body));
        }
        let enrollment = self.enroll(student, OPEN, self.semester).await?;
        let uri = if entry == Entry::Transfer {
            format!("/student-enrollments/{enrollment}/transfer")
        } else {
            "/student-enrollments/bulk-transfer".to_owned()
        };
        let body = json!({ "enrollmentIds": [enrollment], "targetClassroomId": class_id });
        Ok((uri, body))
    }

    async fn person_request(
        &self,
        entry: Entry,
        class: (Uuid, &str),
    ) -> TestResult<(String, Value)> {
        let number = format!("{:010}", Uuid::new_v4().as_u128() % 10_000_000_000);
        let mut person = json!({
            "username": format!("u{number}"), "password": "SantriPass2026!", "name": "Siswa Baru",
            "nik": format!("320401{number}"), "gender": "MALE", "birthPlace": "Bandung",
            "birthDate": "2011-04-12", "nis": number, "nisn": number, "parents": [],
            "classroomId": class.0, "classroomCode": class.1
        });
        let uri = match entry {
            Entry::NewStudent => "/students",
            Entry::NewWithParents => "/students/with-relations",
            Entry::Admission => {
                person["profile"] = person.clone();
                person["userId"] = json!(Uuid::new_v4());
                person["gradeId"] = json!(Uuid::new_v4());
                "/students/enroll"
            }
            _ => {
                let mut item = json!({ "action": "update", "data": person });
                if entry == Entry::ImportExisting {
                    let student = self.student().await?;
                    self.enroll(student, OPEN, self.semester).await?;
                    item["existingId"] = json!(student);
                }
                person = json!({ "conflicts": [item] });
                "/students/bulk-import/resolve"
            }
        };
        Ok((uri.to_owned(), person))
    }

    pub(crate) async fn attempt(
        &self,
        request: &PlacementRequest,
    ) -> TestResult<Result<(), (u16, String)>> {
        let (status, body) = self
            .call(request.verb.clone(), &request.uri, &request.body)
            .await?;
        if !status.is_success() {
            let text = format!("{} {}", body["code"], body["data"]);
            return Ok(Err((status.as_u16(), text)));
        }
        Ok(body["data"]["errors"][0]
            .get("error")
            .map_or(Ok(()), |error| Err((0, error.to_string()))))
    }

    pub(crate) async fn post(&self, uri: &str, body: &Value) -> TestResult<(StatusCode, Value)> {
        self.call(Method::POST, uri, body).await
    }

    async fn call(&self, verb: Method, uri: &str, body: &Value) -> TestResult<(StatusCode, Value)> {
        let request = Request::builder()
            .method(verb)
            .uri(uri)
            .header("authorization", "Bearer admin")
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))?;
        self.send(request).await
    }

    pub(crate) async fn send(&self, request: Request<Body>) -> TestResult<(StatusCode, Value)> {
        let response = self.app.clone().oneshot(request).await?;
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 1024 * 1024).await?;
        Ok((status, serde_json::from_slice(&bytes).unwrap_or_default()))
    }
}
