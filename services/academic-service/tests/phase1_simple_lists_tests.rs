mod common;

use axum::http::{Method, StatusCode};
use common::{TestApp, TestResult, send_json};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct SimpleListSummary {
    id: Uuid,
    name: String,
    is_active: bool,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
struct SimpleListItem {
    id: Uuid,
    name: String,
    sort_order: i32,
    is_active: bool,
}

const ALL_17_LISTS: [(&str, usize); 17] = [
    ("occupations", 13),
    ("educations", 10),
    ("income-ranges", 5),
    ("financing-sources", 5),
    ("disability-types", 9),
    ("special-needs", 5),
    ("student-residences", 7),
    ("parent-residences", 6),
    ("transportations", 8),
    ("travel-distances", 5),
    ("travel-times", 5),
    ("parent-life-statuses", 3),
    ("domiciles", 2),
    ("scholarship-categories", 5),
    ("scholarship-provider-types", 6),
    ("competition-fields", 5),
    ("competition-levels", 6),
];

const EXPECTED_INCOME_RANGE_IDS: [(&str, &str); 5] = [
    (
        "ad78a84c-a83f-4888-bdc6-7a9bf2f408d9",
        "Kurang dari Rp500.000",
    ),
    (
        "ffc9086f-7df5-40ff-8045-95d194c50e5b",
        "Rp500.000–Rp1.000.000",
    ),
    (
        "861993f5-7504-46e8-b888-359c65a4fc6f",
        "Rp1.000.000–Rp2.000.000",
    ),
    (
        "3f2b33e9-269f-4302-9b19-896f634512ce",
        "Rp2.000.000–Rp3.000.000",
    ),
    (
        "53f22a40-5c05-41a3-a083-0ccf4bd4a194",
        "Lebih dari Rp3.000.000",
    ),
];

fn data_uuid(body: &Value) -> Result<Uuid, Box<dyn std::error::Error>> {
    let raw = body["data"]["id"].as_str().ok_or("missing data.id")?;
    Ok(Uuid::parse_str(raw)?)
}

fn assert_items_sorted(items: &[SimpleListItem]) {
    for pair in items.windows(2) {
        let left = (pair[0].sort_order, pair[0].name.as_str(), pair[0].id);
        let right = (pair[1].sort_order, pair[1].name.as_str(), pair[1].id);
        assert!(left <= right, "items out of order: {left:?} > {right:?}");
    }
}

async fn assert_single_list_active_and_read_guard(
    app: &TestApp,
    path: &str,
    expected_count: usize,
) -> TestResult {
    let active_uri = format!("/{path}/active");
    let (unauth, _) = send_json(&app.router, Method::GET, &active_uri, None, None, None).await?;
    assert_eq!(unauth, StatusCode::UNAUTHORIZED);

    let (active_st, active_body) = app.internal(Method::GET, &active_uri, None).await?;
    assert_eq!(active_st, StatusCode::OK, "failed active for {path}");
    let summaries: Vec<SimpleListSummary> = serde_json::from_value(active_body["data"].clone())?;
    assert_eq!(summaries.len(), expected_count, "count mismatch for {path}");
    assert!(summaries.iter().all(|row| row.is_active));

    let list_uri = format!("/{path}");
    let (forbid_st, _) = app.bearer(Method::GET, &list_uri, "none", None).await?;
    assert_eq!(forbid_st, StatusCode::FORBIDDEN, "expected 403 for {path}");

    let perm = format!("{path}.read");
    let token = format!("read-{path}");
    app.identity.grant(&token, &[perm.as_str()]).await;
    let (list_st, list_body) = app
        .bearer(Method::GET, &format!("{list_uri}?limit=50"), &token, None)
        .await?;
    assert_eq!(list_st, StatusCode::OK);
    let items: Vec<SimpleListItem> = serde_json::from_value(list_body["data"].clone())?;
    assert_eq!(items.len(), expected_count);
    assert_items_sorted(&items);
    let active_ids: Vec<Uuid> = summaries.iter().map(|row| row.id).collect();
    let list_ids: Vec<Uuid> = items.iter().map(|row| row.id).collect();
    assert_eq!(active_ids, list_ids, "active sort mismatch for {path}");
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn all_17_simple_lists_allowlist_and_active_endpoints_work(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool);
    app.identity.grant("none", &[]).await;

    for (path, expected_count) in ALL_17_LISTS {
        assert_single_list_active_and_read_guard(&app, path, expected_count).await?;
    }

    let (inc_st, inc_body) = app
        .internal(Method::GET, "/income-ranges/active", None)
        .await?;
    assert_eq!(inc_st, StatusCode::OK);
    let income_rows: Vec<SimpleListSummary> = serde_json::from_value(inc_body["data"].clone())?;
    for (idx, (raw_id, expected_name)) in EXPECTED_INCOME_RANGE_IDS.iter().enumerate() {
        assert_eq!(income_rows[idx].id, Uuid::parse_str(raw_id)?);
        assert_eq!(income_rows[idx].name, *expected_name);
        assert!(income_rows[idx].is_active);
    }

    let (sch_st, sch_body) = app
        .internal(Method::GET, "/scholarship-categories/active", None)
        .await?;
    assert_eq!(sch_st, StatusCode::OK);
    assert_eq!(sch_body["data"][0]["name"], json!("KIP/PIP"));
    Ok(())
}

async fn assert_validation_and_create(app: &TestApp) -> Result<Uuid, Box<dyn std::error::Error>> {
    for bad in [
        json!({ "name": "   " }),
        json!({ "name": "a".repeat(101) }),
        json!({ "name": "Valid", "sortOrder": -1 }),
    ] {
        let (st, _) = app
            .bearer(Method::POST, "/educations", "edu", Some(bad))
            .await?;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    let (forbid_st, _) = app
        .bearer(
            Method::POST,
            "/educations",
            "edu-read",
            Some(json!({ "name": "Diploma Khusus" })),
        )
        .await?;
    assert_eq!(forbid_st, StatusCode::FORBIDDEN);

    let (st, body) = app
        .bearer(
            Method::POST,
            "/educations",
            "edu",
            Some(json!({ "name": "  Diploma Khusus  " })),
        )
        .await?;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(body["data"]["name"], json!("Diploma Khusus"));
    assert_eq!(body["data"]["sortOrder"], json!(0));
    assert_eq!(body["data"]["isActive"], json!(true));

    let (dup_st, _) = app
        .bearer(
            Method::POST,
            "/educations",
            "edu",
            Some(json!({ "name": "diploma khusus" })),
        )
        .await?;
    assert_eq!(dup_st, StatusCode::CONFLICT);
    data_uuid(&body)
}

async fn assert_update_behavior(app: &TestApp, id: Uuid) -> TestResult {
    let item_uri = format!("/educations/{id}");
    let (dup_patch_st, _) = app
        .bearer(
            Method::PATCH,
            &item_uri,
            "edu",
            Some(json!({ "name": "sd/mi" })),
        )
        .await?;
    assert_eq!(dup_patch_st, StatusCode::CONFLICT);

    let (patch_st, patch_body) = app
        .bearer(
            Method::PATCH,
            &item_uri,
            "edu",
            Some(json!({ "name": "diploma khusus", "sortOrder": 42, "isActive": false })),
        )
        .await?;
    assert_eq!(patch_st, StatusCode::OK);
    assert_eq!(patch_body["data"]["name"], json!("diploma khusus"));
    assert_eq!(patch_body["data"]["sortOrder"], json!(42));
    assert_eq!(patch_body["data"]["isActive"], json!(false));
    Ok(())
}

async fn assert_filter_and_inactive_exclusion(app: &TestApp, id: Uuid) -> TestResult {
    let (bad_q, _) = app
        .bearer(Method::GET, "/educations?isActive=nope", "edu", None)
        .await?;
    assert_eq!(bad_q, StatusCode::BAD_REQUEST);

    let (list_st, list_body) = app
        .bearer(
            Method::GET,
            "/educations?search=diploma&isActive=false&limit=500",
            "edu",
            None,
        )
        .await?;
    assert_eq!(list_st, StatusCode::OK);
    assert_eq!(list_body["meta"]["limit"], json!(100));
    assert_eq!(list_body["meta"]["total"], json!(1));
    assert_eq!(list_body["data"][0]["id"], json!(id));

    let (active_st, active_body) = app
        .internal(Method::GET, "/educations/active", None)
        .await?;
    assert_eq!(active_st, StatusCode::OK);
    let active_rows: Vec<SimpleListSummary> = serde_json::from_value(active_body["data"].clone())?;
    assert!(!active_rows.iter().any(|row| row.id == id));
    Ok(())
}

async fn assert_soft_delete_history_and_recreate(app: &TestApp, id: Uuid) -> TestResult {
    let item_uri = format!("/educations/{id}");
    let (re_enable_st, _) = app
        .bearer(
            Method::PATCH,
            &item_uri,
            "edu",
            Some(json!({ "isActive": true })),
        )
        .await?;
    assert_eq!(re_enable_st, StatusCode::OK);

    let (del_st, _) = app.bearer(Method::DELETE, &item_uri, "edu", None).await?;
    assert_eq!(del_st, StatusCode::NO_CONTENT);

    let (get_gone, _) = app.bearer(Method::GET, &item_uri, "edu", None).await?;
    assert_eq!(get_gone, StatusCode::NOT_FOUND);

    let (sum_st, sum_body) = app
        .internal(Method::GET, &format!("/educations/{id}/summary"), None)
        .await?;
    assert_eq!(sum_st, StatusCode::OK);
    assert_eq!(
        serde_json::from_value::<Option<SimpleListSummary>>(sum_body["data"].clone())?,
        Some(SimpleListSummary {
            id,
            name: "diploma khusus".to_owned(),
            is_active: false,
        })
    );

    let (missing_sum_st, missing_sum_body) = app
        .internal(
            Method::GET,
            &format!("/educations/{}/summary", Uuid::new_v4()),
            None,
        )
        .await?;
    assert_eq!(missing_sum_st, StatusCode::OK);
    assert!(missing_sum_body["data"].is_null());

    assert_by_ids_and_recreate(app, id).await
}

async fn assert_by_ids_and_recreate(app: &TestApp, deleted_id: Uuid) -> TestResult {
    let (empty_st, empty_body) = app
        .internal(
            Method::POST,
            "/educations/by-ids",
            Some(json!({ "ids": [] })),
        )
        .await?;
    assert_eq!(empty_st, StatusCode::OK);
    assert_eq!(empty_body["data"], json!([]));

    let too_many: Vec<Uuid> = (0..201).map(|_| Uuid::new_v4()).collect();
    let (over_st, _) = app
        .internal(
            Method::POST,
            "/educations/by-ids",
            Some(json!({ "ids": too_many })),
        )
        .await?;
    assert_eq!(over_st, StatusCode::BAD_REQUEST);

    let (by_st, by_body) = app
        .internal(
            Method::POST,
            "/educations/by-ids",
            Some(json!({ "ids": [deleted_id, Uuid::new_v4()] })),
        )
        .await?;
    assert_eq!(by_st, StatusCode::OK);
    let rows: Vec<SimpleListSummary> = serde_json::from_value(by_body["data"].clone())?;
    assert_eq!(
        rows,
        vec![SimpleListSummary {
            id: deleted_id,
            name: "diploma khusus".to_owned(),
            is_active: false,
        }]
    );

    let (recreate_st, recreate_body) = app
        .bearer(
            Method::POST,
            "/educations",
            "edu",
            Some(json!({ "name": "Diploma Khusus" })),
        )
        .await?;
    assert_eq!(recreate_st, StatusCode::CREATED);
    assert_ne!(data_uuid(&recreate_body)?, deleted_id);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn simple_list_crud_case_insensitive_unique_and_soft_delete_history(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool);
    app.identity.grant("edu-read", &["educations.read"]).await;
    app.identity
        .grant(
            "edu",
            &[
                "educations.read",
                "educations.create",
                "educations.update",
                "educations.delete",
            ],
        )
        .await;

    let id = assert_validation_and_create(&app).await?;
    assert_update_behavior(&app, id).await?;
    assert_filter_and_inactive_exclusion(&app, id).await?;
    assert_soft_delete_history_and_recreate(&app, id).await
}

async fn assert_occupation_delete_guards(app: &TestApp, occ_id: Uuid) -> TestResult {
    let uri = format!("/occupations/{occ_id}");
    app.student_lookup.set_occupation_parents(occ_id, 3).await;
    let (in_use_st, _) = app.bearer(Method::DELETE, &uri, "occ", None).await?;
    assert_eq!(in_use_st, StatusCode::CONFLICT);
    assert_eq!(app.student_lookup.call_count(), 1);

    app.student_lookup.set_fail_503(true);
    let (unavail_st, _) = app.bearer(Method::DELETE, &uri, "occ", None).await?;
    assert_eq!(unavail_st, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(app.student_lookup.call_count(), 2);

    app.student_lookup.set_fail_503(false);
    app.student_lookup.set_occupation_parents(occ_id, 0).await;
    let (ok_st, _) = app.bearer(Method::DELETE, &uri, "occ", None).await?;
    assert_eq!(ok_st, StatusCode::NO_CONTENT);
    assert_eq!(app.student_lookup.call_count(), 3);

    let (missing_st, _) = app.bearer(Method::DELETE, &uri, "occ", None).await?;
    assert_eq!(missing_st, StatusCode::NOT_FOUND);
    assert_eq!(app.student_lookup.call_count(), 3);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn occupation_delete_checks_student_service_usage(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool);
    app.identity
        .grant(
            "occ",
            &[
                "occupations.read",
                "occupations.create",
                "occupations.delete",
                "educations.create",
                "educations.delete",
            ],
        )
        .await;

    let (occ_st, occ_body) = app
        .bearer(
            Method::POST,
            "/occupations",
            "occ",
            Some(json!({ "name": "Arsitek" })),
        )
        .await?;
    assert_eq!(occ_st, StatusCode::CREATED);
    let occ_id = data_uuid(&occ_body)?;
    assert_occupation_delete_guards(&app, occ_id).await?;

    let (edu_st, edu_body) = app
        .bearer(
            Method::POST,
            "/educations",
            "occ",
            Some(json!({ "name": "Pendidikan Non-Formal" })),
        )
        .await?;
    assert_eq!(edu_st, StatusCode::CREATED);
    let edu_id = data_uuid(&edu_body)?;

    app.student_lookup.set_fail_503(true);
    let calls_before = app.student_lookup.call_count();
    let (del_edu_st, _) = app
        .bearer(
            Method::DELETE,
            &format!("/educations/{edu_id}"),
            "occ",
            None,
        )
        .await?;
    assert_eq!(del_edu_st, StatusCode::NO_CONTENT);
    assert_eq!(app.student_lookup.call_count(), calls_before);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn search_matches_wildcard_characters_literally(pool: PgPool) -> TestResult {
    let app = TestApp::new(pool);
    app.identity
        .grant("edu", &["educations.read", "educations.create"])
        .await;
    for name in ["Paket_A", "Paket-B", "50% Beasiswa", "500 Beasiswa"] {
        let body = json!({ "name": name });
        let (st, _) = app
            .bearer(Method::POST, "/educations", "edu", Some(body))
            .await?;
        assert_eq!(st, StatusCode::CREATED);
    }
    for (query, expected) in [("_", "Paket_A"), ("50%25", "50% Beasiswa")] {
        let uri = format!("/educations?search={query}");
        let (st, body) = app.bearer(Method::GET, &uri, "edu", None).await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["meta"]["total"], 1, "{query}");
        assert_eq!(body["data"][0]["name"], expected);
    }
    Ok(())
}
