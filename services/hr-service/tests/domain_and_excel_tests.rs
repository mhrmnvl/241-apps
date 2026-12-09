use std::io::Cursor;
use std::sync::Arc;

use argon2::password_hash::PasswordHash;
use argon2::{Argon2, PasswordVerifier};
use calamine::{Data, DataType, Reader, SheetVisible, Xlsx};
use chrono::NaiveDate;
use hr_service::shared::date::parse_flexible_date;
use hr_service::shared::excel::parser::{
    MAX_IMPORT_BYTES, MAX_IMPORT_ROWS, ParsedEmployeeRow, parse_employees_xlsx,
};
use hr_service::shared::excel::writer::{
    EmployeeExportRow, build_employees_export, build_import_template,
};
use hr_service::shared::password::{PasswordHasher, random_password};
use http::StatusCode;
use platform_core::error::AppError;
use rust_xlsxwriter::{ExcelDateTime, Format, Workbook};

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
