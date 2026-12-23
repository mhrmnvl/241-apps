use std::collections::HashMap;
use std::io::{Cursor, Read, Write};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::DefaultBodyLimit;
use axum::http::{Method, Request, StatusCode, header};
use calamine::{Reader, Xlsx};
use exam_service::modules::exam_packages::{
    ExamPackageStatus, find_package_detail, router as packages_router,
};
use exam_service::modules::question_imports::{
    QuestionImportsApi, bulk_router as imports_bulk_router, upload_router as imports_upload_router,
};
use exam_service::modules::questions::{QuestionPin, find_pinned_versions};
use exam_service::platform::academic::HttpAcademicLookup;
use exam_service::platform::assessment::HttpScorePublisher;
use exam_service::platform::hr::HttpHrLookup;
use exam_service::platform::identity::HttpIdentityDirectory;
use exam_service::platform::student::HttpStudentLookup;
use exam_service::state::{ExamState, MY_EXAMS_CACHE_MAX_ENTRIES, MY_EXAMS_CACHE_TTL};
use platform_core::audit_log::HttpAuditLogClient;
use platform_core::cache::TtlCache;
use platform_core::error::AppError;
use platform_core::identity::{HttpIdentityClient, IdentityCacheConfig};
use platform_core::service_client::ServiceClient;
use platform_core::storage::{ObjectStoragePort, StoredObject};
use platform_core::time::jakarta_tz;
use rust_xlsxwriter::{Format, Workbook};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::{Mutex, Semaphore};
use tower::ServiceExt;
use utoipa::OpenApi as _;
use uuid::Uuid;
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[derive(Default)]
struct CountingStorage {
    objects: Mutex<HashMap<String, StoredObject>>,
    puts: AtomicUsize,
}

impl CountingStorage {
    fn put_count(&self) -> usize {
        self.puts.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl ObjectStoragePort for CountingStorage {
    async fn put(&self, key: &str, bytes: Vec<u8>, content_type: &str) -> Result<(), AppError> {
        self.puts.fetch_add(1, Ordering::SeqCst);
        self.objects.lock().await.insert(
            key.to_owned(),
            StoredObject {
                bytes,
                content_type: content_type.to_owned(),
            },
        );
        Ok(())
    }

    async fn get(&self, key: &str) -> Result<StoredObject, AppError> {
        self.objects
            .lock()
            .await
            .get(key)
            .cloned()
            .ok_or_else(|| AppError::not_found_text("missing"))
    }

    async fn delete(&self, key: &str) -> Result<(), AppError> {
        self.objects.lock().await.remove(key);
        Ok(())
    }
}

fn make_state(
    pool: PgPool,
    mock_uri: &str,
    storage: Arc<CountingStorage>,
) -> Result<ExamState, reqwest::Error> {
    let http = ServiceClient::build_http_client()?;
    let client = ServiceClient::new(http.clone(), "prov-123".to_owned(), Duration::from_secs(3));
    Ok(ExamState {
        pool,
        tz: jakarta_tz(),
        access_code_secret: "secret-at-least-thirty-two-chars!!".to_owned(),
        allowed_origins: vec!["https://exam.example".to_owned()],
        bulk_request_timeout: Duration::from_secs(60),
        identity: Arc::new(HttpIdentityClient::new(
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            IdentityCacheConfig {
                ttl: Duration::ZERO,
                ..IdentityCacheConfig::default()
            },
        )),
        audit_log: Arc::new(HttpAuditLogClient::new(
            http.clone(),
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        storage,
        academic: Arc::new(HttpAcademicLookup::new(client.clone(), mock_uri.to_owned())),
        hr: Arc::new(HttpHrLookup::new(client.clone(), mock_uri.to_owned())),
        student: Arc::new(HttpStudentLookup::new(client.clone(), mock_uri.to_owned())),
        identity_directory: Arc::new(HttpIdentityDirectory::new(client, mock_uri.to_owned())),
        score_publisher: Arc::new(HttpScorePublisher::new(
            http,
            mock_uri,
            "prov-123".to_owned(),
            Duration::from_secs(3),
        )),
        my_exams_cache: Arc::new(TtlCache::new(
            MY_EXAMS_CACHE_TTL,
            MY_EXAMS_CACHE_MAX_ENTRIES,
        )),
        excel_parse_semaphore: Arc::new(Semaphore::new(1)),
    })
}

fn make_app(state: ExamState) -> Router {
    let uploads = imports_upload_router().layer(DefaultBodyLimit::max(11 * 1024 * 1024));
    Router::new()
        .merge(packages_router())
        .merge(imports_bulk_router())
        .merge(uploads)
        .with_state(state)
}

async fn mount_identity(server: &MockServer, token: &str, user_id: Uuid, perms: &[&str]) {
    Mock::given(method("POST"))
        .and(path("/auth/introspect"))
        .and(body_json(json!({ "token": token })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {
                "active": true,
                "userId": user_id.to_string(),
                "username": "u@mts241",
                "sessionId": "sess-1",
                "roles": [],
                "permissions": perms
            }
        })))
        .mount(server)
        .await;
}

async fn mount_employee(server: &MockServer, user_id: Uuid, employee_id: Option<Uuid>) {
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{user_id}")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "employeeId": employee_id }
        })))
        .mount(server)
        .await;
}

async fn mount_employee_exists(server: &MockServer, employee_id: Uuid, exists: bool) {
    Mock::given(method("GET"))
        .and(path(format!("/employees/{employee_id}/exists")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "exists": exists }
        })))
        .mount(server)
        .await;
}

async fn mount_nik(server: &MockServer, nik: &str, user_id: Option<Uuid>) {
    Mock::given(method("GET"))
        .and(path("/accounts/lookup"))
        .and(query_param("nik", nik))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "nikOwnerId": user_id }
        })))
        .mount(server)
        .await;
}

async fn mount_academic(
    server: &MockServer,
    semester_id: Uuid,
    employee_id: Uuid,
    subject_id: Uuid,
    grade_id: Uuid,
) {
    Mock::given(method("GET"))
        .and(path("/semesters/active"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": { "id": semester_id, "academicYearId": Uuid::new_v4() }
        })))
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path("/teaching-assignments/by-employee"))
        .and(query_param("employeeId", employee_id.to_string()))
        .and(query_param("semesterId", semester_id.to_string()))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{
                "subjectId": subject_id,
                "subjectName": "Matematika",
                "classroomGradeId": grade_id
            }]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/subjects/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": subject_id, "name": "Matematika" }]
        })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/grades/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": [{ "id": grade_id, "level": 7, "name": "Kelas 7" }]
        })))
        .mount(server)
        .await;
}

fn build_multipart(
    boundary: &str,
    fields: &[(&str, &str)],
    file: Option<(&str, &[u8])>,
) -> Vec<u8> {
    let mut out = Vec::new();
    for (k, v) in fields {
        out.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        out.extend_from_slice(
            format!("Content-Disposition: form-data; name=\"{k}\"\r\n\r\n{v}\r\n").as_bytes(),
        );
    }
    if let Some((fname, data)) = file {
        out.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        out.extend_from_slice(
            format!(
                "Content-Disposition: form-data; name=\"file\"; filename=\"{fname}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            )
            .as_bytes(),
        );
        out.extend_from_slice(data);
        out.extend_from_slice(b"\r\n");
    }
    out.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    out
}

async fn send_multipart(
    app: &Router,
    uri: &str,
    token: Option<&str>,
    fields: &[(&str, &str)],
    file: Option<(&str, &[u8])>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "EXAMIMPORTBOUNDARY";
    let body = build_multipart(boundary, fields, file);
    let mut req = Request::builder().method(Method::POST).uri(uri).header(
        header::CONTENT_TYPE,
        format!("multipart/form-data; boundary={boundary}"),
    );
    if let Some(tok) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let resp = app.clone().oneshot(req.body(Body::from(body))?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?;
    let parsed: Value = serde_json::from_slice(&bytes)?;
    Ok((status, parsed))
}

async fn send_get(
    app: &Router,
    uri: &str,
    token: Option<&str>,
) -> Result<(StatusCode, axum::http::HeaderMap, Vec<u8>), Box<dyn std::error::Error>> {
    let mut req = Request::builder().method(Method::GET).uri(uri);
    if let Some(tok) = token {
        req = req.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let resp = app.clone().oneshot(req.body(Body::empty())?).await?;
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await?.to_vec();
    Ok((status, headers, bytes))
}

async fn seed_package(
    pool: &PgPool,
    subject_id: Uuid,
    grade_id: Uuid,
    created_by: Uuid,
    status: &str,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO exam_packages (id, title, subject_id, grade_id, status, created_by_id)
         VALUES ($1, 'UTS Matematika', $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(subject_id)
    .bind(grade_id)
    .bind(status)
    .bind(created_by)
    .execute(pool)
    .await?;
    Ok(id)
}

const HEADERS: [&str; 11] = [
    "No",
    "Jenis",
    "Soal",
    "A",
    "B",
    "C",
    "D",
    "E",
    "Kunci",
    "Abaikan harakat",
    "Poin",
];

struct XlsxId<'a> {
    version: Option<u32>,
    nik: &'a str,
    subject: &'a str,
    grade: &'a str,
}

impl Default for XlsxId<'_> {
    fn default() -> Self {
        Self {
            version: Some(2),
            nik: "3204000000000001",
            subject: "Matematika",
            grade: "7",
        }
    }
}

fn build_xlsx(
    id: Option<XlsxId<'_>>,
    rows: &[Vec<Option<String>>],
    merge_jenis_2_3: bool,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut wb = Workbook::new();
    if let Some(meta) = id {
        let ws = wb.add_worksheet();
        ws.set_name("Identitas")?;
        ws.write_string(0, 0, "Versi Template")?;
        if let Some(v) = meta.version {
            ws.write_number(0, 1, f64::from(v))?;
        }
        ws.write_string(1, 0, "Nama Guru")?;
        ws.write_string(1, 1, "Budi")?;
        ws.write_string(2, 0, "NIK")?;
        ws.write_string(2, 1, meta.nik)?;
        ws.write_string(3, 0, "Mapel")?;
        ws.write_string(3, 1, meta.subject)?;
        ws.write_string(4, 0, "Tingkat")?;
        ws.write_string(4, 1, meta.grade)?;
    }
    let ws = wb.add_worksheet();
    ws.set_name("Soal")?;
    for (c, h) in HEADERS.iter().enumerate() {
        ws.write_string(0, u16::try_from(c)?, *h)?;
    }
    for (r, row) in rows.iter().enumerate() {
        let r_idx = u32::try_from(r + 1)?;
        for (c, val) in row.iter().enumerate() {
            if let Some(text) = val {
                ws.write_string(r_idx, u16::try_from(c)?, text)?;
            }
        }
    }
    if merge_jenis_2_3 {
        ws.merge_range(1, 1, 2, 1, "PG", &Format::new())?;
    }
    Ok(wb.save_to_buffer()?)
}

fn pg_row(n: usize, key: &str, points: Option<&str>) -> Vec<Option<String>> {
    vec![
        Some(n.to_string()),
        Some("PG".to_owned()),
        Some(format!("Soal {n}")),
        Some("satu".to_owned()),
        Some("dua".to_owned()),
        Some("tiga".to_owned()),
        None,
        None,
        Some(key.to_owned()),
        None,
        points.map(str::to_owned),
    ]
}

fn sample_png(seed: u16) -> Vec<u8> {
    let mut out = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    out.extend_from_slice(&seed.to_le_bytes());
    out
}

fn build_docx_xml_parts(
    nik: &str,
    subject: &str,
    grade: &str,
    body_after_identity: &str,
    image_count: usize,
) -> (String, String) {
    use std::fmt::Write as _;

    let xml_hdr = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
    let w_ns = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    let r_ns = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let drawing_ns = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";
    let a_ns = "http://schemas.openxmlformats.org/drawingml/2006/main";
    let pic_ns = "http://schemas.openxmlformats.org/drawingml/2006/picture";

    let mut id_tbl = String::new();
    for (k, v) in [
        ("Versi Template", "2"),
        ("Nama Guru", "Budi"),
        ("NIK", nik),
        ("Mapel", subject),
        ("Tingkat", grade),
    ] {
        let _ = write!(
            id_tbl,
            r#"<w:tr><w:tc><w:p><w:r><w:t xml:space="preserve">{k}</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t xml:space="preserve">{v}</w:t></w:r></w:p></w:tc></w:tr>"#
        );
    }
    let mut rels = String::new();
    for i in 0..image_count {
        let _ = write!(
            rels,
            r#"<Relationship Id="rI{i}" Type="{r_ns}/image" Target="media/i{i}.png"/>"#
        );
    }
    let rels_xml = format!(
        r#"{xml_hdr}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">{rels}</Relationships>"#
    );
    let doc_xml = format!(
        r#"{xml_hdr}<w:document xmlns:w="{w_ns}" xmlns:r="{r_ns}" xmlns:wp="{drawing_ns}" xmlns:a="{a_ns}" xmlns:pic="{pic_ns}"><w:body><w:tbl>{id_tbl}</w:tbl>{body_after_identity}</w:body></w:document>"#
    );
    (rels_xml, doc_xml)
}

fn build_docx_file(
    nik: &str,
    subject: &str,
    grade: &str,
    body_after_identity: &str,
    images: &[Vec<u8>],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let xml_hdr = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>"#;
    let r_ns = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let (rels_xml, doc_xml) =
        build_docx_xml_parts(nik, subject, grade, body_after_identity, images.len());

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut zw = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zw.start_file("[Content_Types].xml", opts)?;
        zw.write_all(
            format!(
                r#"{xml_hdr}<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#
            )
            .as_bytes(),
        )?;
        zw.start_file("_rels/.rels", opts)?;
        zw.write_all(
            format!(
                r#"{xml_hdr}<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="{r_ns}/officeDocument" Target="word/document.xml"/></Relationships>"#
            )
            .as_bytes(),
        )?;
        zw.start_file("word/_rels/document.xml.rels", opts)?;
        zw.write_all(rels_xml.as_bytes())?;
        for (i, img) in images.iter().enumerate() {
            zw.start_file(format!("word/media/i{i}.png"), opts)?;
            zw.write_all(img)?;
        }
        zw.start_file("word/document.xml", opts)?;
        zw.write_all(doc_xml.as_bytes())?;
        zw.finish()?;
    }
    Ok(cursor.into_inner())
}

#[sqlx::test(migrations = "./migrations")]
async fn template_endpoint_serves_xlsx_and_docx_layouts_with_validation(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let user_id = Uuid::new_v4();
    mount_identity(&server, "tok-create", user_id, &["exam-questions.create"]).await;
    mount_identity(&server, "tok-none", Uuid::new_v4(), &[]).await;

    let storage = Arc::new(CountingStorage::default());
    let app = make_app(make_state(pool, &server.uri(), storage)?);

    assert_eq!(
        send_get(&app, "/exam-imports/template?format=xlsx", None)
            .await?
            .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        send_get(&app, "/exam-imports/template?format=xlsx", Some("tok-none"))
            .await?
            .0,
        StatusCode::FORBIDDEN
    );

    let (status, headers, xlsx_bytes) = send_get(
        &app,
        "/exam-imports/template?format=xlsx",
        Some("tok-create"),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers
            .get(header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok()),
        Some("attachment; filename=\"template-soal.xlsx\"")
    );
    assert_eq!(
        headers
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    let wb: Xlsx<_> = Xlsx::new(Cursor::new(&xlsx_bytes))?;
    assert_eq!(wb.sheet_names(), vec!["Identitas", "Soal", "Petunjuk"]);

    let (status, headers, docx_bytes) = send_get(
        &app,
        "/exam-imports/template?format=docx",
        Some("tok-create"),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers
            .get(header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok()),
        Some("attachment; filename=\"template-soal.docx\"")
    );
    let mut z = ZipArchive::new(Cursor::new(docx_bytes))?;
    let mut xml = String::new();
    z.by_name("word/document.xml")?.read_to_string(&mut xml)?;
    assert_eq!(xml.matches("<w:tbl>").count(), 2);

    let (status, headers, vert_bytes) = send_get(
        &app,
        "/exam-imports/template?format=docx&layout=vertical&multipleChoice=2&multipleResponse=1&trueFalse=1&shortAnswer=1&essay=1",
        Some("tok-create"),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers
            .get(header::CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok()),
        Some("attachment; filename=\"template-soal-vertikal.docx\"")
    );
    let mut vz = ZipArchive::new(Cursor::new(vert_bytes))?;
    let mut vxml = String::new();
    vz.by_name("word/document.xml")?.read_to_string(&mut vxml)?;
    assert_eq!(vxml.matches("tulis soal di sini").count(), 6);
    assert!(vxml.contains("BAGIAN ISIAN"));

    let (status, _, _) = send_get(
        &app,
        "/exam-imports/template?format=xlsx&layout=vertical",
        Some("tok-create"),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _, _) = send_get(
        &app,
        "/exam-imports/template?format=docx&pg=101",
        Some("tok-create"),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, _, _) = send_get(&app, "/exam-imports/template", Some("tok-create")).await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let doc = QuestionImportsApi::openapi();
    assert!(doc.paths.paths.contains_key("/exam-imports/template"));
    assert!(doc.paths.paths.contains_key("/exam-imports/preview"));
    assert!(doc.paths.paths.contains_key("/exam-imports"));
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn preview_counts_warnings_errors_duplicates_and_uploads_zero_images(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let teacher_id = Uuid::new_v4();
    let other_user_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let other_emp_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();

    mount_identity(&server, "tok-t", teacher_id, &["exam-questions.create"]).await;
    mount_employee(&server, teacher_id, Some(emp_id)).await;
    mount_employee(&server, other_user_id, Some(other_emp_id)).await;
    mount_nik(&server, "3204000000000001", Some(teacher_id)).await;
    mount_nik(&server, "3204000000000002", Some(other_user_id)).await;
    mount_nik(&server, "9999999999999999", None).await;
    mount_academic(&server, sem_id, emp_id, subj_id, grade_id).await;

    let pkg_id = seed_package(&pool, subj_id, grade_id, teacher_id, "DRAFT").await?;
    let pkg_str = pkg_id.to_string();
    let storage = Arc::new(CountingStorage::default());
    let app = make_app(make_state(
        pool.clone(),
        &server.uri(),
        Arc::clone(&storage),
    )?);

    let xlsx_two = build_xlsx(
        Some(XlsxId::default()),
        &[
            pg_row(1, "B", None),
            vec![
                Some("2".to_owned()),
                Some("Uraian".to_owned()),
                Some("Jelaskan".to_owned()),
                None,
                None,
                None,
                None,
                None,
                None,
                None,
                Some("5".to_owned()),
            ],
        ],
        false,
    )?;
    let (status, preview) = send_multipart(
        &app,
        "/exam-imports/preview",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("soal.xlsx", &xlsx_two)),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(preview["data"]["authorName"], Value::Null);
    assert_eq!(preview["data"]["total"], 2);
    assert_eq!(preview["data"]["totalPoints"], 6.0);
    assert_eq!(preview["data"]["counts"]["MULTIPLE_CHOICE"], 1);
    assert_eq!(preview["data"]["counts"]["ESSAY"], 1);
    assert_eq!(preview["data"]["canSave"], true);
    assert!(
        preview["data"]["warnings"]
            .as_array()
            .is_some_and(|w| w.iter().any(|v| {
                v["code"] == "QUESTION_COUNT_DIFFERS"
                    && v["data"]
                        == json!({ "importSection": "MULTIPLE_CHOICE", "actual": 1, "standard": 20 })
            }))
    );
    assert_eq!(storage.put_count(), 0);

    let img_body = concat!(
        "<w:p><w:r><w:t>BAGIAN PG</w:t></w:r></w:p>",
        "<w:p><w:r><w:t>1. Lihat </w:t></w:r>",
        "<w:r><w:drawing><wp:inline><a:graphic><a:graphicData><pic:pic><pic:blipFill><a:blip r:embed=\"rI0\"/></pic:blipFill></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>",
        "<w:r><w:drawing><wp:inline><a:graphic><a:graphicData><pic:pic><pic:blipFill><a:blip r:embed=\"rI0\"/></pic:blipFill></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>",
        "<w:p><w:r><w:t>A. a</w:t></w:r></w:p>",
        "<w:p><w:r><w:t>B. b</w:t></w:r></w:p>",
        "<w:p><w:r><w:t>Kunci: A</w:t></w:r></w:p>",
        "<w:p><w:r><w:t>Poin: 1</w:t></w:r></w:p>"
    );
    let docx_img = build_docx_file(
        "3204000000000001",
        "Matematika",
        "7",
        img_body,
        &[sample_png(1)],
    )?;
    let (status, doc_preview) = send_multipart(
        &app,
        "/exam-imports/preview",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("soal.docx", &docx_img)),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(doc_preview["data"]["canSave"], true);
    assert_eq!(doc_preview["data"]["counts"]["MULTIPLE_CHOICE"], 1);
    assert_eq!(storage.put_count(), 0);

    let v1_xlsx = build_xlsx(None, &[pg_row(1, "B", None)], false)?;
    let (status, v1_prev) = send_multipart(
        &app,
        "/exam-imports/preview",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("v1.xlsx", &v1_xlsx)),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(v1_prev["data"]["canSave"], false);
    assert!(
        v1_prev["data"]["errors"]
            .as_array()
            .is_some_and(|e| { e.iter().any(|x| x["refusal"]["code"] == "OLD_TEMPLATE") })
    );

    let mismatch_xlsx = build_xlsx(
        Some(XlsxId {
            subject: "Fisika",
            grade: "8",
            ..XlsxId::default()
        }),
        &[pg_row(1, "B", None)],
        false,
    )?;
    let (status, mis_prev) = send_multipart(
        &app,
        "/exam-imports/preview",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("mismatch.xlsx", &mismatch_xlsx)),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(mis_prev["data"]["canSave"], false);
    assert!(mis_prev["data"]["errors"].as_array().is_some_and(|e| {
        e.iter().any(|x| {
            x["refusal"]["code"] == "FILE_FOR_OTHER_PACKAGE"
                && x["refusal"]["data"]
                    == json!({
                        "fileSubject": "Fisika",
                        "fileGrade": "8",
                        "packageSubject": "Matematika",
                        "packageGrade": 7
                    })
        })
    }));

    let unknown_nik_xlsx = build_xlsx(
        Some(XlsxId {
            nik: "9999999999999999",
            ..XlsxId::default()
        }),
        &[pg_row(1, "B", None)],
        false,
    )?;
    let (status, unk_prev) = send_multipart(
        &app,
        "/exam-imports/preview",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("unknown.xlsx", &unknown_nik_xlsx)),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert!(unk_prev["data"]["errors"].as_array().is_some_and(|e| {
        e.iter()
            .any(|x| x["refusal"]["code"] == "TEACHER_NIK_NOT_FOUND")
    }));

    let other_nik_xlsx = build_xlsx(
        Some(XlsxId {
            nik: "3204000000000002",
            ..XlsxId::default()
        }),
        &[pg_row(1, "B", None)],
        false,
    )?;
    let (status, forbidden_body) = send_multipart(
        &app,
        "/exam-imports/preview",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("other.xlsx", &other_nik_xlsx)),
    )
    .await?;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(forbidden_body["code"], "NIK_IN_FILE_NOT_YOURS");

    let merged_xlsx = build_xlsx(
        Some(XlsxId::default()),
        &[pg_row(1, "B", None), pg_row(2, "A", None)],
        true,
    )?;
    let (status, merged_prev) = send_multipart(
        &app,
        "/exam-imports/preview",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("merged.xlsx", &merged_xlsx)),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(merged_prev["data"]["counts"]["MULTIPLE_CHOICE"], 2);
    assert_eq!(merged_prev["data"]["canSave"], true);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn import_saves_atomically_enforces_duplicates_nik_limits_and_dedups_s3_images(
    pool: PgPool,
) -> TestResult {
    let server = MockServer::start().await;
    let teacher_id = Uuid::new_v4();
    let other_user_id = Uuid::new_v4();
    let admin_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let other_emp_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();

    mount_identity(&server, "tok-t", teacher_id, &["exam-questions.create"]).await;
    mount_identity(
        &server,
        "tok-admin",
        admin_id,
        &["exam-questions.create", "exam-questions.manage-all"],
    )
    .await;
    mount_employee(&server, teacher_id, Some(emp_id)).await;
    mount_employee(&server, other_user_id, Some(other_emp_id)).await;
    mount_employee(&server, admin_id, None).await;
    mount_employee_exists(&server, emp_id, true).await;
    mount_employee_exists(&server, other_emp_id, true).await;
    mount_nik(&server, "3204000000000001", Some(teacher_id)).await;
    mount_nik(&server, "3204000000000002", Some(other_user_id)).await;
    mount_academic(&server, sem_id, emp_id, subj_id, grade_id).await;

    let pkg_id = seed_package(&pool, subj_id, grade_id, teacher_id, "APPROVED").await?;
    let pkg_str = pkg_id.to_string();
    let storage = Arc::new(CountingStorage::default());
    let app = make_app(make_state(
        pool.clone(),
        &server.uri(),
        Arc::clone(&storage),
    )?);

    let bad_row_xlsx = build_xlsx(
        Some(XlsxId::default()),
        &[pg_row(1, "B", None), pg_row(2, "F", None)],
        false,
    )?;
    let (status, bad_resp) = send_multipart(
        &app,
        "/exam-imports",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("bad.xlsx", &bad_row_xlsx)),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(bad_resp["code"], "IMPORT_HAS_ERRORS");
    let refused = &bad_resp["data"]["importErrors"][0];
    assert_eq!(refused["row"], 3);
    assert_eq!(refused["refusal"]["code"], "ANSWER_KEY_NOT_A_CHOICE");
    assert_eq!(
        find_package_detail(&pool, pkg_id)
            .await?
            .map(|d| d.items.len()),
        Some(0)
    );

    let good_xlsx = build_xlsx(
        Some(XlsxId::default()),
        &[pg_row(1, "B", None), pg_row(2, "A", Some("2"))],
        false,
    )?;
    let (status, ok_resp) = send_multipart(
        &app,
        "/exam-imports",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("good.xlsx", &good_xlsx)),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(ok_resp["data"]["created"], 2);
    let detail = find_package_detail(&pool, pkg_id).await?.ok_or("detail")?;
    assert_eq!(detail.package.status, ExamPackageStatus::Draft);
    assert_eq!(detail.items.len(), 2);

    let dup_xlsx = build_xlsx(
        Some(XlsxId::default()),
        &[pg_row(1, "B", None), pg_row(3, "A", None)],
        false,
    )?;
    let (status, dup_resp) = send_multipart(
        &app,
        "/exam-imports",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("dup.xlsx", &dup_xlsx)),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(dup_resp["code"], "DUPLICATE_QUESTIONS");
    assert_eq!(dup_resp["data"]["rows"], json!([2]));

    let (status, confirmed_resp) = send_multipart(
        &app,
        "/exam-imports",
        Some("tok-t"),
        &[("packageId", &pkg_str), ("confirmDuplicates", "true")],
        Some(("dup.xlsx", &dup_xlsx)),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(confirmed_resp["data"]["created"], 2);

    let admin_xlsx = build_xlsx(
        Some(XlsxId {
            nik: "3204000000000002",
            ..XlsxId::default()
        }),
        &[pg_row(99, "A", None)],
        false,
    )?;
    let (status, admin_resp) = send_multipart(
        &app,
        "/exam-imports",
        Some("tok-admin"),
        &[("packageId", &pkg_str)],
        Some(("admin.xlsx", &admin_xlsx)),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    let admin_qid = Uuid::parse_str(
        admin_resp["data"]["questionIds"][0]
            .as_str()
            .ok_or("admin qid")?,
    )?;
    let author: Uuid = sqlx::query_scalar("SELECT author_employee_id FROM questions WHERE id = $1")
        .bind(admin_qid)
        .fetch_one(&pool)
        .await?;
    assert_eq!(author, other_emp_id);

    let docx_body = concat!(
        "<w:p><w:r><w:t>BAGIAN URAIAN</w:t></w:r></w:p>",
        "<w:p><w:r><w:t>1. Lihat &lt;script&gt;alert(1)&lt;/script&gt; $x^2$ </w:t></w:r>",
        "<w:r><w:drawing><wp:inline><a:graphic><a:graphicData><pic:pic><pic:blipFill><a:blip r:embed=\"rI0\"/></pic:blipFill></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>",
        "<w:r><w:drawing><wp:inline><a:graphic><a:graphicData><pic:pic><pic:blipFill><a:blip r:embed=\"rI0\"/></pic:blipFill></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>",
        "<w:p><w:r><w:t>Kunci: Pedoman</w:t></w:r></w:p>",
        "<w:p><w:r><w:t>Poin: 5</w:t></w:r></w:p>"
    );
    let docx_bytes = build_docx_file(
        "3204000000000001",
        "Matematika",
        "7",
        docx_body,
        &[sample_png(7)],
    )?;
    let (status, docx_resp) = send_multipart(
        &app,
        "/exam-imports",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("soal.docx", &docx_bytes)),
    )
    .await?;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(docx_resp["data"]["created"], 1);
    assert_eq!(storage.put_count(), 1);
    let img_qid = Uuid::parse_str(
        docx_resp["data"]["questionIds"][0]
            .as_str()
            .ok_or("img qid")?,
    )?;
    let pinned = find_pinned_versions(
        &pool,
        &[QuestionPin {
            question_id: img_qid,
            number: 1,
        }],
    )
    .await?;
    let file_id: Uuid = sqlx::query_scalar("SELECT id FROM exam_files LIMIT 1")
        .fetch_one(&pool)
        .await?;
    assert!(
        pinned[0]
            .body_html
            .contains(&format!("data-file-id=\"{file_id}\""))
    );
    assert!(pinned[0].body_html.contains("data-latex=\"x^2\""));
    assert!(!pinned[0].body_html.contains("<script"));

    let gif_docx = build_docx_file(
        "3204000000000001",
        "Matematika",
        "7",
        docx_body,
        &[b"GIF89a......".to_vec()],
    )?;
    let (status, gif_resp) = send_multipart(
        &app,
        "/exam-imports",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("gif.docx", &gif_docx)),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(gif_resp["code"], "INVALID_FILE_TYPE");
    assert_eq!(storage.put_count(), 1);

    let (status, ext_resp) = send_multipart(
        &app,
        "/exam-imports",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("soal.csv", &good_xlsx)),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(ext_resp["code"], "INVALID_FILE_TYPE");

    let (status, magic_resp) = send_multipart(
        &app,
        "/exam-imports",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("fake.xlsx", b"not a zip")),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(magic_resp["code"], "FILE_CONTENT_MISMATCH");

    let oversized = vec![b'x'; 10 * 1024 * 1024 + 1];
    let (status, big_resp) = send_multipart(
        &app,
        "/exam-imports",
        Some("tok-t"),
        &[("packageId", &pkg_str)],
        Some(("huge.xlsx", &oversized)),
    )
    .await?;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(big_resp["code"], "FILE_TOO_LARGE");

    let pkg_fields = [("packageId", pkg_str.as_str())];
    let (bad_res, ok_res) = tokio::join!(
        send_multipart(
            &app,
            "/exam-imports/preview",
            Some("tok-t"),
            &pkg_fields,
            Some(("corrupt.xlsx", b"PK\x03\x04corrupt")),
        ),
        send_multipart(
            &app,
            "/exam-imports/preview",
            Some("tok-t"),
            &pkg_fields,
            Some(("good.xlsx", &good_xlsx)),
        )
    );
    assert_eq!(bad_res?.0, StatusCode::BAD_REQUEST);
    assert_eq!(ok_res?.0, StatusCode::OK);
    Ok(())
}

#[sqlx::test(migrations = "./migrations")]
async fn rejects_submitted_package_invalid_points_and_over_100_unique_images(
    pool: PgPool,
) -> TestResult {
    use std::fmt::Write as _;

    let server = MockServer::start().await;
    let teacher_id = Uuid::new_v4();
    let emp_id = Uuid::new_v4();
    let sem_id = Uuid::new_v4();
    let subj_id = Uuid::new_v4();
    let grade_id = Uuid::new_v4();

    mount_identity(&server, "tok-t", teacher_id, &["exam-questions.create"]).await;
    mount_employee(&server, teacher_id, Some(emp_id)).await;
    mount_nik(&server, "3204000000000001", Some(teacher_id)).await;
    mount_academic(&server, sem_id, emp_id, subj_id, grade_id).await;

    let draft_pkg = seed_package(&pool, subj_id, grade_id, teacher_id, "DRAFT").await?;
    let submitted_pkg = seed_package(&pool, subj_id, grade_id, teacher_id, "SUBMITTED").await?;
    let storage = Arc::new(CountingStorage::default());
    let app = make_app(make_state(
        pool.clone(),
        &server.uri(),
        Arc::clone(&storage),
    )?);

    let ok_xlsx = build_xlsx(Some(XlsxId::default()), &[pg_row(1, "B", None)], false)?;
    let (status, _) = send_multipart(
        &app,
        "/exam-imports",
        Some("tok-t"),
        &[("packageId", &submitted_pkg.to_string())],
        Some(("ok.xlsx", &ok_xlsx)),
    )
    .await?;
    assert_eq!(status, StatusCode::CONFLICT);

    let bad_pts = build_xlsx(
        Some(XlsxId::default()),
        &[pg_row(1, "B", None), pg_row(2, "A", Some("1000"))],
        false,
    )?;
    let (status, pts_body) = send_multipart(
        &app,
        "/exam-imports",
        Some("tok-t"),
        &[("packageId", &draft_pkg.to_string())],
        Some(("pts.xlsx", &bad_pts)),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let refused = &pts_body["data"]["importErrors"][0];
    assert_eq!(refused["row"], 3);
    assert_eq!(
        refused["refusal"]["data"],
        json!({ "field": "points", "min": 0.25, "max": 100.0 })
    );

    let images: Vec<Vec<u8>> = (0..101_u16).map(sample_png).collect();
    let mut drawings = String::new();
    for i in 0..101 {
        let _ = write!(
            drawings,
            r#"<w:r><w:drawing><a:blip r:embed="rI{i}"/></w:drawing></w:r>"#
        );
    }
    let body = format!(
        "<w:p><w:r><w:t>BAGIAN URAIAN</w:t></w:r></w:p><w:p><w:r><w:t>1. Img</w:t></w:r>{drawings}</w:p><w:p><w:r><w:t>Poin: 1</w:t></w:r></w:p>"
    );
    let over_img_docx = build_docx_file("3204000000000001", "Matematika", "7", &body, &images)?;
    let (status, img_body) = send_multipart(
        &app,
        "/exam-imports",
        Some("tok-t"),
        &[("packageId", &draft_pkg.to_string())],
        Some(("many.docx", &over_img_docx)),
    )
    .await?;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(img_body["code"], "TOO_MANY_IMAGES");
    assert_eq!(storage.put_count(), 0);
    Ok(())
}
