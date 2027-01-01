mod common;
#[path = "academic_year_setup_tests/period.rs"]
mod period;

use academic_service::clients::employee_lookup::EmployeeRef;
use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult, semester_types::insert_semester_type};
use serde_json::{Value, json};
use service_kit::profiles::NameProfile;
use sqlx::PgPool;
use uuid::Uuid;

const PERMISSIONS: &[&str] = &[
    "academic-years.update",
    "curricula.create",
    "curricula.update",
    "curriculum-subjects.create",
    "classrooms.create",
    "teaching-assignments.create",
    "schedules.update",
];

struct Setup {
    app: TestApp,
    source: Uuid,
    target: Uuid,
    first: Uuid,
    last: Uuid,
    destination: Uuid,
}

async fn semester(pool: &PgPool, year: Uuid, kind: Uuid) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO semesters (academic_year_id,type_id) VALUES ($1,$2) RETURNING id",
    )
    .bind(year)
    .bind(kind)
    .fetch_one(pool)
    .await
}

async fn setup(pool: &PgPool) -> Result<Setup, sqlx::Error> {
    let app = TestApp::new(pool.clone());
    app.identity.grant("editor", PERMISSIONS).await;
    let source = sqlx::query_scalar(
        "INSERT INTO academic_years (name,start_year) VALUES ('2026/2027',2026) RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let target = sqlx::query_scalar(
        "INSERT INTO academic_years (name,start_year) VALUES ('2027/2028',2027) RETURNING id",
    )
    .fetch_one(pool)
    .await?;
    let odd = insert_semester_type(pool, "Odd", 1).await?;
    let even = insert_semester_type(pool, "Even", 2).await?;
    let first = semester(pool, source, odd).await?;
    let last = semester(pool, source, even).await?;
    semester(pool, target, even).await?;
    let destination = semester(pool, target, odd).await?;
    sqlx::raw_sql("INSERT INTO grades (level,name) VALUES (7,'VII'),(8,'VIII');
        INSERT INTO classrooms (academic_year_id,grade_id,code,capacity)
        SELECT y.id,g.id,x.code,30 FROM academic_years y CROSS JOIN grades g
        CROSS JOIN (VALUES ('A'),('B'),('C')) x(code)
        WHERE g.level=7 AND (y.start_year=2026 OR x.code<>'C');
        INSERT INTO subjects(name) VALUES ('Math'),('Art'),('Music'),('Science'),('History'),('Geography');
        UPDATE subjects SET deleted_at=now() WHERE name='History';")
        .execute(pool).await?;
    add_people(&app).await;
    Ok(Setup {
        app,
        source,
        target,
        first,
        last,
        destination,
    })
}

async fn add_people(app: &TestApp) {
    for (index, name) in [(1, "Alice"), (2, "Bob"), (3, "Chris")] {
        let id = Uuid::from_u128(index);
        app.employee_lookup
            .insert(EmployeeRef {
                id,
                user_id: id,
                nip: None,
            })
            .await;
        app.profile_lookup
            .insert(NameProfile {
                avatar_storage_key: None,
                user_id: id,
                username: name.into(),
                name: name.into(),
                is_active: index != 3,
            })
            .await;
    }
}

impl Setup {
    async fn copy(
        &self,
        part: &str,
        preview: bool,
        status: StatusCode,
    ) -> Result<Value, Box<dyn std::error::Error>> {
        let (actual, body) = self
            .app
            .bearer(
                Method::POST,
                &format!("/academic-years/{}/setup/copies", self.target),
                "editor",
                Some(json!({"sourceAcademicYearId":self.source,"part":part,"isPreview":preview})),
            )
            .await?;
        assert_eq!(actual, status, "{body}");
        Ok(if status.is_success() {
            body["data"].clone()
        } else {
            body["code"].clone()
        })
    }

    async fn status(&self) -> Result<Value, Box<dyn std::error::Error>> {
        let (status, body) = self
            .app
            .bearer(
                Method::GET,
                &format!(
                    "/academic-years/{}/setup?sourceAcademicYearId={}",
                    self.target, self.source
                ),
                "editor",
                None,
            )
            .await?;
        assert_eq!(status, StatusCode::OK, "{body}");
        Ok(body["data"].clone())
    }

    async fn preview_then_copy(&self, part: &str) -> Result<Value, Box<dyn std::error::Error>> {
        let before = self.status().await?;
        let audit = self.app.audit_log.entries()?.len();
        let preview = self.copy(part, true, StatusCode::OK).await?;
        assert_eq!(self.status().await?, before);
        assert_eq!(self.app.audit_log.entries()?.len(), audit);
        assert_eq!(self.copy(part, false, StatusCode::OK).await?, preview);
        assert_eq!(self.app.audit_log.entries()?.len(), audit + 1);
        assert_eq!(self.copy(part, false, StatusCode::OK).await?["created"], 0);
        Ok(preview)
    }
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_year_setup_permissions_and_year_validation(pool: PgPool) -> TestResult {
    let fx = setup(&pool).await?;
    fx.app
        .identity
        .grant("editor", &["curricula.create", "curricula.update"])
        .await;
    for part in [
        "CURRICULA",
        "HOMEROOM_TEACHERS",
        "TEACHING_ASSIGNMENTS",
        "SCHEDULES",
    ] {
        for preview in [true, false] {
            fx.copy(part, preview, StatusCode::FORBIDDEN).await?;
        }
    }
    let uri = format!(
        "/academic-years/{}/setup?sourceAcademicYearId={}",
        fx.target, fx.source
    );
    assert_eq!(
        fx.app.bearer(Method::GET, &uri, "editor", None).await?.0,
        StatusCode::FORBIDDEN
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_year_setup_rejects_invalid_years_and_absent_target_semester(
    pool: PgPool,
) -> TestResult {
    let mut fx = setup(&pool).await?;
    let source = fx.source;
    fx.source = fx.target;
    assert_eq!(
        fx.copy("CURRICULA", true, StatusCode::BAD_REQUEST).await?,
        "SAME_SOURCE_AND_TARGET_YEAR"
    );
    fx.source = Uuid::new_v4();
    assert_eq!(
        fx.copy("CURRICULA", true, StatusCode::BAD_REQUEST).await?,
        "SOURCE_YEAR_NOT_FOUND"
    );
    fx.source = source;
    sqlx::query("UPDATE semesters SET deleted_at=now() WHERE academic_year_id=$1")
        .bind(fx.target)
        .execute(&pool)
        .await?;
    assert_eq!(
        fx.copy("SCHEDULES", false, StatusCode::NOT_FOUND).await?,
        "TARGET_SEMESTER_NOT_FOUND"
    );
    sqlx::query("UPDATE academic_years SET deleted_at=now() WHERE id=$1")
        .bind(fx.target)
        .execute(&pool)
        .await?;
    assert_eq!(
        fx.copy("CURRICULA", false, StatusCode::BAD_REQUEST).await?,
        "TARGET_YEAR_NOT_FOUND"
    );
    assert!(fx.app.audit_log.entries()?.is_empty());
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_year_setup_counts_and_student_outage(pool: PgPool) -> TestResult {
    let fx = setup(&pool).await?;
    fx.app
        .student_lookup
        .set_semester_enrollments(fx.first, 250)
        .await;
    fx.app
        .student_lookup
        .set_semester_enrollments(fx.last, 240)
        .await;
    fx.app
        .student_lookup
        .set_semester_enrollments(fx.destination, 180)
        .await;
    let status = fx.status().await?;
    assert_eq!(status["enrollments"], json!({"source":240,"target":180}));
    assert_eq!(
        status["classrooms"],
        json!({"source":3,"target":2,"missing":1})
    );
    assert_eq!(status["semesters"]["missing"], 0);
    assert_eq!(status["gradesWithoutCurriculum"], 2);
    fx.app.student_lookup.set_fail_503(true);
    let mut down = fx.status().await?;
    assert!(down["enrollments"].is_null());
    down["enrollments"] = status["enrollments"].clone();
    assert_eq!(down, status);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_year_setup_curriculum_merge_keeps_existing_values(pool: PgPool) -> TestResult {
    let fx = setup(&pool).await?;
    sqlx::raw_sql("INSERT INTO curricula(academic_year_id,name)
        SELECT id,CASE WHEN start_year=2026 THEN 'Core' ELSE 'CORE' END FROM academic_years;
        INSERT INTO curricula(academic_year_id,name) SELECT id,'Extra' FROM academic_years WHERE start_year=2026;
        INSERT INTO curricula(academic_year_id,name) SELECT id,'Other' FROM academic_years WHERE start_year=2027;
        INSERT INTO curriculum_subjects(curriculum_id,subject_id,hours_per_week,passing_score)
        SELECT c.id,s.id,CASE WHEN c.name='CORE' THEN 2 ELSE 5 END, CASE WHEN c.name='CORE' THEN 70 ELSE 85 END
        FROM curricula c CROSS JOIN subjects s WHERE (c.name='Core' AND s.name IN ('Math','Art')) OR (c.name='CORE' AND s.name='Math');
        INSERT INTO grade_academic_years(grade_id,academic_year_id,curriculum_id)
        SELECT g.id,c.academic_year_id,c.id FROM grades g CROSS JOIN curricula c WHERE c.name='Core' OR (c.name='Other' AND g.level=7);")
        .execute(&pool).await?;
    assert_eq!(fx.status().await?["curriculumSubjects"]["missing"], 1);
    let result = fx.preview_then_copy("CURRICULA").await?;
    assert_eq!(result, json!({"created":3,"skipped":3,"refused":[]}));
    let rows:Vec<(String,i32,i32)>=sqlx::query_as("SELECT s.name,cs.hours_per_week,cs.passing_score FROM curriculum_subjects cs JOIN subjects s ON s.id=cs.subject_id JOIN curricula c ON c.id=cs.curriculum_id WHERE c.name='CORE' ORDER BY s.name").fetch_all(&pool).await?;
    assert_eq!(rows, vec![("Art".into(), 5, 85), ("Math".into(), 2, 70)]);
    let names:Vec<String>=sqlx::query_scalar("SELECT c.name FROM grade_academic_years a JOIN curricula c ON c.id=a.curriculum_id JOIN grades g ON g.id=a.grade_id WHERE a.academic_year_id=$1 ORDER BY g.level").bind(fx.target).fetch_all(&pool).await?;
    assert_eq!(names, ["Other", "CORE"]);
    assert_eq!(fx.status().await?["gradesWithoutCurriculum"], 0);
    Ok(())
}

async fn assign(
    pool: &PgPool,
    semester: Uuid,
    class: &str,
    subject: &str,
    teacher: u128,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("INSERT INTO teaching_assignments(semester_id,classroom_id,subject_id,employee_id,passing_score)
        SELECT sem.id,c.id,s.id,$4,87 FROM semesters sem JOIN classrooms c ON c.academic_year_id=sem.academic_year_id CROSS JOIN subjects s
        WHERE sem.id=$1 AND c.code=$2 AND s.name=$3 RETURNING id")
        .bind(semester).bind(class).bind(subject).bind(Uuid::from_u128(teacher)).fetch_one(pool).await
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_year_setup_assignment_reasons_and_passing_score(pool: PgPool) -> TestResult {
    let fx = setup(&pool).await?;
    assign(&pool, fx.first, "B", "Math", 1).await?;
    for (class, subject, teacher) in [
        ("A", "Math", 1),
        ("C", "Art", 1),
        ("A", "Music", 3),
        ("A", "History", 1),
        ("A", "Science", 2),
        ("B", "Art", 1),
    ] {
        assign(&pool, fx.last, class, subject, teacher).await?;
    }
    assign(&pool, fx.destination, "B", "Art", 2).await?;
    sqlx::raw_sql("INSERT INTO curricula(academic_year_id,name) SELECT id,'Core' FROM academic_years WHERE start_year=2027;
        INSERT INTO grade_academic_years(grade_id,academic_year_id,curriculum_id) SELECT g.id,c.academic_year_id,c.id FROM grades g CROSS JOIN curricula c WHERE g.level=7;
        INSERT INTO curriculum_subjects(curriculum_id,subject_id) SELECT c.id,s.id FROM curricula c CROSS JOIN subjects s WHERE s.name<>'Science';").execute(&pool).await?;
    let result = fx.preview_then_copy("TEACHING_ASSIGNMENTS").await?;
    assert_eq!(result["created"], 1);
    let refused = result["refused"].as_array().ok_or("missing refusals")?;
    assert_eq!(refused.len(), 5);
    for code in [
        "CLASSROOM_MISSING",
        "TEACHER_NOT_ACTIVE",
        "SUBJECT_DELETED",
        "SUBJECT_NOT_IN_CURRICULUM",
        "SUBJECT_HAS_TEACHER",
    ] {
        assert!(refused.iter().any(|r| r["reason"] == code), "{result}");
    }
    assert!(
        refused
            .iter()
            .any(|r| r["teacherName"] == "Chris" && r["subjectName"] == "Music")
    );
    let scores: Vec<i32> = sqlx::query_scalar(
        "SELECT passing_score FROM teaching_assignments WHERE semester_id=$1 AND employee_id=$2",
    )
    .bind(fx.destination)
    .bind(Uuid::from_u128(1))
    .fetch_all(&pool)
    .await?;
    assert_eq!(scores, [87]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_year_setup_parallel_homerooms_and_employee_outage(pool: PgPool) -> TestResult {
    let fx = setup(&pool).await?;
    for (semester, class, teacher) in [
        (fx.first, "A", 1),
        (fx.first, "B", 1),
        (fx.first, "C", 3),
        (fx.destination, "A", 2),
    ] {
        sqlx::query("INSERT INTO classroom_supervisors(classroom_id,employee_id,semester_id) SELECT c.id,$3,s.id FROM classrooms c JOIN semesters s ON s.academic_year_id=c.academic_year_id WHERE s.id=$1 AND c.code=$2")
            .bind(semester).bind(class).bind(Uuid::from_u128(teacher)).execute(&pool).await?;
    }
    fx.app.employee_lookup.set_fail_503(true);
    fx.copy("HOMEROOM_TEACHERS", false, StatusCode::SERVICE_UNAVAILABLE)
        .await?;
    assert_eq!(fx.status().await?["homeroomTeachers"]["target"], 1);
    fx.app.employee_lookup.set_fail_503(false);
    let preview = fx.copy("HOMEROOM_TEACHERS", true, StatusCode::OK).await?;
    assert_eq!(preview["refused"][0]["reason"], "CLASSROOM_MISSING");
    let (a, b) = tokio::try_join!(
        fx.copy("HOMEROOM_TEACHERS", false, StatusCode::OK),
        fx.copy("HOMEROOM_TEACHERS", false, StatusCode::OK)
    )?;
    assert!(a == preview || b == preview);
    assert_eq!(
        a["created"].as_i64().ok_or("created")? + b["created"].as_i64().ok_or("created")?,
        1
    );
    let teachers:Vec<Uuid>=sqlx::query_scalar("SELECT h.employee_id FROM classroom_supervisors h JOIN classrooms c ON c.id=h.classroom_id WHERE h.semester_id=$1 ORDER BY c.code").bind(fx.destination).fetch_all(&pool).await?;
    assert_eq!(teachers, [Uuid::from_u128(2), Uuid::from_u128(1)]);
    sqlx::query("INSERT INTO classrooms(academic_year_id,grade_id,code,capacity) SELECT $1,id,'C',30 FROM grades WHERE level=7")
        .bind(fx.target).execute(&pool).await?;
    let inactive = fx.copy("HOMEROOM_TEACHERS", false, StatusCode::OK).await?;
    assert_eq!(inactive["refused"][0]["reason"], "TEACHER_NOT_ACTIVE");
    assert_eq!(inactive["created"], 0);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn academic_year_setup_schedule_checks_earlier_inserts_and_new_teachers(
    pool: PgPool,
) -> TestResult {
    let fx = setup(&pool).await?;
    let slot:Uuid=sqlx::query_scalar("WITH t AS (INSERT INTO time_slot_types(code,name) VALUES ('LESSON','Lesson') RETURNING id)
        INSERT INTO time_slots(type_id,name,start_time,end_time,\"order\") SELECT id,'First','07:00','07:40',1 FROM t RETURNING id").fetch_one(&pool).await?;
    let a = assign(&pool, fx.first, "A", "Math", 1).await?;
    let b = assign(&pool, fx.first, "B", "Art", 2).await?;
    let missing = assign(&pool, fx.first, "A", "Science", 1).await?;
    let new = assign(&pool, fx.destination, "A", "Math", 2).await?;
    assign(&pool, fx.destination, "B", "Art", 2).await?;
    let busy = assign(&pool, fx.destination, "A", "Music", 1).await?;
    for (id, day) in [
        (a, "MONDAY"),
        (b, "MONDAY"),
        (a, "TUESDAY"),
        (busy, "TUESDAY"),
        (missing, "WEDNESDAY"),
    ] {
        sqlx::query("INSERT INTO schedules(teaching_assignment_id,time_slot_id,day,room) VALUES ($1,$2,$3,'101')").bind(id).bind(slot).bind(day).execute(&pool).await?;
    }
    let result = fx.preview_then_copy("SCHEDULES").await?;
    assert_eq!(result["created"], 1);
    let refused = result["refused"].as_array().ok_or("missing refusals")?;
    for code in ["ASSIGNMENT_MISSING", "CLASSROOM_BUSY", "TEACHER_BUSY"] {
        assert!(
            refused
                .iter()
                .any(|r| r["reason"] == code && r["lesson"] == "First"),
            "{result}"
        );
    }
    let room: String = sqlx::query_scalar(
        "SELECT room FROM schedules WHERE teaching_assignment_id=$1 AND day='MONDAY'",
    )
    .bind(new)
    .fetch_one(&pool)
    .await?;
    assert_eq!(room, "101");
    assert_eq!(fx.status().await?["schedules"]["missing"], 3);
    Ok(())
}
