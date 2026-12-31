mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult, send_json};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

struct School {
    app: TestApp,
    pool: PgPool,
}

impl School {
    async fn new(pool: PgPool) -> Self {
        let app = TestApp::new(pool.clone());
        app.identity
            .grant(
                "staff",
                &["subjects.read", "subjects.create", "subjects.update"],
            )
            .await;
        app.identity.grant("reader", &["subjects.read"]).await;
        Self { app, pool }
    }

    async fn send(
        &self,
        method: Method,
        uri: &str,
        body: Value,
    ) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
        self.app.bearer(method, uri, "staff", Some(body)).await
    }

    async fn group(&self, name: &str) -> Result<Uuid, Box<dyn std::error::Error>> {
        let body = json!({ "name": name });
        let (status, created) = self.send(Method::POST, "/subject-groups", body).await?;
        assert_eq!(status, StatusCode::CREATED, "{created}");
        Ok(serde_json::from_value(created["data"]["id"].clone())?)
    }

    async fn subject(
        &self,
        name: &str,
        group_id: Option<Uuid>,
    ) -> Result<Uuid, Box<dyn std::error::Error>> {
        let body = json!({ "name": name, "groupId": group_id });
        let (status, created) = self.send(Method::POST, "/subjects", body).await?;
        assert_eq!(status, StatusCode::CREATED, "{created}");
        assert_eq!(created["data"]["groupId"], json!(group_id));
        Ok(serde_json::from_value(created["data"]["id"].clone())?)
    }

    async fn places(&self, ids: &[Uuid]) -> Result<Vec<Value>, Box<dyn std::error::Error>> {
        let (status, body) = self
            .app
            .internal(
                Method::POST,
                "/subject-layouts/by-subjects",
                Some(json!({ "ids": ids })),
            )
            .await?;
        assert_eq!(status, StatusCode::OK, "{body}");
        Ok(body["data"].as_array().cloned().unwrap_or_default())
    }
}

fn place(subject_id: Uuid, label: Option<&str>, order: i32) -> Value {
    json!({ "subjectId": subject_id, "parentLabel": label, "sortOrder": order })
}

#[sqlx::test(migrations = "./migrations")]
async fn a_new_subject_stands_last_and_a_group_keeps_its_subjects_together(
    pool: PgPool,
) -> TestResult {
    let school = School::new(pool).await;
    let arabic = school.subject("Bahasa Arab", None).await?;
    let religion = school.group("  Pendidikan Agama Islam ").await?;
    let math = school.subject("Matematika", None).await?;
    let fiqh = school.subject("Fikih", Some(religion)).await?;
    let creed = school.subject("Akidah Akhlak", Some(religion)).await?;

    let all = [arabic, math, fiqh, creed];
    let label = Some("Pendidikan Agama Islam");
    assert_eq!(
        school.places(&all).await?,
        [
            place(arabic, None, 1),
            place(fiqh, label, 2),
            place(creed, label, 3),
            place(math, None, 4),
        ]
    );

    let uri = format!("/subjects/{arabic}");
    let (status, moved) = school
        .send(Method::PATCH, &uri, json!({ "groupId": religion }))
        .await?;
    assert_eq!(status, StatusCode::OK, "{moved}");
    let renamed = json!({ "name": "Bahasa Arab Dasar", "groupId": religion });
    let (status, same) = school.send(Method::PATCH, &uri, renamed).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(same["data"]["sortOrder"], moved["data"]["sortOrder"]);
    assert_eq!(school.places(&[arabic]).await?, [place(arabic, label, 3)]);

    let (_, freed) = school
        .send(Method::PATCH, &uri, json!({ "groupId": null }))
        .await?;
    assert_eq!(freed["data"]["groupId"], Value::Null);
    assert_eq!(school.places(&[arabic]).await?, [place(arabic, None, 4)]);

    let unknown = json!({ "name": "Nahwu", "groupId": Uuid::new_v4() });
    let (status, refused) = school.send(Method::POST, "/subjects", unknown).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(refused["code"], "SUBJECT_GROUP_NOT_FOUND");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn staff_save_a_complete_order_and_an_old_one_is_refused(pool: PgPool) -> TestResult {
    let school = School::new(pool).await;
    let religion = school.group("Pendidikan Agama Islam").await?;
    let empty = school.group("Muatan Lokal").await?;
    let fiqh = school.subject("Fikih", Some(religion)).await?;
    let creed = school.subject("Akidah Akhlak", Some(religion)).await?;
    let math = school.subject("Matematika", None).await?;
    let blocks = json!([
        { "groupId": empty, "subjectIds": [] },
        { "groupId": null, "subjectIds": [math] },
        { "groupId": religion, "subjectIds": [creed, fiqh] },
    ]);
    let uri = "/subject-groups/order";
    let order = json!({ "blocks": blocks });
    let (status, _) = school.send(Method::PUT, uri, order.clone()).await?;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let label = Some("Pendidikan Agama Islam");
    let expected = [
        place(math, None, 1),
        place(creed, label, 2),
        place(fiqh, label, 3),
    ];
    assert_eq!(school.places(&[fiqh, math, creed]).await?, expected);
    let (_, groups) = school
        .app
        .bearer(Method::GET, "/subject-groups", "reader", None)
        .await?;
    assert_eq!(
        groups["data"],
        json!([
            { "id": empty, "name": "Muatan Lokal", "sortOrder": 1 },
            { "id": religion, "name": "Pendidikan Agama Islam", "sortOrder": 3 },
        ])
    );

    let added = school.subject("Prakarya", None).await?;
    let (status, refused) = school.send(Method::PUT, uri, order).await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(refused["code"], "SUBJECT_ORDER_CHANGED");
    let after = school.places(&[fiqh, math, creed, added]).await?;
    assert_eq!(after[..3], expected);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn subjects_added_at_the_same_moment_each_get_their_own_place(pool: PgPool) -> TestResult {
    let school = School::new(pool).await;
    let group = school.group("Muatan Lokal").await?;
    let add = |name: &'static str| school.subject(name, Some(group));
    let added = tokio::try_join!(add("A"), add("B"), add("C"), add("D"), add("E"), add("F"))?;
    let mut places: Vec<i32> =
        sqlx::query_scalar("SELECT sort_order FROM subjects WHERE group_id = $1")
            .bind(group)
            .fetch_all(&school.pool)
            .await?;
    places.sort_unstable();
    assert_eq!(places, [1, 2, 3, 4, 5, 6]);

    let ids = [added.5, added.4, added.3, added.2, added.1, added.0];
    let order = json!({ "blocks": [{ "groupId": group, "subjectIds": ids }] });
    let mut saved = Vec::new();
    for _time in ["first", "again"] {
        let (status, _) = school
            .send(Method::PUT, "/subject-groups/order", order.clone())
            .await?;
        assert_eq!(status, StatusCode::NO_CONTENT);
        saved.push(school.places(&ids).await?);
    }
    assert_eq!(saved[0], saved[1]);
    assert_eq!(saved[0][0], place(added.5, Some("Muatan Lokal"), 1));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_group_with_subjects_stays_and_its_name_is_used_once(pool: PgPool) -> TestResult {
    let school = School::new(pool).await;
    let local = school.group("Muatan Lokal").await?;
    let other = school.group("Peminatan").await?;
    let sundanese = school.subject("Bahasa Sunda", Some(local)).await?;

    let taken = json!({ "name": "muatan lokal" });
    let uri = format!("/subject-groups/{other}");
    for (method, path) in [
        (Method::POST, "/subject-groups"),
        (Method::PATCH, uri.as_str()),
    ] {
        let (status, refused) = school.send(method, path, taken.clone()).await?;
        assert_eq!(status, StatusCode::CONFLICT);
        assert_eq!(refused["code"], "DUPLICATE_SUBJECT_GROUP_NAME");
    }
    for name in ["  ", &"a".repeat(121)] {
        let body = json!({ "name": name });
        let (status, _) = school.send(Method::POST, "/subject-groups", body).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    let local_uri = format!("/subject-groups/{local}");
    let body = json!({ "name": "Mulok" });
    let (status, renamed) = school.send(Method::PATCH, &local_uri, body).await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(renamed["data"]["name"], "Mulok");

    let (status, refused) = school
        .app
        .bearer(Method::DELETE, &local_uri, "staff", None)
        .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(refused["code"], "SUBJECT_GROUP_IN_USE");

    sqlx::query("UPDATE subjects SET deleted_at = now() WHERE id = $1")
        .bind(sundanese)
        .execute(&school.pool)
        .await?;
    for expected in [StatusCode::NO_CONTENT, StatusCode::NOT_FOUND] {
        let (status, _) = school
            .app
            .bearer(Method::DELETE, &local_uri, "staff", None)
            .await?;
        assert_eq!(status, expected);
    }
    assert_eq!(
        school.places(&[sundanese]).await?,
        [place(sundanese, Some("Mulok"), 1)],
        "an old report card still finds the group of a deleted subject"
    );
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn only_the_right_of_the_old_order_page_changes_groups(pool: PgPool) -> TestResult {
    let school = School::new(pool).await;
    let id = school.group("Muatan Lokal").await?;
    let uri = format!("/subject-groups/{id}");
    let changes = [
        (
            Method::POST,
            "/subject-groups",
            Some(json!({ "name": "Baru" })),
        ),
        (Method::PATCH, &uri, Some(json!({ "name": "Baru" }))),
        (Method::DELETE, &uri, None),
        (
            Method::PUT,
            "/subject-groups/order",
            Some(json!({ "blocks": [] })),
        ),
    ];
    for (method, path, body) in changes {
        let (status, _) = school.app.bearer(method, path, "reader", body).await?;
        assert_eq!(status, StatusCode::FORBIDDEN, "{path}");
    }
    let body = Some(json!({ "ids": [] }));
    let uri = "/subject-layouts/by-subjects";
    let (status, _) = send_json(&school.app.router, Method::POST, uri, None, None, body).await?;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    Ok(())
}

async fn give_curriculum(
    pool: &PgPool,
    subject_ids: &[Uuid],
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let grade_id: Uuid = sqlx::query_scalar(
        "WITH g AS (INSERT INTO grades (level, name) VALUES (7, 'VII') RETURNING id),
              y AS (INSERT INTO academic_years (name, start_year, is_active)
                    VALUES ('2026/2027', 2026, true) RETURNING id),
              c AS (INSERT INTO curricula (academic_year_id, name, is_active)
                    SELECT id, 'Kurikulum Merdeka', true FROM y RETURNING id),
              s AS (INSERT INTO curriculum_subjects
                        (curriculum_id, subject_id, hours_per_week, passing_score)
                    SELECT c.id, subject_id, 2, 75 FROM c, UNNEST($1::uuid[]) AS t(subject_id)),
              l AS (INSERT INTO grade_academic_years (grade_id, academic_year_id, curriculum_id)
                    SELECT g.id, y.id, c.id FROM g, y, c)
         SELECT id FROM g",
    )
    .bind(subject_ids)
    .fetch_one(pool)
    .await?;
    Ok(grade_id)
}

#[sqlx::test(migrations = "./migrations")]
async fn older_programs_still_ask_the_order_of_a_grade(pool: PgPool) -> TestResult {
    let school = School::new(pool).await;
    let math = school.subject("Matematika", None).await?;
    let local = school.group("Muatan Lokal").await?;
    let sundanese = school.subject("Bahasa Sunda", Some(local)).await?;
    school.subject("Tidak Diajarkan", None).await?;
    let removed = school.subject("Mapel Lama", Some(local)).await?;
    let grade_id = give_curriculum(&school.pool, &[sundanese, removed, math]).await?;
    sqlx::query("UPDATE subjects SET deleted_at = now() WHERE id = $1")
        .bind(removed)
        .execute(&school.pool)
        .await?;

    for (grade, expected) in [
        (
            grade_id,
            json!([
                place(math, None, 1),
                place(sundanese, Some("Muatan Lokal"), 2)
            ]),
        ),
        (Uuid::new_v4(), json!([])),
    ] {
        let uri = format!("/subject-layouts/by-grade/{grade}");
        let (status, body) = school.app.internal(Method::GET, &uri, None).await?;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"], expected);
    }
    Ok(())
}
