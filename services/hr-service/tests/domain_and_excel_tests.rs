use std::collections::HashMap;
use std::io::Cursor;
use std::sync::{Arc, Mutex};

use argon2::password_hash::phc::PasswordHash;
use argon2::{Argon2, PasswordVerifier};
use async_trait::async_trait;
use axum::body::to_bytes;
use axum::extract::OriginalUri;
use axum::http::{Method, Uri};
use axum::response::IntoResponse;
use calamine::{Data, DataType, Reader, SheetVisible, Xlsx};
use chrono::NaiveDate;
use hr_service::modules::payroll::audit::{
    ACTION_PAYSLIP_DENIED, ACTION_RUN_CREATE, PAYROLL_AUDIT_RESOURCE, assert_payroll_permission,
    record_payroll_audit,
};
use hr_service::modules::payroll::domain::{
    AttendanceDriver, EffectiveAssignment, MAX_MONEY_AMOUNT, PayrollRunStatus, PayslipNetChange,
    PayslipNetSnapshot, SalaryComponentType, assert_approve_allowed, assert_recalculate_allowed,
    assert_submit_allowed, blank_presence_summary, compare_previous_draft, compose_payslip,
    period_end, validate_assignment_value, validate_component_code, validate_component_driver,
    validate_component_name,
};
use hr_service::modules::payroll::error::PayrollHttpError;
use hr_service::platform::presence_lookup::MonthlyPresenceSummary;
use hr_service::shared::date::parse_flexible_date;
use hr_service::shared::excel::parser::{
    MAX_IMPORT_BYTES, MAX_IMPORT_ROWS, ParsedEmployeeRow, parse_employees_xlsx,
};
use hr_service::shared::excel::writer::{
    EmployeeExportRow, build_employees_export, build_import_template,
};
use hr_service::shared::password::{PasswordHasher, random_password};
use http::StatusCode;
use platform_core::audit_log::{AuditLogClient, AuditLogEntry};
use platform_core::auth::AuthenticatedUser;
use platform_core::error::AppError;
use rust_xlsxwriter::{ExcelDateTime, Format, Workbook};
use serde_json::{Value, json};
use uuid::Uuid;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const EXPECTED_TEMPLATE_HEADERS: [&str; 12] = [
    "Nama",
    "NIK",
    "NIP",
    "NUPTK",
    "Status Kepegawaian",
    "Jenis Kelamin",
    "Tempat Lahir",
    "Tanggal Lahir",
    "Email",
    "Telepon",
    "Identifier",
    "Password",
];

const EXPECTED_EXPORT_HEADERS: [&str; 13] = [
    "Nama",
    "NIK",
    "NIP",
    "NUPTK",
    "Status Kepegawaian",
    "Jenis Kelamin",
    "Tempat Lahir",
    "Tanggal Lahir",
    "Email",
    "Telepon",
    "Jabatan",
    "Identifier",
    "Status",
];

fn assert_bad_request(err: &AppError) {
    assert_eq!(err.status_code(), StatusCode::BAD_REQUEST);
}

fn cell_text(cell: &Data) -> String {
    cell.as_string().unwrap_or_default()
}

fn open_xlsx(bytes: &[u8]) -> Result<Xlsx<Cursor<&[u8]>>, Box<dyn std::error::Error>> {
    Ok(Xlsx::new(Cursor::new(bytes))?)
}

fn column_strings(range: &calamine::Range<Data>, col: usize) -> Vec<String> {
    range
        .rows()
        .filter_map(|row| row.get(col).and_then(DataType::as_string))
        .filter(|val| !val.is_empty())
        .collect()
}

fn build_workbook_bytes(
    headers: &[&str],
    rows: &[Vec<&str>],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet();
    for (col, title) in headers.iter().enumerate() {
        sheet.write_string(0, u16::try_from(col)?, *title)?;
    }
    for (r_idx, row) in rows.iter().enumerate() {
        let excel_row = u32::try_from(r_idx + 1)?;
        for (c_idx, val) in row.iter().enumerate() {
            sheet.write_string(excel_row, u16::try_from(c_idx)?, *val)?;
        }
    }
    Ok(wb.save_to_buffer()?)
}

fn build_indonesian_import_fixture() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet();
    for (col, title) in EXPECTED_TEMPLATE_HEADERS.iter().enumerate() {
        sheet.write_string(0, u16::try_from(col)?, *title)?;
    }
    let date_fmt = Format::new().set_num_format("yyyy-mm-dd");
    let serial_dt = ExcelDateTime::from_ymd(1980, 6, 15)?;

    sheet.write_string(1, 0, "Budi Santoso")?;
    sheet.write_string(1, 1, "3578010101700001")?;
    sheet.write_string(1, 2, "198006152005011001")?;
    sheet.write_string(1, 3, "1234567890123456")?;
    sheet.write_string(1, 4, "PNS")?;
    sheet.write_string(1, 5, "L")?;
    sheet.write_string(1, 6, "Surabaya")?;
    sheet.write_datetime_with_format(1, 7, &serial_dt, &date_fmt)?;
    sheet.write_string(1, 8, "budi@example.com")?;
    sheet.write_string(1, 9, "08123456789")?;
    sheet.write_string(1, 10, "")?;
    sheet.write_string(1, 11, "explicit-pass")?;

    sheet.write_string(2, 0, "   ")?;

    sheet.write_string(3, 0, "Siti Aminah")?;
    sheet.write_string(3, 1, "3578010202850002")?;
    sheet.write_string(3, 3, "9876543210123456")?;
    sheet.write_string(3, 4, "")?;
    sheet.write_string(3, 5, "P")?;
    sheet.write_string(3, 6, "Bandung")?;
    sheet.write_string(3, 7, "1985-02-02")?;

    sheet.write_string(4, 0, "Ahmad Fauzi")?;
    sheet.write_string(4, 1, "3578010303900003")?;
    sheet.write_string(4, 5, "other")?;
    sheet.write_string(4, 6, "Garut")?;
    sheet.write_number(4, 7, 32934.0)?;

    Ok(wb.save_to_buffer()?)
}

fn sample_export_rows() -> Result<Vec<EmployeeExportRow>, Box<dyn std::error::Error>> {
    let birth = NaiveDate::from_ymd_opt(1980, 6, 15).ok_or("valid date")?;
    Ok(vec![
        EmployeeExportRow {
            name: "Budi Santoso".to_owned(),
            nik: "3578010101700001".to_owned(),
            nip: Some("198006152005011001".to_owned()),
            nuptk: Some("1234567890123456".to_owned()),
            employment_type_name: "PNS".to_owned(),
            gender: Some("MALE".to_owned()),
            birth_place: "Surabaya".to_owned(),
            birth_date: Some(birth),
            email: Some("budi@example.com".to_owned()),
            phone: Some("081298765432".to_owned()),
            primary_position: Some("Guru".to_owned()),
            identifier: "198006152005011001".to_owned(),
            is_active: true,
        },
        EmployeeExportRow {
            name: "Siti Aminah".to_owned(),
            nik: "3578010202850002".to_owned(),
            nip: None,
            nuptk: None,
            employment_type_name: "Guru Tetap Yayasan".to_owned(),
            gender: Some("FEMALE".to_owned()),
            birth_place: "Bandung".to_owned(),
            birth_date: None,
            email: None,
            phone: None,
            primary_position: None,
            identifier: "siti.aminah".to_owned(),
            is_active: false,
        },
    ])
}

#[test]
fn parse_flexible_date_accepts_iso_and_rfc3339_and_rejects_invalid() -> TestResult {
    let expected = NaiveDate::from_ymd_opt(1980, 6, 15).ok_or("valid date")?;
    assert_eq!(parse_flexible_date("1980-06-15")?, expected);
    assert_eq!(parse_flexible_date(" 1980-06-15 ")?, expected);
    assert_eq!(parse_flexible_date("1980-06-15T00:00:00.000Z")?, expected);
    assert_eq!(parse_flexible_date("1980-06-15T07:00:00+07:00")?, expected);
    assert_eq!(parse_flexible_date("1980-06-15T00:00:00")?, expected);

    let leap = NaiveDate::from_ymd_opt(2024, 2, 29).ok_or("leap date")?;
    assert_eq!(parse_flexible_date("2024-02-29")?, leap);

    for invalid in [
        "1980-02-30",
        "1980-02-30T00:00:00.000Z",
        "2025-02-29",
        "invalid",
        "",
        "1980-06-15Tgarbage",
    ] {
        let err = parse_flexible_date(invalid)
            .err()
            .ok_or_else(|| format!("expected '{invalid}' to fail"))?;
        assert_bad_request(&err);
    }
    Ok(())
}

#[tokio::test]
async fn password_hasher_produces_argon2id_phc_and_verifies() -> TestResult {
    let hasher = PasswordHasher::new(2);
    let hash_a = hasher.hash("S3cretPass!".to_owned()).await?;
    let hash_b = hasher.hash("S3cretPass!".to_owned()).await?;

    assert!(hash_a.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
    assert!(hash_b.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
    assert_ne!(hash_a, hash_b);

    let parsed = PasswordHash::new(&hash_a).map_err(|err| err.to_string())?;
    Argon2::default()
        .verify_password(b"S3cretPass!", &parsed)
        .map_err(|err| err.to_string())?;
    assert!(
        Argon2::default()
            .verify_password(b"wrong-password", &parsed)
            .is_err()
    );
    Ok(())
}

#[tokio::test]
async fn password_hasher_handles_concurrency_and_clamps_zero_permits() -> TestResult {
    let hasher = Arc::new(PasswordHasher::new(2));
    let mut handles = Vec::with_capacity(6);
    for idx in 0..6 {
        let worker = Arc::clone(&hasher);
        handles.push(tokio::spawn(async move {
            let pw = format!("concurrent-secret-{idx}");
            let phc = worker.hash(pw.clone()).await?;
            Ok::<(String, String), AppError>((pw, phc))
        }));
    }
    for handle in handles {
        let (pw, phc) = handle.await??;
        assert!(phc.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
        let parsed = PasswordHash::new(&phc).map_err(|err| err.to_string())?;
        Argon2::default()
            .verify_password(pw.as_bytes(), &parsed)
            .map_err(|err| err.to_string())?;
    }

    let clamped = PasswordHasher::new(0);
    let clamped_phc = clamped.hash("clamped-secret".to_owned()).await?;
    assert!(clamped_phc.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
    Ok(())
}

#[test]
fn random_password_returns_32_distinct_url_safe_chars() {
    let first = random_password();
    let second = random_password();
    assert_eq!(first.len(), 32);
    assert_eq!(second.len(), 32);
    assert_ne!(first, second);
    assert!(
        first
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    );
}

#[test]
fn build_import_template_supports_over_30_codes_with_hidden_referensi_sheet() -> TestResult {
    let codes: Vec<String> = (1..=32)
        .map(|i| format!("STATUS_KEPEGAWAIAN_{i:02}"))
        .collect();
    assert!(codes.iter().map(String::len).sum::<usize>() > 300);

    let bytes = build_import_template(&codes)?;
    let mut wb = open_xlsx(&bytes)?;
    assert_eq!(
        wb.sheet_names(),
        vec!["Template Import Pegawai", "Referensi"]
    );
    let meta = wb.sheets_metadata();
    assert_eq!(meta[0].visible, SheetVisible::Visible);
    assert_eq!(meta[1].visible, SheetVisible::Hidden);

    let sheet0 = wb.worksheet_range("Template Import Pegawai")?;
    let headers: Vec<String> = sheet0
        .rows()
        .next()
        .ok_or("missing header row")?
        .iter()
        .map(cell_text)
        .collect();
    assert_eq!(headers, EXPECTED_TEMPLATE_HEADERS);

    let ref_sheet = wb.worksheet_range("Referensi")?;
    assert_eq!(column_strings(&ref_sheet, 0), codes);
    assert_eq!(column_strings(&ref_sheet, 1), vec!["L", "P"]);

    let parsed = parse_employees_xlsx(&bytes)?;
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].employment_type_code, "STATUS_KEPEGAWAIAN_01");
    assert_eq!(parsed[0].gender.as_deref(), Some("MALE"));
    assert_eq!(parsed[0].birth_date, "1990-01-01");
    Ok(())
}

#[test]
fn build_import_template_falls_back_to_default_codes_when_empty() -> TestResult {
    let bytes = build_import_template(&[])?;
    let mut wb = open_xlsx(&bytes)?;
    let ref_sheet = wb.worksheet_range("Referensi")?;
    assert_eq!(
        column_strings(&ref_sheet, 0),
        vec!["PNS", "PPPK", "GTY", "GTT", "PTY", "PTT"]
    );

    let parsed = parse_employees_xlsx(&bytes)?;
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].employment_type_code, "PNS");
    Ok(())
}

#[test]
fn parse_employees_xlsx_maps_indonesian_headers_and_serial_dates() -> TestResult {
    let bytes = build_indonesian_import_fixture()?;
    let rows: Vec<ParsedEmployeeRow> = parse_employees_xlsx(&bytes)?;
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[0],
        ParsedEmployeeRow {
            identifier: "198006152005011001".to_owned(),
            password: "explicit-pass".to_owned(),
            name: "Budi Santoso".to_owned(),
            nik: "3578010101700001".to_owned(),
            gender: Some("MALE".to_owned()),
            birth_place: "Surabaya".to_owned(),
            birth_date: "1980-06-15".to_owned(),
            email: Some("budi@example.com".to_owned()),
            phone: Some("08123456789".to_owned()),
            nip: Some("198006152005011001".to_owned()),
            nuptk: Some("1234567890123456".to_owned()),
            employment_type_code: "PNS".to_owned(),
        }
    );
    assert_eq!(rows[2].birth_date, "1990-03-02");
    Ok(())
}

#[test]
fn parse_employees_xlsx_applies_fallbacks_and_skips_blank_rows() -> TestResult {
    let bytes = build_indonesian_import_fixture()?;
    let rows = parse_employees_xlsx(&bytes)?;
    assert_eq!(rows.len(), 3);

    assert_eq!(rows[1].identifier, "9876543210123456");
    assert_eq!(rows[1].password.len(), 32);
    assert_eq!(rows[1].gender.as_deref(), Some("FEMALE"));
    assert_eq!(rows[1].employment_type_code, "");
    assert_eq!(rows[1].nip, None);

    assert_eq!(rows[2].identifier, "3578010303900003");
    assert_eq!(rows[2].gender.as_deref(), Some("OTHER"));
    Ok(())
}

#[test]
fn parse_employees_xlsx_maps_english_header_aliases() -> TestResult {
    let bytes = build_workbook_bytes(
        &[
            "name",
            "nik",
            "nip",
            "nuptk",
            "employmentStatus",
            "gender",
            "birthPlace",
            "birthDate",
            "email",
            "phone",
            "username",
            "password",
        ],
        &[vec![
            "Dedi Kurniawan",
            "3205010101880001",
            "",
            "",
            "GTY",
            "l",
            "Tasikmalaya",
            "1988-01-01",
            "dedi@example.com",
            "0811111111",
            "dedi.k",
            "pass123456",
        ]],
    )?;
    let rows = parse_employees_xlsx(&bytes)?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "Dedi Kurniawan");
    assert_eq!(rows[0].identifier, "dedi.k");
    assert_eq!(rows[0].password, "pass123456");
    assert_eq!(rows[0].employment_type_code, "GTY");
    assert_eq!(rows[0].gender.as_deref(), Some("MALE"));
    assert_eq!(rows[0].birth_place, "Tasikmalaya");
    assert_eq!(rows[0].birth_date, "1988-01-01");

    let by_code = build_workbook_bytes(
        &["name", "nik", "employmentTypeCode"],
        &[vec!["Rina", "3205010101910002", "PPPK"]],
    )?;
    assert_eq!(
        parse_employees_xlsx(&by_code)?[0].employment_type_code,
        "PPPK"
    );
    Ok(())
}

#[test]
fn parse_employees_xlsx_rejects_invalid_and_oversized_inputs() -> TestResult {
    for bad_bytes in [&[][..], b"not-a-zip-archive", b"PK\x03\x04corrupt-data"] {
        let err = parse_employees_xlsx(bad_bytes)
            .err()
            .ok_or("expected invalid bytes to fail")?;
        assert_bad_request(&err);
    }

    let mut oversized = vec![0_u8; MAX_IMPORT_BYTES + 1];
    oversized[..4].copy_from_slice(b"PK\x03\x04");
    assert_bad_request(
        &parse_employees_xlsx(&oversized)
            .err()
            .ok_or("expected > 5 MiB to fail")?,
    );

    let headers_only = build_workbook_bytes(&["Nama", "NIK"], &[])?;
    let blank_only = build_workbook_bytes(&["Nama", "NIK"], &[vec![" ", ""]])?;
    let mut missing_row1_wb = Workbook::new();
    let missing_row1_sheet = missing_row1_wb.add_worksheet();
    missing_row1_sheet.write_string(1, 0, "Nama")?;
    missing_row1_sheet.write_string(2, 0, "Budi")?;
    let missing_row1 = missing_row1_wb.save_to_buffer()?;
    for empty_xlsx in [headers_only, blank_only, missing_row1] {
        let err = parse_employees_xlsx(&empty_xlsx)
            .err()
            .ok_or("expected empty sheet to fail")?;
        assert_bad_request(&err);
        assert_eq!(
            err.to_string(),
            "Excel file is empty or has no valid data rows"
        );
    }
    Ok(())
}

#[test]
fn parse_employees_xlsx_rejects_more_than_1000_rows_with_too_many_rows() -> TestResult {
    let headers = ["Nama", "NIK", "Status Kepegawaian"];
    let max_rows: Vec<Vec<&str>> = (0..MAX_IMPORT_ROWS)
        .map(|_| vec!["Pegawai", "3205010101900001", "PNS"])
        .collect();
    let ok_bytes = build_workbook_bytes(&headers, &max_rows)?;
    assert_eq!(parse_employees_xlsx(&ok_bytes)?.len(), MAX_IMPORT_ROWS);

    let mut too_many = max_rows;
    too_many.push(vec!["Pegawai Extra", "3205010101900002", "PNS"]);
    let bad_bytes = build_workbook_bytes(&headers, &too_many)?;
    let err = parse_employees_xlsx(&bad_bytes)
        .err()
        .ok_or("expected 1001 rows to fail")?;
    assert_bad_request(&err);
    assert!(matches!(
        err,
        AppError::BadRequest {
            code: Some(ref code),
            ..
        } if code == "TOO_MANY_ROWS"
    ));
    Ok(())
}

#[test]
fn build_employees_export_writes_13_columns_and_round_trips() -> TestResult {
    let bytes = build_employees_export(&sample_export_rows()?)?;
    let mut wb = open_xlsx(&bytes)?;
    assert_eq!(wb.sheet_names(), vec!["Employees"]);
    let range = wb.worksheet_range("Employees")?;
    let collected: Vec<Vec<String>> = range
        .rows()
        .map(|row| row.iter().map(cell_text).collect())
        .collect();

    assert_eq!(collected.len(), 3);
    assert_eq!(collected[0], EXPECTED_EXPORT_HEADERS);
    assert_eq!(
        collected[1],
        vec![
            "Budi Santoso",
            "3578010101700001",
            "198006152005011001",
            "1234567890123456",
            "PNS",
            "L",
            "Surabaya",
            "1980-06-15",
            "budi@example.com",
            "081298765432",
            "Guru",
            "198006152005011001",
            "Aktif",
        ]
    );
    assert_eq!(
        collected[2],
        vec![
            "Siti Aminah",
            "3578010202850002",
            "",
            "",
            "Guru Tetap Yayasan",
            "P",
            "Bandung",
            "",
            "",
            "",
            "",
            "siti.aminah",
            "Nonaktif",
        ]
    );
    Ok(())
}

#[test]
fn build_employees_export_empty_slice_writes_header_row() -> TestResult {
    let bytes = build_employees_export(&[])?;
    let mut wb = open_xlsx(&bytes)?;
    assert_eq!(wb.sheet_names(), vec!["Employees"]);
    let range = wb.worksheet_range("Employees")?;
    let collected: Vec<Vec<String>> = range
        .rows()
        .map(|row| row.iter().map(cell_text).collect())
        .collect();
    assert_eq!(collected.len(), 1);
    assert_eq!(collected[0], EXPECTED_EXPORT_HEADERS);
    Ok(())
}

struct RecordingAuditClient {
    entries: Mutex<Vec<AuditLogEntry>>,
    fail: bool,
}

impl RecordingAuditClient {
    fn new(fail: bool) -> Self {
        Self {
            entries: Mutex::new(Vec::new()),
            fail,
        }
    }

    fn take(&self) -> Result<Vec<AuditLogEntry>, Box<dyn std::error::Error>> {
        let guard = self
            .entries
            .lock()
            .map_err(|_| "audit lock poisoned".to_owned())?;
        Ok(guard.clone())
    }
}

#[async_trait]
impl AuditLogClient for RecordingAuditClient {
    async fn create(&self, entry: AuditLogEntry) -> Result<(), AppError> {
        if let Ok(mut guard) = self.entries.lock() {
            guard.push(entry);
        }
        if self.fail {
            return Err(AppError::service_unavailable("audit down"));
        }
        Ok(())
    }
}

fn effective_row(
    user_id: Uuid,
    code: &str,
    comp_type: SalaryComponentType,
    driver: Option<AttendanceDriver>,
    amount: Option<i64>,
    rate: Option<i64>,
) -> Result<EffectiveAssignment, Box<dyn std::error::Error>> {
    Ok(EffectiveAssignment {
        user_id,
        component_id: Uuid::new_v4(),
        component_code: code.to_owned(),
        component_name: format!("Comp {code}"),
        component_type: comp_type,
        driver,
        amount,
        rate,
        effective_from: NaiveDate::from_ymd_opt(2026, 1, 1).ok_or("valid date")?,
    })
}

fn full_presence_summary(user_id: Uuid) -> MonthlyPresenceSummary {
    MonthlyPresenceSummary {
        user_id,
        present_days: 20,
        absent_days: 2,
        late_count: 3,
        late_minutes: 45,
        early_leave_count: 1,
        leave_days: 4,
        official_duty_days: 5,
    }
}

#[test]
fn payroll_period_end_handles_leap_and_common_years() -> TestResult {
    assert_eq!(
        period_end(2026, 2)?,
        NaiveDate::from_ymd_opt(2026, 2, 28).ok_or("valid")?
    );
    assert_eq!(
        period_end(2028, 2)?,
        NaiveDate::from_ymd_opt(2028, 2, 29).ok_or("valid")?
    );
    assert_eq!(
        period_end(2000, 2)?,
        NaiveDate::from_ymd_opt(2000, 2, 29).ok_or("valid")?
    );
    assert_eq!(
        period_end(2100, 2)?,
        NaiveDate::from_ymd_opt(2100, 2, 28).ok_or("valid")?
    );
    assert_eq!(
        period_end(2026, 12)?,
        NaiveDate::from_ymd_opt(2026, 12, 31).ok_or("valid")?
    );
    for invalid_month in [0, 13] {
        let err = period_end(2026, invalid_month)
            .err()
            .ok_or("expected invalid month to fail")?;
        assert_bad_request(&err);
    }
    Ok(())
}

#[test]
fn payroll_component_code_and_name_validation() -> TestResult {
    for valid in ["AB", "GAPOK", "POT_ALPA_1", &"A".repeat(30)] {
        assert_eq!(validate_component_code(valid)?, valid);
    }
    for invalid in [
        "",
        "A",
        "1ABC",
        "gapok",
        "POT-ALPA",
        " GAPOK",
        &"A".repeat(31),
    ] {
        let err = validate_component_code(invalid)
            .err()
            .ok_or_else(|| format!("expected '{invalid}' to fail"))?;
        assert_bad_request(&err);
    }
    assert_eq!(validate_component_name("  Gaji Pokok  ")?, "Gaji Pokok");
    assert_eq!(validate_component_name(&"x".repeat(100))?.len(), 100);
    for bad_name in ["", " ", "A", &"x".repeat(101)] {
        let err = validate_component_name(bad_name)
            .err()
            .ok_or("expected bad name to fail")?;
        assert_bad_request(&err);
    }
    Ok(())
}

#[test]
fn payroll_validate_component_driver_enforces_coherence() -> TestResult {
    assert!(
        validate_component_driver(
            SalaryComponentType::AttendanceDriven,
            Some(AttendanceDriver::PresentDays)
        )
        .is_ok()
    );
    assert!(validate_component_driver(SalaryComponentType::Deduction, None).is_ok());
    assert!(
        validate_component_driver(
            SalaryComponentType::Deduction,
            Some(AttendanceDriver::AbsentDays)
        )
        .is_ok()
    );
    assert!(validate_component_driver(SalaryComponentType::Base, None).is_ok());
    assert!(validate_component_driver(SalaryComponentType::Allowance, None).is_ok());

    for (comp_type, driver) in [
        (SalaryComponentType::AttendanceDriven, None),
        (
            SalaryComponentType::Base,
            Some(AttendanceDriver::PresentDays),
        ),
        (
            SalaryComponentType::Allowance,
            Some(AttendanceDriver::LateCount),
        ),
    ] {
        let err = validate_component_driver(comp_type, driver)
            .err()
            .ok_or("expected incoherent driver to fail")?;
        assert_eq!(err.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
    }
    Ok(())
}

#[test]
fn payroll_validate_assignment_value_enforces_driver_and_bounds() -> TestResult {
    assert!(validate_assignment_value(true, None, Some(0)).is_ok());
    assert!(validate_assignment_value(true, None, Some(MAX_MONEY_AMOUNT)).is_ok());
    assert!(validate_assignment_value(false, Some(0), None).is_ok());
    assert!(validate_assignment_value(false, Some(MAX_MONEY_AMOUNT), None).is_ok());

    for (has_driver, amount, rate) in [
        (true, None, None),
        (true, Some(100), None),
        (true, Some(100), Some(100)),
        (true, None, Some(-1)),
        (true, None, Some(MAX_MONEY_AMOUNT + 1)),
        (false, None, None),
        (false, None, Some(100)),
        (false, Some(100), Some(100)),
        (false, Some(-1), None),
        (false, Some(MAX_MONEY_AMOUNT + 1), None),
    ] {
        let err = validate_assignment_value(has_driver, amount, rate)
            .err()
            .ok_or("expected invalid assignment value to fail")?;
        assert_eq!(err.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
    }
    Ok(())
}

fn fixed_row(
    uid: Uuid,
    code: &str,
    comp_type: SalaryComponentType,
    amount: Option<i64>,
) -> Result<EffectiveAssignment, Box<dyn std::error::Error>> {
    effective_row(uid, code, comp_type, None, amount, None)
}

fn driven_row(
    uid: Uuid,
    code: &str,
    comp_type: SalaryComponentType,
    driver: AttendanceDriver,
    rate: Option<i64>,
) -> Result<EffectiveAssignment, Box<dyn std::error::Error>> {
    effective_row(uid, code, comp_type, Some(driver), None, rate)
}

fn base_slip(
    uid: Uuid,
    amount: i64,
) -> Result<hr_service::modules::payroll::domain::ComposedPayslip, Box<dyn std::error::Error>> {
    let row = fixed_row(uid, "GAPOK", SalaryComponentType::Base, Some(amount))?;
    Ok(compose_payslip(uid, &[row], &blank_presence_summary(uid))?)
}

#[test]
fn payroll_compose_payslip_computes_exact_i64_reconciliation() -> TestResult {
    let uid = Uuid::new_v4();
    let summary = full_presence_summary(uid);
    let assignments = vec![
        fixed_row(uid, "GAPOK", SalaryComponentType::Base, Some(3_000_000))?,
        fixed_row(uid, "TUNJ", SalaryComponentType::Allowance, Some(500_000))?,
        driven_row(
            uid,
            "HADIR",
            SalaryComponentType::AttendanceDriven,
            AttendanceDriver::PresentDays,
            Some(25_000),
        )?,
        driven_row(
            uid,
            "DINAS",
            SalaryComponentType::AttendanceDriven,
            AttendanceDriver::OfficialDutyDays,
            Some(40_000),
        )?,
        fixed_row(uid, "BPJS", SalaryComponentType::Deduction, Some(150_000))?,
        driven_row(
            uid,
            "POT_ALPA",
            SalaryComponentType::Deduction,
            AttendanceDriver::AbsentDays,
            Some(100_000),
        )?,
        driven_row(
            uid,
            "POT_TELAT_MNT",
            SalaryComponentType::Deduction,
            AttendanceDriver::LateMinutes,
            Some(1_000),
        )?,
    ];
    let slip = compose_payslip(uid, &assignments, &summary)?;
    assert_eq!(slip.gross, 4_200_000);
    assert_eq!(slip.deductions, 395_000);
    assert_eq!(slip.net, 3_805_000);
    assert_eq!(slip.gross - slip.deductions, slip.net);
    assert_eq!(slip.lines.len(), 7);
    assert_eq!(slip.lines[2].driver_count, Some(20));
    assert_eq!(slip.lines[2].amount, 500_000);
    Ok(())
}

#[test]
fn payroll_compose_payslip_allows_negative_net_and_covers_all_drivers() -> TestResult {
    let uid = Uuid::new_v4();
    let summary = full_presence_summary(uid);
    let assignments = vec![
        fixed_row(uid, "GAPOK", SalaryComponentType::Base, Some(100_000))?,
        driven_row(
            uid,
            "POT_TELAT",
            SalaryComponentType::Deduction,
            AttendanceDriver::LateCount,
            Some(50_000),
        )?,
        driven_row(
            uid,
            "POT_PULANG",
            SalaryComponentType::Deduction,
            AttendanceDriver::EarlyLeaveCount,
            Some(25_000),
        )?,
        driven_row(
            uid,
            "POT_CUTI",
            SalaryComponentType::Deduction,
            AttendanceDriver::LeaveDays,
            Some(10_000),
        )?,
    ];
    let slip = compose_payslip(uid, &assignments, &summary)?;
    assert_eq!(slip.gross, 100_000);
    assert_eq!(slip.deductions, 215_000);
    assert_eq!(slip.net, -115_000);
    assert_eq!(slip.gross - slip.deductions, slip.net);
    Ok(())
}

#[test]
fn payroll_compose_payslip_rejects_missing_values_and_overflow() -> TestResult {
    let uid = Uuid::new_v4();
    let summary = full_presence_summary(uid);
    let cases = [
        vec![driven_row(
            uid,
            "HADIR",
            SalaryComponentType::AttendanceDriven,
            AttendanceDriver::PresentDays,
            None,
        )?],
        vec![fixed_row(uid, "GAPOK", SalaryComponentType::Base, None)?],
        vec![driven_row(
            uid,
            "HUGE",
            SalaryComponentType::AttendanceDriven,
            AttendanceDriver::PresentDays,
            Some(i64::MAX),
        )?],
        vec![
            fixed_row(uid, "G1", SalaryComponentType::Base, Some(i64::MAX))?,
            fixed_row(uid, "G2", SalaryComponentType::Allowance, Some(1))?,
        ],
    ];
    for rows in cases {
        let err = compose_payslip(uid, &rows, &summary)
            .err()
            .ok_or("expected compose_payslip 422 error")?;
        assert_eq!(err.status_code(), StatusCode::UNPROCESSABLE_ENTITY);
    }
    Ok(())
}

fn snapshot(user_id: Uuid, name: Option<&str>, net: i64) -> PayslipNetSnapshot {
    PayslipNetSnapshot {
        user_id,
        display_name: name.map(str::to_owned),
        net,
    }
}

fn net_change(
    user_id: Uuid,
    name: Option<&str>,
    previous_net: i64,
    current_net: i64,
) -> PayslipNetChange {
    PayslipNetChange {
        user_id,
        display_name: name.map(str::to_owned),
        previous_net,
        current_net,
    }
}

#[test]
fn payroll_compare_previous_draft_reports_only_changed_nets() -> TestResult {
    let (alice, bob, charlie, diana, evan) = (
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
        Uuid::new_v4(),
    );
    let before = vec![
        snapshot(alice, Some("Alice Old"), 3_000_000),
        snapshot(bob, Some("Bob Snapshot"), 2_000_000),
        snapshot(diana, Some("Diana Departed"), 1_500_000),
        snapshot(evan, Some("Evan Zero"), 0),
    ];
    let after = vec![
        base_slip(alice, 3_000_000)?,
        base_slip(bob, 2_500_000)?,
        base_slip(charlie, 1_000_000)?,
    ];
    let names = HashMap::from([(charlie, "Charlie New".to_owned())]);

    let diff = compare_previous_draft(&before, &after, &names);
    let after_total: i64 = after.iter().map(|s| s.net).sum();
    let delta_sum: i64 = diff
        .changed_payslips
        .iter()
        .map(|c| c.current_net - c.previous_net)
        .sum();
    assert_eq!(diff.net, 6_500_000);
    assert_eq!(after_total - diff.net, delta_sum);
    assert_eq!(
        diff.changed_payslips,
        vec![
            net_change(bob, Some("Bob Snapshot"), 2_000_000, 2_500_000),
            net_change(charlie, Some("Charlie New"), 0, 1_000_000),
            net_change(diana, Some("Diana Departed"), 1_500_000, 0),
        ]
    );
    Ok(())
}

#[test]
fn payroll_run_status_transition_guards_enforce_lifecycle_and_maker_checker() -> TestResult {
    let maker = Uuid::new_v4();
    let checker = Uuid::new_v4();

    assert!(assert_recalculate_allowed(PayrollRunStatus::Draft).is_ok());
    assert_eq!(
        assert_recalculate_allowed(PayrollRunStatus::Submitted)
            .err()
            .ok_or("expected conflict")?
            .status_code(),
        StatusCode::CONFLICT
    );
    let recalc_approved = assert_recalculate_allowed(PayrollRunStatus::Approved)
        .err()
        .ok_or("expected conflict")?;
    assert_eq!(recalc_approved.status_code(), StatusCode::CONFLICT);
    assert!(recalc_approved.to_string().contains("adjustment"));

    assert!(assert_submit_allowed(PayrollRunStatus::Draft).is_ok());
    assert_eq!(
        assert_submit_allowed(PayrollRunStatus::Submitted)
            .err()
            .ok_or("expected conflict")?
            .status_code(),
        StatusCode::CONFLICT
    );
    let submit_approved = assert_submit_allowed(PayrollRunStatus::Approved)
        .err()
        .ok_or("expected conflict")?;
    assert_eq!(submit_approved.status_code(), StatusCode::CONFLICT);
    assert!(submit_approved.to_string().contains("adjustment"));

    assert_eq!(
        assert_approve_allowed(PayrollRunStatus::Draft, maker, checker)
            .err()
            .ok_or("expected conflict")?
            .status_code(),
        StatusCode::CONFLICT
    );
    let approve_approved = assert_approve_allowed(PayrollRunStatus::Approved, maker, checker)
        .err()
        .ok_or("expected conflict")?;
    assert_eq!(approve_approved.status_code(), StatusCode::CONFLICT);
    assert!(approve_approved.to_string().contains("adjustment"));

    let self_approve = assert_approve_allowed(PayrollRunStatus::Submitted, maker, maker)
        .err()
        .ok_or("expected 403")?;
    assert_eq!(self_approve.status_code(), StatusCode::FORBIDDEN);
    assert!(assert_approve_allowed(PayrollRunStatus::Submitted, maker, checker).is_ok());
    Ok(())
}

#[tokio::test]
async fn payroll_http_error_renders_422_envelope_and_transparent_app_errors() -> TestResult {
    let plain = PayrollHttpError::unprocessable("DRIVER_REQUIRED", "Need driver").into_response();
    assert_eq!(plain.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let plain_body: Value = serde_json::from_slice(&to_bytes(plain.into_body(), 1024).await?)?;
    assert_eq!(
        plain_body,
        json!({
            "statusCode": 422,
            "code": "DRIVER_REQUIRED",
            "message": "Need driver",
            "data": null
        })
    );

    let with_emps = PayrollHttpError::unprocessable_with_employees(
        "UNCONFIGURED_EMPLOYEES",
        "The following employees have no salary components",
        vec!["Budi".to_owned(), "Siti".to_owned()],
    )
    .into_response();
    assert_eq!(with_emps.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let emps_body: Value = serde_json::from_slice(&to_bytes(with_emps.into_body(), 1024).await?)?;
    assert_eq!(
        emps_body,
        json!({
            "statusCode": 422,
            "code": "UNCONFIGURED_EMPLOYEES",
            "message": "The following employees have no salary components",
            "employees": ["Budi", "Siti"],
            "data": null
        })
    );

    let conflict = PayrollHttpError::from(AppError::conflict("DUP", "Conflict")).into_response();
    assert_eq!(conflict.status(), StatusCode::CONFLICT);
    Ok(())
}

#[tokio::test]
async fn payroll_audit_records_denied_on_403_and_swallows_upstream_errors() -> TestResult {
    let client = RecordingAuditClient::new(false);
    let uri = OriginalUri(Uri::from_static("/payroll/runs/abc?year=2026"));
    let method = Method::GET;
    let user = AuthenticatedUser {
        user_id: "user-1".to_owned(),
        identifier: "u1".to_owned(),
        session_id: "s1".to_owned(),
        roles: vec![],
        permissions: vec!["payroll-runs.read".to_owned()],
    };

    assert!(
        assert_payroll_permission(&client, &user, &["payroll-runs.read"], None, &uri, &method)
            .await
            .is_ok()
    );
    assert!(client.take()?.is_empty());

    let run_id = Uuid::new_v4().to_string();
    let err = assert_payroll_permission(
        &client,
        &user,
        &["payroll-runs.approve"],
        Some(&run_id),
        &uri,
        &method,
    )
    .await
    .err()
    .ok_or("expected 403")?;
    assert_eq!(err.status_code(), StatusCode::FORBIDDEN);

    let entries = client.take()?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].resource, PAYROLL_AUDIT_RESOURCE);
    assert_eq!(entries[0].action, ACTION_PAYSLIP_DENIED);
    assert_eq!(entries[0].user_id.as_deref(), Some("user-1"));
    assert_eq!(entries[0].resource_id.as_deref(), Some(run_id.as_str()));
    assert_eq!(
        entries[0].metadata,
        Some(json!({ "path": "/payroll/runs/abc?year=2026", "method": "GET" }))
    );

    let failing_client = RecordingAuditClient::new(true);
    record_payroll_audit(
        &failing_client,
        ACTION_RUN_CREATE,
        Some("user-1"),
        Some(&run_id),
        json!({ "net": 100 }),
    )
    .await;
    assert_eq!(failing_client.take()?.len(), 1);
    Ok(())
}

#[tokio::test]
async fn payroll_audit_denied_drops_non_uuid_resource_id() -> TestResult {
    let client = RecordingAuditClient::new(false);
    let uri = OriginalUri(Uri::from_static("/payroll/runs/not-a-uuid"));
    let method = Method::GET;
    let user = AuthenticatedUser {
        user_id: "user-1".to_owned(),
        identifier: "u1".to_owned(),
        session_id: "s1".to_owned(),
        roles: vec![],
        permissions: vec![],
    };

    let err = assert_payroll_permission(
        &client,
        &user,
        &["payroll-runs.read"],
        Some("not-a-uuid"),
        &uri,
        &method,
    )
    .await
    .err()
    .ok_or("expected 403")?;
    assert_eq!(err.status_code(), StatusCode::FORBIDDEN);

    let entries = client.take()?;
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].resource_id, None);
    assert_eq!(
        entries[0].metadata,
        Some(json!({ "path": "/payroll/runs/not-a-uuid", "method": "GET" }))
    );
    Ok(())
}
