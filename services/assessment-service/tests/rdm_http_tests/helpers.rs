#![allow(dead_code, reason = "shared helpers for rdm integration tests")]

use std::io::{Cursor, Read, Write};
use std::sync::Arc;

use assessment_service::app::build_router;
use assessment_service::clients::academic_lookup::TeachingAssignmentDetail;
use assessment_service::clients::enrollment_lookup::EnrollmentSummary;
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, StatusCode};
use rust_xlsxwriter::{DataValidation, DataValidationRule, Format, FormatAlign};
use rust_xlsxwriter::{ProtectionOptions, Workbook};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt as _;
use uuid::Uuid;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::common::{MockIdentityPort, TestResult, build_single_server_state};

pub(crate) const XLSX_MIME: &str =
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
pub(crate) const TEACHER_TOKEN: &str = "teacher-tok";
pub(crate) const OTHER_TOKEN: &str = "other-tok";
pub(crate) const NO_EMP_TOKEN: &str = "no-emp-tok";
pub(crate) const SETTINGS_TOKEN: &str = "settings-tok";

pub(crate) struct RdmTestEnv {
    pub app: Router,
    pub server: MockServer,
    pub ta_id: Uuid,
}

pub(crate) fn make_enrollment(
    classroom_id: Uuid,
    semester_id: Uuid,
    nis: Option<&str>,
    nisn: Option<&str>,
    name: &str,
    status: &str,
) -> EnrollmentSummary {
    EnrollmentSummary {
        id: Uuid::new_v4(),
        student_id: Uuid::new_v4(),
        classroom_id,
        semester_id,
        status: Some(status.to_owned()),
        student_user_id: Some(Uuid::new_v4()),
        student_nis: nis.map(str::to_owned),
        student_nisn: nisn.map(str::to_owned),
        student_gender: Some("MALE".to_owned()),
        student_name: Some(name.to_owned()),
        student_birth_place: None,
        student_birth_date: None,
    }
}

fn build_test_identity(
    teacher_user_id: Uuid,
    other_user_id: Uuid,
    no_emp_user_id: Uuid,
    settings_user_id: Uuid,
) -> Arc<MockIdentityPort> {
    Arc::new(
        MockIdentityPort::new()
            .with_user(TEACHER_TOKEN, teacher_user_id, &["assessment-items.rdm"])
            .with_user(
                OTHER_TOKEN,
                other_user_id,
                &["assessment-items.rdm", "student-scores.manage"],
            )
            .with_user(NO_EMP_TOKEN, no_emp_user_id, &["assessment-items.rdm"])
            .with_user(
                SETTINGS_TOKEN,
                settings_user_id,
                &["assessment-settings.read", "assessment-settings.update"],
            ),
    )
}

pub(crate) async fn setup_rdm_env(
    pool: PgPool,
    classroom_code: &str,
    subject_name: &str,
    enrollments: &[EnrollmentSummary],
) -> Result<RdmTestEnv, Box<dyn std::error::Error>> {
    let server = MockServer::start().await;
    let (teacher_user_id, teacher_employee_id) = (Uuid::new_v4(), Uuid::new_v4());
    let (other_user_id, other_employee_id) = (Uuid::new_v4(), Uuid::new_v4());
    let (no_emp_user_id, settings_user_id, ta_id) =
        (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let classroom_id = enrollments
        .first()
        .map_or_else(Uuid::new_v4, |enr| enr.classroom_id);
    let semester_id = enrollments
        .first()
        .map_or_else(Uuid::new_v4, |enr| enr.semester_id);

    mount_employee_mocks(
        &server,
        teacher_user_id,
        teacher_employee_id,
        other_user_id,
        other_employee_id,
        no_emp_user_id,
    )
    .await;
    mount_academic_and_enrollment_mocks(
        &server,
        ta_id,
        teacher_employee_id,
        other_employee_id,
        classroom_id,
        semester_id,
        classroom_code,
        subject_name,
        enrollments,
    )
    .await;

    let identity = build_test_identity(
        teacher_user_id,
        other_user_id,
        no_emp_user_id,
        settings_user_id,
    );
    let state = build_single_server_state(pool, &server.uri(), identity)?;
    Ok(RdmTestEnv {
        app: build_router(state),
        server,
        ta_id,
    })
}

async fn mount_employee_mocks(
    server: &MockServer,
    teacher_user: Uuid,
    teacher_emp: Uuid,
    other_user: Uuid,
    other_emp: Uuid,
    no_emp_user: Uuid,
) {
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{teacher_user}")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "employeeId": teacher_emp } })),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{other_user}")))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({ "data": { "employeeId": other_emp } })),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/employees/by-user/{no_emp_user}")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": { "employeeId": null } })),
        )
        .mount(server)
        .await;
}

#[expect(clippy::too_many_arguments, reason = "test wiremock fixture setup")]
async fn mount_academic_and_enrollment_mocks(
    server: &MockServer,
    ta_id: Uuid,
    teacher_emp: Uuid,
    other_emp: Uuid,
    classroom_id: Uuid,
    semester_id: Uuid,
    classroom_code: &str,
    subject_name: &str,
    enrollments: &[EnrollmentSummary],
) {
    Mock::given(method("GET"))
        .and(path(format!("/teaching-assignments/{ta_id}/exists")))
        .and(query_param("employeeId", teacher_emp.to_string()))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": { "exists": true } })),
        )
        .mount(server)
        .await;
    Mock::given(method("GET"))
        .and(path(format!("/teaching-assignments/{ta_id}/exists")))
        .and(query_param("employeeId", other_emp.to_string()))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({ "data": { "exists": false } })),
        )
        .mount(server)
        .await;

    let detail = TeachingAssignmentDetail {
        id: ta_id,
        employee_id: teacher_emp,
        classroom_id,
        subject_id: Uuid::new_v4(),
        semester_id,
        subject_code: Some("INF".to_owned()),
        subject_name: subject_name.to_owned(),
        classroom_code: classroom_code.to_owned(),
        classroom_name: Some("9A".to_owned()),
        classroom_grade_id: Uuid::new_v4(),
        classroom_academic_year_id: Uuid::new_v4(),
        passing_score: Some(75),
        employee_user_id: None,
    };
    Mock::given(method("POST"))
        .and(path("/teaching-assignments/by-ids"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [detail] })))
        .mount(server)
        .await;
    Mock::given(method("POST"))
        .and(path("/student-enrollments/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": enrollments })))
        .mount(server)
        .await;
}

pub(crate) async fn seed_item(
    pool: &PgPool,
    ta_id: Uuid,
    name: &str,
    kind: &str,
    max_score: f64,
    material: Option<&str>,
    kktp: Option<i32>,
) -> Result<Uuid, Box<dyn std::error::Error>> {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO assessment_items \
         (teaching_assignment_id, name, type, weight, max_score, material, kktp) \
         VALUES ($1, $2, $3, 1, $4, $5, $6) RETURNING id",
    )
    .bind(ta_id)
    .bind(name)
    .bind(kind)
    .bind(max_score)
    .bind(material)
    .bind(kktp)
    .fetch_one(pool)
    .await?;
    Ok(id)
}

pub(crate) async fn seed_score(
    pool: &PgPool,
    enrollment_id: Uuid,
    item_id: Uuid,
    score: Option<f64>,
    adjusted_score: Option<f64>,
) -> TestResult {
    sqlx::query(
        "INSERT INTO student_scores (enrollment_id, assessment_item_id, score, adjusted_score) \
         VALUES ($1, $2, $3, $4)",
    )
    .bind(enrollment_id)
    .bind(item_id)
    .bind(score)
    .bind(adjusted_score)
    .execute(pool)
    .await?;
    Ok(())
}

pub(crate) async fn send_raw(
    app: &Router,
    uri: &str,
    bearer: &str,
) -> Result<(StatusCode, HeaderMap, Vec<u8>), Box<dyn std::error::Error>> {
    let req = Request::builder()
        .method(Method::GET)
        .uri(uri)
        .header("authorization", format!("Bearer {bearer}"))
        .body(Body::empty())?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), 4 * 1024 * 1024).await?.to_vec();
    Ok((status, headers, bytes))
}

pub(crate) fn build_multipart_body(
    boundary: &str,
    text_fields: &[(&str, &str)],
    file: Option<(&str, &str, &str, &[u8])>,
) -> Vec<u8> {
    let mut body = Vec::new();
    for (name, val) in text_fields {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        body.extend_from_slice(
            format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
        );
        body.extend_from_slice(val.as_bytes());
        body.extend_from_slice(b"\r\n");
    }
    if let Some((field_name, filename, content_type, data)) = file {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        body.extend_from_slice(
            format!(
                "Content-Disposition: form-data; name=\"{field_name}\"; filename=\"{filename}\"\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(format!("Content-Type: {content_type}\r\n\r\n").as_bytes());
        body.extend_from_slice(data);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    body
}

pub(crate) async fn send_multipart(
    app: &Router,
    uri: &str,
    bearer: &str,
    text_fields: &[(&str, &str)],
    file: Option<(&str, &str, &str, &[u8])>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_multipart_inner(app, uri, bearer, text_fields, file, true).await
}

pub(crate) async fn send_multipart_chunked(
    app: &Router,
    uri: &str,
    bearer: &str,
    text_fields: &[(&str, &str)],
    file: Option<(&str, &str, &str, &[u8])>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    send_multipart_inner(app, uri, bearer, text_fields, file, false).await
}

async fn send_multipart_inner(
    app: &Router,
    uri: &str,
    bearer: &str,
    text_fields: &[(&str, &str)],
    file: Option<(&str, &str, &str, &[u8])>,
    with_content_length: bool,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let boundary = "----RdmTestBoundary7MA4YWxkTrZu0gW";
    let payload = build_multipart_body(boundary, text_fields, file);
    let mut builder = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header("authorization", format!("Bearer {bearer}"))
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        );
    if with_content_length {
        builder = builder.header("content-length", payload.len().to_string());
    }
    let req = builder.body(Body::from(payload))?;
    let resp = app.clone().oneshot(req).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 4 * 1024 * 1024).await?;
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

fn write_template_sheet(
    ws: &mut rust_xlsxwriter::Worksheet,
    sheet_name: &str,
    title: &str,
    class_subject: &str,
    students: &[(&str, &str, &str)],
) -> Result<(), Box<dyn std::error::Error>> {
    let name_fmt = Format::new().set_align(FormatAlign::VerticalCenter);
    let mat_fmt = Format::new()
        .set_align(FormatAlign::VerticalCenter)
        .set_text_wrap();
    let kktp_fmt = Format::new().set_num_format("0");
    let score_fmt = Format::new().set_unlocked().set_num_format("0");
    ws.set_name(sheet_name)?;
    ws.merge_range(0, 0, 0, 5, title, &Format::new())?;
    ws.write_string(1, 0, "Nama")?;
    ws.merge_range(1, 1, 1, 2, "", &name_fmt)?;
    ws.write_string(1, 3, "Kelas / Mapel")?;
    ws.merge_range(1, 4, 1, 5, class_subject, &Format::new())?;
    ws.merge_range(2, 0, 3, 0, "Materi", &Format::new())?;
    ws.merge_range(2, 1, 3, 5, "", &mat_fmt)?;
    ws.write_string(4, 0, "KKTP")?;
    ws.write_blank(4, 2, &kktp_fmt)?;
    for (idx, label) in ["No", "ID Siswa", "NIS", "Nisn", "Nama", "Nilai"]
        .iter()
        .enumerate()
    {
        ws.write_string(5, u16::try_from(idx)?, *label)?;
    }
    write_template_students(ws, students, &score_fmt)?;
    ws.protect_with_options(&ProtectionOptions::default());
    Ok(())
}

fn write_template_students(
    ws: &mut rust_xlsxwriter::Worksheet,
    students: &[(&str, &str, &str)],
    score_fmt: &Format,
) -> Result<(), Box<dyn std::error::Error>> {
    for (idx, (nis, nisn, name)) in students.iter().enumerate() {
        let row = u32::try_from(6 + idx)?;
        ws.write_number(row, 0, f64::from(u32::try_from(idx + 1)?))?;
        ws.write_string(row, 1, format!("rdm-id-{}", idx + 1))?;
        if !nis.is_empty() {
            ws.write_string(row, 2, *nis)?;
        }
        if !nisn.is_empty() {
            ws.write_string(row, 3, *nisn)?;
        }
        ws.write_string(row, 4, *name)?;
        ws.write_blank(row, 5, score_fmt)?;
    }
    if !students.is_empty() {
        let validation = DataValidation::new()
            .allow_whole_number(DataValidationRule::Between(0, 100))
            .ignore_blank(true);
        let last_row = u32::try_from(6 + students.len() - 1)?;
        ws.add_data_validation(6, 5, last_row, 5, &validation)?;
    }
    Ok(())
}

pub(crate) fn build_styled_template(
    kind: &str,
    class_subject: &str,
    students: &[(&str, &str, &str)],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    build_styled_template_sheets(kind, class_subject, students, 15)
}

pub(crate) fn build_styled_template_sheets(
    kind: &str,
    class_subject: &str,
    students: &[(&str, &str, &str)],
    summative_sheet_count: usize,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut wb = Workbook::new();
    let title = if kind == "sas" {
        "Nilai SAS"
    } else {
        "Nilai Sumatif"
    };
    let sheet_names: Vec<String> = if kind == "sas" {
        vec!["SAS 1".to_owned()]
    } else {
        (1..=summative_sheet_count)
            .map(|i| format!("SUM {i}"))
            .collect()
    };
    for sheet_name in sheet_names {
        let ws = wb.add_worksheet();
        write_template_sheet(ws, &sheet_name, title, class_subject, students)?;
    }
    Ok(wb.save_to_buffer()?)
}

pub(crate) fn upsert_zip_entries(
    zip_bytes: &[u8],
    replacements: &[(&str, &[u8])],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut archive = ZipArchive::new(Cursor::new(zip_bytes))?;
    let mut out = Cursor::new(Vec::new());
    let mut written = std::collections::HashSet::new();
    {
        let mut writer = ZipWriter::new(&mut out);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for idx in 0..archive.len() {
            let name = archive.by_index_raw(idx)?.name()?.into_owned();
            if let Some((_, content)) = replacements.iter().find(|(k, _)| *k == name) {
                writer.start_file(&name, opts)?;
                writer.write_all(content)?;
                written.insert(name);
            } else {
                writer.raw_copy_file(archive.by_index_raw(idx)?)?;
            }
        }
        for (name, content) in replacements {
            if !written.contains(*name) {
                writer.start_file(*name, opts)?;
                writer.write_all(content)?;
            }
        }
        writer.finish()?;
    }
    Ok(out.into_inner())
}

pub(crate) fn extract_cell_style_attr(sheet_xml: &str, cell_ref: &str) -> Option<String> {
    let needle = format!("r=\"{cell_ref}\"");
    let start = sheet_xml.find(&needle)?;
    let tail = &sheet_xml[start..];
    let gt = tail.find('>')?;
    let tag = &tail[..gt];
    let s_pos = tag.find("s=\"")?;
    let rest = &tag[s_pos + 3..];
    let end = rest.find('"')?;
    Some(rest[..end].to_owned())
}

pub(crate) fn replace_zip_entry(
    zip_bytes: &[u8],
    entry_name: &str,
    new_content: &[u8],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    upsert_zip_entries(zip_bytes, &[(entry_name, new_content)])
}

pub(crate) fn read_zip_entry_string(
    zip_bytes: &[u8],
    entry_name: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut archive = ZipArchive::new(Cursor::new(zip_bytes))?;
    let mut entry = archive.by_name(entry_name)?;
    let mut text = String::new();
    entry.read_to_string(&mut text)?;
    Ok(text)
}
