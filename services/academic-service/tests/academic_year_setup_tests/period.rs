use super::{Method, PgPool, Setup, StatusCode, TestResult, Uuid, Value, assign, json, setup};

struct Period {
    fx: Setup,
    current: Uuid,
    next: Uuid,
}

async fn periods(pool: &PgPool) -> Result<Period, sqlx::Error> {
    let fx = setup(pool).await?;
    fx.app
        .identity
        .grant(
            "staff",
            &[
                "classrooms.read",
                "classrooms.create",
                "classrooms.update",
                "schedules.read",
                "schedules.update",
            ],
        )
        .await;
    sqlx::query("UPDATE academic_years SET is_active=true WHERE id=$1")
        .bind(fx.source)
        .execute(pool)
        .await?;
    sqlx::query("UPDATE semesters SET is_active=(id=$1), start_date=CASE WHEN id=$2 THEN DATE '2099-07-01' ELSE DATE '2001-07-01' END")
        .bind(fx.last).bind(fx.destination).execute(pool).await?;
    let (current,next) = sqlx::query_as("SELECT a.id,b.id FROM classrooms a JOIN classrooms b ON a.code=b.code WHERE a.code='A' AND a.academic_year_id=$1 AND b.academic_year_id=$2")
        .bind(fx.source).bind(fx.target).fetch_one(pool).await?;
    Ok(Period { fx, current, next })
}

async fn lessons(pool: &PgPool, fx: &Setup) -> Result<(Uuid, Uuid, Uuid), sqlx::Error> {
    let slot:Uuid=sqlx::query_scalar("WITH t AS (INSERT INTO time_slot_types(code,name,is_lesson) VALUES ('LESSON','Lesson',true) RETURNING id)
        INSERT INTO time_slots(type_id,name,start_time,end_time,\"order\") SELECT id,'First','07:00','07:40',1 FROM t RETURNING id").fetch_one(pool).await?;
    let current = assign(pool, fx.last, "A", "Math", 1).await?;
    let next = assign(pool, fx.destination, "A", "Math", 1).await?;
    sqlx::query("INSERT INTO schedules(teaching_assignment_id,time_slot_id,day) VALUES ($1,$3,'MONDAY'),($2,$3,'MONDAY')").bind(current).bind(next).bind(slot).execute(pool).await?;
    Ok((slot, current, next))
}

#[sqlx::test(migrations = "./migrations")]
async fn reads_selected_and_default_semesters(pool: PgPool) -> TestResult {
    let Period { fx, current, next } = periods(&pool).await?;
    let (_, a, b) = lessons(&pool, &fx).await?;
    for (class, query, expected) in [
        (current, String::new(), a),
        (next, format!("?semesterId={}", fx.destination), b),
    ] {
        let (status, body) = fx
            .app
            .bearer(
                Method::GET,
                &format!("/schedules/by-classroom/{class}{query}"),
                "staff",
                None,
            )
            .await?;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"][0]["teachingAssignmentId"], json!(expected));
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn replaces_only_the_upcoming_day_for_a_repeated_class_code(pool: PgPool) -> TestResult {
    let Period { fx, next, .. } = periods(&pool).await?;
    let (slot, current, old) = lessons(&pool, &fx).await?;
    let new = assign(&pool, fx.destination, "A", "Art", 2).await?;
    let subject: Uuid =
        sqlx::query_scalar("SELECT subject_id FROM teaching_assignments WHERE id=$1")
            .bind(new)
            .fetch_one(&pool)
            .await?;
    let (status,body)=fx.app.bearer(Method::PUT,&format!("/schedules/by-classroom/{next}/batch"),"staff",Some(json!({"day":"MONDAY","semesterId":fx.destination,"lessons":[{"timeSlotId":slot,"subjectId":subject,"teachingAssignmentId":new}]}))).await?;
    assert_eq!(status, StatusCode::OK, "{body}");
    let rows: Vec<Uuid> = sqlx::query_scalar(
        "SELECT teaching_assignment_id FROM schedules WHERE deleted_at IS NULL AND day='MONDAY'",
    )
    .fetch_all(&pool)
    .await?;
    assert_eq!(rows.len(), 2);
    assert!(rows.contains(&current) && rows.contains(&new) && !rows.contains(&old));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn refuses_invalid_periods_without_clearing_a_day(pool: PgPool) -> TestResult {
    let Period { fx, current, next } = periods(&pool).await?;
    lessons(&pool, &fx).await?;
    let mut results = Vec::new();
    for (class, semester) in [
        (current, Some(Uuid::new_v4())),
        (current, Some(fx.destination)),
        (current, Some(fx.first)),
        (next, None),
    ] {
        let mut request = json!({"day":"MONDAY","lessons":[]});
        if let Some(id) = semester {
            request["semesterId"] = json!(id);
        }
        let (status, body) = fx
            .app
            .bearer(
                Method::PUT,
                &format!("/schedules/by-classroom/{class}/batch"),
                "staff",
                Some(request),
            )
            .await?;
        results.push((status, body["code"].clone()));
    }
    assert_eq!(
        results,
        [
            "SEMESTER_NOT_FOUND",
            "CLASSROOM_AND_SEMESTER_YEAR_DIFFER",
            "SCHEDULE_SEMESTER_LOCKED",
            "CLASSROOM_NOT_IN_ACTIVE_YEAR"
        ]
        .map(|code| (StatusCode::BAD_REQUEST, json!(code)))
    );
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM schedules WHERE deleted_at IS NULL")
        .fetch_one(&pool)
        .await?;
    assert_eq!(count, 2);
    Ok(())
}

async fn supervisor(
    pool: &PgPool,
    class: Uuid,
    semester: Uuid,
    employee: u128,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar("INSERT INTO classroom_supervisors(classroom_id,semester_id,employee_id) VALUES ($1,$2,$3) RETURNING id").bind(class).bind(semester).bind(Uuid::from_u128(employee)).fetch_one(pool).await
}

#[sqlx::test(migrations = "./migrations")]
async fn picks_active_then_first_semester_per_class_year(pool: PgPool) -> TestResult {
    let Period { fx, current, next } = periods(&pool).await?;
    supervisor(&pool, current, fx.first, 1).await?;
    supervisor(&pool, current, fx.last, 2).await?;
    supervisor(&pool, next, fx.destination, 1).await?;
    let second =
        sqlx::query_scalar("SELECT id FROM semesters WHERE academic_year_id=$1 AND id<>$2")
            .bind(fx.target)
            .bind(fx.destination)
            .fetch_one(&pool)
            .await?;
    supervisor(&pool, next, second, 2).await?;
    for (year, employee) in [(fx.source, 2), (fx.target, 1)] {
        let (status, body) = fx
            .app
            .bearer(
                Method::GET,
                &format!("/classrooms?academicYearId={year}"),
                "staff",
                None,
            )
            .await?;
        assert_eq!(status, StatusCode::OK);
        let teachers = &body["data"][0]["classroomSupervisors"];
        assert_eq!(teachers[0]["employeeId"], json!(Uuid::from_u128(employee)));
        assert_eq!(teachers.as_array().map(Vec::len), Some(1));
    }
    Ok(())
}

async fn reject_pair(fx: &Setup, method: Method, url: &str, payload: Value) -> TestResult {
    let (status, body) = fx.app.bearer(method, url, "staff", Some(payload)).await?;
    assert_eq!(
        (status, &body["code"]),
        (
            StatusCode::BAD_REQUEST,
            &json!("CLASSROOM_AND_SEMESTER_YEAR_DIFFER")
        ),
        "{url}"
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn rejects_cross_year_role_creation(pool: PgPool) -> TestResult {
    let Period { fx, next, .. } = periods(&pool).await?;
    let mut payload = json!({"classroomId":next,"semesterId":fx.last});
    reject_pair(&fx, Method::POST, "/classroom-structures", payload.clone()).await?;
    payload["employeeId"] = json!(Uuid::from_u128(1));
    reject_pair(&fx, Method::POST, "/classroom-supervisors", payload).await?;
    let empty:bool=sqlx::query_scalar("SELECT NOT EXISTS(SELECT 1 FROM classroom_supervisors) AND NOT EXISTS(SELECT 1 FROM classroom_structures)").fetch_one(&pool).await?;
    assert!(empty);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn rejects_cross_year_role_patches(pool: PgPool) -> TestResult {
    let Period { fx, current, next } = periods(&pool).await?;
    let teacher = supervisor(&pool, current, fx.last, 1).await?;
    let officers: Uuid = sqlx::query_scalar(
        "INSERT INTO classroom_structures(classroom_id,semester_id) VALUES ($1,$2) RETURNING id",
    )
    .bind(current)
    .bind(fx.last)
    .fetch_one(&pool)
    .await?;
    for url in [
        format!("/classroom-supervisors/{teacher}"),
        format!("/classroom-structures/{officers}"),
    ] {
        for patch in [
            json!({"classroomId":next}),
            json!({"semesterId":fx.destination}),
        ] {
            reject_pair(&fx, Method::PATCH, &url, patch).await?;
        }
    }
    let rows:Vec<(Uuid,Uuid)>=sqlx::query_as("SELECT classroom_id,semester_id FROM classroom_structures UNION ALL SELECT classroom_id,semester_id FROM classroom_supervisors").fetch_all(&pool).await?;
    assert_eq!(rows, [(current, fx.last); 2]);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn allows_replacing_the_teacher_on_an_unchanged_legacy_pair(pool: PgPool) -> TestResult {
    let Period { fx, next, .. } = periods(&pool).await?;
    let teacher = supervisor(&pool, next, fx.last, 1).await?;
    let employee = Uuid::from_u128(2);
    let (status, body) = fx
        .app
        .bearer(
            Method::PATCH,
            &format!("/classroom-supervisors/{teacher}"),
            "staff",
            Some(json!({"classroomId":next,"semesterId":fx.last,"employeeId":employee})),
        )
        .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["employeeId"], json!(employee));
    Ok(())
}
