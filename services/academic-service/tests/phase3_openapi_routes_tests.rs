mod common;

use std::collections::{BTreeMap, HashSet};

use academic_service::openapi::build_openapi_document;
use axum::http::{Method, StatusCode};
use common::{TEST_PROV_TOKEN, TestApp, TestResult, send_json};
use serde_json::{Map, Value, json};
use sqlx::PgPool;
use utoipa::openapi::{OpenApi, PathItem};
use uuid::Uuid;

const SIMPLE_LIST_PREFIXES: [&str; 17] = [
    "occupations",
    "educations",
    "income-ranges",
    "financing-sources",
    "disability-types",
    "special-needs",
    "student-residences",
    "parent-residences",
    "transportations",
    "travel-distances",
    "travel-times",
    "parent-life-statuses",
    "domiciles",
    "scholarship-categories",
    "scholarship-provider-types",
    "competition-fields",
    "competition-levels",
];

const CRITICAL_PATHS: [&str; 12] = [
    "/health",
    "/semesters/list",
    "/semesters/active",
    "/semesters/by-academic-year/{academicYearId}",
    "/academic-years/active",
    "/academic-years/list",
    "/classrooms/list",
    "/classrooms/by-academic-year/{academicYearId}",
    "/academic-public/summary",
    "/extracurriculars/rosters",
    "/achievements/by-enrollments",
    "/academic-calendars/bulk",
];

fn path_operations(item: &PathItem) -> Vec<&utoipa::openapi::path::Operation> {
    [
        item.get.as_ref(),
        item.post.as_ref(),
        item.put.as_ref(),
        item.patch.as_ref(),
        item.delete.as_ref(),
        item.options.as_ref(),
        item.head.as_ref(),
        item.trace.as_ref(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn collect_refs(value: &Value, refs: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(target)) = map.get("$ref") {
                refs.push(target.clone());
            }
            for child in map.values() {
                collect_refs(child, refs);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_refs(item, refs);
            }
        }
        _ => {}
    }
}

fn canonicalize(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: BTreeMap<String, Value> =
                map.into_iter().map(|(k, v)| (k, canonicalize(v))).collect();
            let mut out = Map::new();
            for (k, v) in sorted {
                out.insert(k, v);
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(canonicalize).collect()),
        other => other,
    }
}

fn assert_simple_list_paths(doc: &OpenApi) {
    for prefix in SIMPLE_LIST_PREFIXES {
        let base = format!("/{prefix}");
        let by_id = format!("/{prefix}/{{id}}");
        let active = format!("/{prefix}/active");
        let summary = format!("/{prefix}/{{id}}/summary");
        let by_ids = format!("/{prefix}/by-ids");

        let base_item = doc.paths.paths.get(&base);
        assert!(base_item.is_some(), "missing path {base}");
        if let Some(item) = base_item {
            assert!(item.get.is_some(), "missing GET {base}");
            assert!(item.post.is_some(), "missing POST {base}");
        }

        let id_item = doc.paths.paths.get(&by_id);
        assert!(id_item.is_some(), "missing path {by_id}");
        if let Some(item) = id_item {
            assert!(item.get.is_some(), "missing GET {by_id}");
            assert!(item.patch.is_some(), "missing PATCH {by_id}");
            assert!(item.delete.is_some(), "missing DELETE {by_id}");
        }

        assert!(
            doc.paths
                .paths
                .get(&active)
                .and_then(|p| p.get.as_ref())
                .is_some(),
            "missing GET {active}"
        );
        assert!(
            doc.paths
                .paths
                .get(&summary)
                .and_then(|p| p.get.as_ref())
                .is_some(),
            "missing GET {summary}"
        );
        assert!(
            doc.paths
                .paths
                .get(&by_ids)
                .and_then(|p| p.post.as_ref())
                .is_some(),
            "missing POST {by_ids}"
        );
    }
}

fn assert_refs_and_operation_ids(doc: &OpenApi, json_doc: &Value) {
    let schemas = json_doc
        .get("components")
        .and_then(|c| c.get("schemas"))
        .and_then(Value::as_object);
    assert!(schemas.is_some(), "components.schemas must exist");

    let mut refs = Vec::new();
    collect_refs(json_doc, &mut refs);
    let mut dangling = Vec::new();
    for target in refs {
        if let Some(name) = target.strip_prefix("#/components/schemas/") {
            if !schemas.is_some_and(|map| map.contains_key(name)) {
                dangling.push(target);
            }
        } else {
            dangling.push(target);
        }
    }
    assert!(dangling.is_empty(), "dangling schema refs: {dangling:?}");

    let mut operation_ids = HashSet::new();
    let mut duplicates = Vec::new();
    for (path, item) in &doc.paths.paths {
        for op in path_operations(item) {
            let op_id = op.operation_id.as_deref().unwrap_or("");
            assert!(!op_id.is_empty(), "missing operationId on {path}");
            if !operation_ids.insert(op_id.to_owned()) {
                duplicates.push(op_id.to_owned());
            }
        }
    }
    assert!(
        duplicates.is_empty(),
        "duplicate operationIds: {duplicates:?}"
    );
    assert_eq!(operation_ids.len(), 282);
}

#[test]
fn openapi_document_has_exact_180_paths_282_operations_and_package_version() -> TestResult {
    let doc = build_openapi_document();
    assert_eq!(doc.info.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(doc.paths.paths.len(), 180);

    let op_count: usize = doc
        .paths
        .paths
        .values()
        .map(|item| path_operations(item).len())
        .sum();
    assert_eq!(op_count, 282);

    assert_simple_list_paths(&doc);

    let occ_get = doc
        .paths
        .paths
        .get("/occupations")
        .and_then(|p| p.get.as_ref());
    assert!(
        occ_get.is_some_and(|op| op.responses.responses.contains_key("400")),
        "GET /occupations must document 400 bad request"
    );

    let occ_del = doc
        .paths
        .paths
        .get("/occupations/{id}")
        .and_then(|p| p.delete.as_ref());
    assert!(
        occ_del.is_some_and(|op| op.responses.responses.contains_key("409")
            && op.responses.responses.contains_key("503")),
        "DELETE /occupations/{{id}} must document 409 conflict and 503 unavailable"
    );

    for path in CRITICAL_PATHS {
        assert!(doc.paths.paths.contains_key(path), "missing path {path}");
    }

    let first_json = canonicalize(serde_json::to_value(&doc)?);
    assert_refs_and_operation_ids(&doc, &first_json);

    let second_json = canonicalize(serde_json::to_value(build_openapi_document())?);
    assert_eq!(
        serde_json::to_string_pretty(&first_json)?,
        serde_json::to_string_pretty(&second_json)?
    );
    Ok(())
}

fn static_route_cases(id: Uuid) -> Vec<(Method, String, Option<Value>)> {
    let get_uris = [
        "/academic-years/active".to_owned(),
        "/academic-years/list".to_owned(),
        "/semesters/active".to_owned(),
        "/semesters/list".to_owned(),
        "/classrooms/list".to_owned(),
        "/classrooms/codes".to_owned(),
        "/classrooms/grade-levels".to_owned(),
        format!("/classrooms/supervised?employeeId={id}&semesterId={id}"),
        format!("/classrooms/supervises?employeeId={id}&classroomId={id}&semesterId={id}"),
        "/grades/active".to_owned(),
        "/grades/levels".to_owned(),
        "/teaching-assignments/me".to_owned(),
        format!("/teaching-assignments/find?classroomId={id}&subjectId={id}&semesterId={id}"),
        format!("/teaching-assignments/employee-ids?academicYearId={id}"),
        format!("/teaching-assignments/by-employee?employeeId={id}&semesterId={id}"),
        format!("/teaching-assignments/load?employeeId={id}&semesterId={id}"),
        "/schedules/me".to_owned(),
        format!("/schedules/lessons?day=MONDAY&classroomId={id}"),
        "/time-slots/types".to_owned(),
        format!("/extracurriculars/rosters?semesterId={id}"),
        "/occupations/active".to_owned(),
        "/academic-settings/summary".to_owned(),
        "/academic-public/summary".to_owned(),
    ];
    let mut cases: Vec<_> = get_uris
        .into_iter()
        .map(|uri| (Method::GET, uri, None))
        .collect();
    cases.push((
        Method::DELETE,
        "/academic-calendars/bulk".to_owned(),
        Some(json!({ "ids": [id] })),
    ));
    cases
}

#[sqlx::test(migrations = "./migrations")]
async fn router_dispatches_static_internal_routes_without_uuid_shadowing(
    pool: PgPool,
) -> TestResult {
    let app = TestApp::new(pool);
    app.identity
        .grant(
            "admin-token",
            &[
                "academic-years.read",
                "semesters.read",
                "classrooms.read",
                "grades.read",
                "teaching-assignments.read",
                "teaching-assignments.read-own",
                "schedules.read",
                "schedules.read-own",
                "time-slots.read",
                "extracurriculars.read",
                "occupations.read",
                "academic-calendars.delete",
                "academic-settings.read",
            ],
        )
        .await;

    let id = Uuid::new_v4();
    for (method, uri, body) in static_route_cases(id) {
        let (status, payload) = send_json(
            &app.router,
            method.clone(),
            &uri,
            Some("admin-token"),
            Some(TEST_PROV_TOKEN),
            body,
        )
        .await?;
        if method == Method::GET {
            assert_eq!(
                status,
                StatusCode::OK,
                "GET {uri} did not return 200 OK: {payload}"
            );
        } else {
            assert_eq!(
                status,
                StatusCode::NOT_FOUND,
                "{method} {uri} did not return 404 Not Found: {payload}"
            );
            assert_eq!(payload["statusCode"], 404);
            assert_eq!(payload["code"], "CALENDAR_ENTRIES_NOT_FOUND");
            assert_eq!(payload["data"]["missing"], 1);
        }
    }
    Ok(())
}
