use axum::http::{Method, StatusCode};
use jiff::{SignedDuration, Timestamp};
use portal_service::modules::{stories, works};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::harness::{Editor, STORY_EDITOR, TestResult, WORK_EDITOR, build_app, see, send};

struct Case {
    list: &'static str,
    public: &'static str,
    table: &'static str,
    permissions: &'static str,
    kinds: &'static [&'static str],
}

const CASES: [Case; 2] = [
    Case {
        list: "/portal/stories",
        public: "/portal/public/stories",
        table: "portal_stories",
        permissions: STORY_EDITOR,
        kinds: &["STUDENT", "PARENT", "ALUMNI"],
    },
    Case {
        list: "/portal/works",
        public: "/portal/public/works",
        table: "portal_works",
        permissions: WORK_EDITOR,
        kinds: &[
            "POEM",
            "CALLIGRAPHY",
            "SHORT_STORY",
            "SCIENCE_PROJECT",
            "DRAWING",
            "BOOK_REVIEW",
        ],
    },
];

fn item(kind: &str, body: &str) -> Value {
    json!({
        "kind": kind, "body": body, "name": "Aisyah", "detail": "Kelas VIII",
        "title": "Judul", "studentName": "Rafi", "className": "VIII"
    })
}

fn bodies(page: &Value) -> Vec<&str> {
    let items = page["data"].as_array().map_or(&[][..], Vec::as_slice);
    items
        .iter()
        .filter_map(|item| item["body"].as_str())
        .collect()
}

async fn set_published(pool: &PgPool, table: &str, id: &str, at: &str) -> TestResult {
    let sql = format!("UPDATE {table} SET published_at = $2::timestamptz WHERE id = $1::uuid");
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(id)
        .bind(at)
        .execute(pool)
        .await?;
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn counts_and_pages_hold_only_published_items(pool: PgPool) -> TestResult {
    let app = build_app(pool)?;
    for case in &CASES {
        let editor = Editor {
            app: &app,
            list: case.list,
            permissions: case.permissions,
        };
        let empty = see(&app, case.public).await?;
        assert_eq!(
            empty["meta"]["counts"].as_array().map(Vec::len),
            Some(case.kinds.len())
        );
        let (first, last) = (case.kinds[0], case.kinds[case.kinds.len() - 1]);

        editor.publish_new(item(first, "terbit")).await?;
        editor.publish_new(item(first, "terbit")).await?;
        editor.publish_new(item(last, "terbit")).await?;
        editor.add(item(first, "draf")).await?;
        let scheduled = editor.add(item(first, "terjadwal")).await?;
        let later = Timestamp::now() + SignedDuration::from_hours(1);
        let (status, answer) = editor
            .send(
                Method::POST,
                &format!("/{scheduled}/publish"),
                Some(json!({ "version": 0, "scheduledAt": later })),
            )
            .await?;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(answer["data"]["status"], "SCHEDULED");
        let archived = editor.publish_new(item(first, "arsip")).await?;
        editor.step(&archived, "archive", 1).await?;
        let deleted = editor.publish_new(item(first, "terhapus")).await?;
        editor
            .send(Method::DELETE, &format!("/{deleted}"), None)
            .await?;

        for kind in case.kinds {
            let page = see(&app, &format!("{}?kind={kind}", case.public)).await?;
            let expected = i64::from(*kind == first) * 2 + i64::from(*kind == last);
            assert_eq!(page["meta"]["total"], expected, "{kind}");
            assert_eq!(bodies(&page).len(), usize::try_from(expected)?, "{kind}");
            assert!(bodies(&page).iter().all(|body| *body == "terbit"));
            let counts = page["meta"]["counts"].as_array().ok_or("no counts")?;
            let count = counts.iter().find(|count| count["kind"] == *kind);
            assert_eq!(count.ok_or("kind missing")?["total"], expected, "{kind}");
        }
        assert_eq!(see(&app, case.public).await?["meta"]["total"], 3);

        let wrong = format!("{}?kind=NOVEL", case.public);
        let (status, _) = send(&app, Method::GET, &wrong, None, None).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        let past = Timestamp::now() - SignedDuration::from_mins(1);
        let id = editor.add(item(first, "lampau")).await?;
        let body = json!({ "version": 0, "scheduledAt": past });
        let (status, refusal) = editor
            .send(Method::POST, &format!("/{id}/publish"), Some(body))
            .await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(refusal["code"], "PUBLISH_TIME_IN_PAST");
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn pages_run_from_the_newest_to_the_oldest_without_a_gap(pool: PgPool) -> TestResult {
    let app = build_app(pool.clone())?;
    for case in &CASES {
        let editor = Editor {
            app: &app,
            list: case.list,
            permissions: case.permissions,
        };
        let kind = case.kinds[0];
        let days = [
            ("lama", "2026-01-01"),
            ("baru", "2026-03-01"),
            ("tengah", "2026-02-01"),
        ];
        for (body, day) in days {
            let id = editor.publish_new(item(kind, body)).await?;
            set_published(&pool, case.table, &id, day).await?;
        }
        let mut same = Vec::new();
        for _ in 0..2 {
            let id = editor.publish_new(item(kind, "sama")).await?;
            set_published(&pool, case.table, &id, "2025-01-01").await?;
            same.push(json!(id));
        }
        same.sort_by_key(ToString::to_string);

        let mut seen = Vec::new();
        for page in 1..=5 {
            let uri = format!("{}?kind={kind}&limit=1&page={page}", case.public);
            let answer = see(&app, &uri).await?;
            assert_eq!(answer["meta"]["total"], 5);
            seen.push(answer["data"][0].clone());
        }
        let order: Vec<&Value> = seen.iter().map(|item| &item["body"]).collect();
        assert_eq!(order, ["baru", "tengah", "lama", "sama", "sama"]);
        assert_eq!([seen[3]["id"].clone(), seen[4]["id"].clone()], same[..]);
        let after = see(&app, &format!("{}?kind={kind}&limit=1&page=6", case.public)).await?;
        assert_eq!(after["data"], json!([]));
        assert_eq!(after["meta"]["total"], 5);
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn editors_filter_by_kind_and_status(pool: PgPool) -> TestResult {
    let app = build_app(pool)?;
    for case in &CASES {
        let editor = Editor {
            app: &app,
            list: case.list,
            permissions: case.permissions,
        };
        let (first, last) = (case.kinds[0], case.kinds[case.kinds.len() - 1]);
        editor.add(item(first, "a")).await?;
        editor.publish_new(item(first, "b")).await?;
        editor.add(item(last, "c")).await?;
        for (query, expected) in [
            (String::new(), vec!["c", "b", "a"]),
            (format!("?kind={first}"), vec!["b", "a"]),
            ("?status=DRAFT".to_owned(), vec!["c", "a"]),
            (format!("?kind={first}&status=PUBLISHED"), vec!["b"]),
            (format!("?kind={last}&status=ARCHIVED"), vec![]),
            ("?limit=2&page=2".to_owned(), vec!["a"]),
        ] {
            let (status, page) = editor.send(Method::GET, &query, None).await?;
            assert_eq!(status, StatusCode::OK);
            assert_eq!(bodies(&page), expected, "{query}");
        }
        let (_, page) = editor.send(Method::GET, "?limit=1", None).await?;
        assert_eq!(page["meta"]["total"], 3);
        let (status, _) = editor.send(Method::GET, "?limit=101", None).await?;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn a_schedule_opens_by_itself_when_its_time_comes(pool: PgPool) -> TestResult {
    let app = build_app(pool.clone())?;
    for case in &CASES {
        let editor = Editor {
            app: &app,
            list: case.list,
            permissions: case.permissions,
        };
        let id = editor.add(item(case.kinds[0], "terjadwal")).await?;
        let later = Timestamp::now() + SignedDuration::from_hours(1);
        let body = json!({ "version": 0, "scheduledAt": later });
        editor
            .send(Method::POST, &format!("/{id}/publish"), Some(body))
            .await?;
        let normalize = async |now| {
            Ok::<_, service_kit::error::AppError>(
                stories::normalize_due_scheduled(&pool, now).await?
                    + works::normalize_due_scheduled(&pool, now).await?,
            )
        };
        assert_eq!(normalize(Timestamp::now()).await?, 0);
        set_published(&pool, case.table, &id, "2026-01-01").await?;
        assert_eq!(see(&app, case.public).await?["meta"]["total"], 1);
        assert_eq!(normalize(Timestamp::now()).await?, 1);
        let (_, item) = editor.send(Method::GET, &format!("/{id}"), None).await?;
        assert_eq!(item["data"]["status"], "PUBLISHED");
    }
    Ok(())
}
