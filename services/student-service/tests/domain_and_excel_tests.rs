use std::io::Cursor;

use argon2::password_hash::phc::PasswordHash;
use argon2::{Argon2, PasswordVerifier};
use calamine::{DataType, Reader, SheetVisible, Xlsx};
use chrono::NaiveDate;
use platform_core::error::AppError;
use rust_xlsxwriter::{ExcelDateTime, Format, Workbook};
use student_service::shared::date::parse_flexible_date;
use student_service::shared::excel::parser::parse_students_xlsx;
use student_service::shared::excel::writer::{build_import_template, build_students_export};
use student_service::shared::excel::{ExportStudentRow, MAX_IMPORT_FILE_BYTES};
use student_service::shared::password::{PasswordHasher, random_password};
use tokio::task::JoinSet;

type TestResult = Result<(), Box<dyn std::error::Error>>;

const EXPECTED_EXPORT_HEADERS: [&str; 14] = [
    "NIS",
    "NISN",
    "Nama",
    "NIK",
    "Jenis Kelamin",
    "Tempat Lahir",
    "Tanggal Lahir",
    "Email",
    "Telepon",
    "Tingkat",
    "Kelas",
    "Status",
    "Identifier",
    "Akun Aktif",
];

const EXPECTED_TEMPLATE_HEADERS: [&str; 13] = [
    "NIS",
    "NISN",
    "Nama",
    "NIK",
    "Jenis Kelamin",
    "Tempat Lahir",
    "Tanggal Lahir",
    "Email",
    "Telepon",
    "Tingkat",
    "Kelas",
    "Identifier",
    "Password",
];

fn assert_bad_request<T>(result: Result<T, AppError>) -> TestResult {
    match result {
        Err(AppError::BadRequest { .. }) => Ok(()),
        Err(other) => Err(format!("expected BadRequest, got {other:?}").into()),
        Ok(_) => Err("expected BadRequest error, got Ok".into()),
    }
}

fn generate_60_classrooms() -> Vec<String> {
    let mut codes = Vec::with_capacity(60);
    for grade in ["VII", "VIII", "IX"] {
        for room in 1..=20 {
            codes.push(format!("{grade}-A{room:02}"));
        }
    }
    codes
}

fn build_filled_alias_workbook() -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet().set_name("Import")?;
    let headers = [
        "nis",
        "nisn",
        "Name",
        "nik",
        "Gender",
        "Birth Place",
        "Birth Date",
        "email",
        "Phone",
        "Level",
        "Rombel",
        "Username",
        "Password",
    ];
    for (col, header) in headers.iter().enumerate() {
        sheet.write_string(0, u16::try_from(col)?, *header)?;
    }
    write_first_student_row(sheet)?;
    write_second_student_row(sheet)?;
    Ok(workbook.save_to_buffer()?)
}

fn write_first_student_row(
    sheet: &mut rust_xlsxwriter::Worksheet,
) -> Result<(), Box<dyn std::error::Error>> {
    let date_format = Format::new().set_num_format("yyyy-mm-dd");
    let birth_date = ExcelDateTime::from_ymd(2010, 5, 17)?;
    sheet.write_string(1, 0, "2024001")?;
    sheet.write_string(1, 1, "0012345678")?;
    sheet.write_string(1, 2, "Ahmad Fauzi")?;
    sheet.write_string(1, 3, "3201010101100001")?;
    sheet.write_string(1, 4, "L")?;
    sheet.write_string(1, 5, "Bandung")?;
    sheet.write_datetime_with_format(1, 6, &birth_date, &date_format)?;
    sheet.write_string(1, 7, "ahmad@example.com")?;
    sheet.write_string(1, 8, "08123456789")?;
    sheet.write_number(1, 9, 7.0)?;
    sheet.write_string(1, 10, "VII-A01")?;
    Ok(())
}

fn write_second_student_row(
    sheet: &mut rust_xlsxwriter::Worksheet,
) -> Result<(), Box<dyn std::error::Error>> {
    sheet.write_number(3, 0, 2_024_002.0)?;
    sheet.write_string(3, 1, "0012345679")?;
    sheet.write_string(3, 2, "Siti Aminah")?;
    sheet.write_string(3, 3, "3201010101100002")?;
    sheet.write_string(3, 4, "P")?;
    sheet.write_string(3, 5, "Garut")?;
    sheet.write_string(3, 6, "2011-08-20")?;
    sheet.write_string(3, 9, "8")?;
    sheet.write_string(3, 10, "VIII-A02")?;
    sheet.write_string(3, 11, "siti.custom")?;
    sheet.write_string(3, 12, "SecretPass123")?;
    Ok(())
}

fn build_header_only_xlsx(
    with_whitespace_row: bool,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut workbook = Workbook::new();
    let sheet = workbook.add_worksheet();
    for (col, header) in EXPECTED_TEMPLATE_HEADERS.iter().enumerate() {
        sheet.write_string(0, u16::try_from(col)?, *header)?;
    }
    if with_whitespace_row {
        sheet.write_string(1, 0, "   ")?;
        sheet.write_string(1, 2, " \t ")?;
    }
    Ok(workbook.save_to_buffer()?)
}

fn sample_export_rows() -> Vec<ExportStudentRow> {
    vec![
        ExportStudentRow {
            nis: "2024001".to_owned(),
            nisn: "0012345678".to_owned(),
            name: "Ahmad Fauzi".to_owned(),
            nik: "3201010101100001".to_owned(),
            gender: Some("MALE".to_owned()),
            birth_place: "Bandung".to_owned(),
            birth_date: "2010-05-17".to_owned(),
            email: Some("ahmad@example.com".to_owned()),
            phone: Some("08123456789".to_owned()),
            grade_level: Some(7),
            classroom_code: Some("VII-A".to_owned()),
            status: "ACTIVE".to_owned(),
            identifier: "2024001".to_owned(),
            is_active: true,
        },
        ExportStudentRow {
            nis: "2024002".to_owned(),
            nisn: "0012345679".to_owned(),
            name: "Siti Aminah".to_owned(),
            nik: "3201010101100002".to_owned(),
            gender: Some("FEMALE".to_owned()),
            birth_place: "Garut".to_owned(),
            birth_date: "2011-08-20".to_owned(),
            email: None,
            phone: None,
            grade_level: None,
            classroom_code: None,
            status: "GRADUATED".to_owned(),
            identifier: "siti.aminah".to_owned(),
            is_active: false,
        },
    ]
}

#[test]
fn parse_flexible_date_accepts_iso_date_and_rfc3339_prefix_and_rejects_garbage() -> TestResult {
    let expected = NaiveDate::from_ymd_opt(2010, 5, 17).ok_or("valid test date")?;
    for valid in [
        "2010-05-17",
        " 2010-05-17 ",
        "2010-05-17T00:00:00Z",
        "2010-05-17T00:00:00.000Z",
        "2010-05-17T07:30:00+07:00",
        "2010-05-17T08:00:00",
    ] {
        assert_eq!(parse_flexible_date(valid)?, expected);
    }

    for invalid in [
        "",
        "   ",
        "not-a-date",
        "2010-02-30",
        "2010-13-01",
        "2010/05/17",
        "17-05-2010",
        "2010-05-17garbage",
        "2010-05-17Tgarbage",
    ] {
        assert_bad_request(parse_flexible_date(invalid))?;
    }
    Ok(())
}

#[tokio::test]
async fn password_hasher_produces_argon2id_with_owasp_vps_params_and_respects_semaphore()
-> TestResult {
    let hasher = PasswordHasher::new(2);
    let mut tasks = JoinSet::new();
    for idx in 0..6usize {
        let cloned = hasher.clone();
        tasks.spawn(async move {
            let plain = format!("SantriPass-{idx}");
            let hash = cloned.hash(plain.clone()).await?;
            Ok::<(String, String), AppError>((plain, hash))
        });
    }

    let mut seen_hashes = std::collections::HashSet::new();
    while let Some(joined) = tasks.join_next().await {
        let (plain, hash) = joined??;
        assert!(hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));
        let parsed = PasswordHash::new(&hash).map_err(|err| err.to_string())?;
        Argon2::default()
            .verify_password(plain.as_bytes(), &parsed)
            .map_err(|err| err.to_string())?;
        assert!(
            Argon2::default()
                .verify_password(b"wrong-password", &parsed)
                .is_err()
        );
        assert!(seen_hashes.insert(hash));
    }
    assert_eq!(seen_hashes.len(), 6);

    let clamped = PasswordHasher::new(0);
    let clamped_hash = clamped.hash("clamp-check".to_owned()).await?;
    assert!(clamped_hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"));

    let pwd_a = random_password();
    let pwd_b = random_password();
    assert_eq!(pwd_a.len(), 32);
    assert!(
        pwd_a
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    );
    assert_ne!(pwd_a, pwd_b);
    assert_ne!(pwd_a, "2024001");
    Ok(())
}

#[test]
fn excel_template_with_60_classrooms_exceeding_255_chars_uses_hidden_referensi_sheet_and_round_trips()
-> TestResult {
    let classrooms = generate_60_classrooms();
    assert_eq!(classrooms.len(), 60);
    assert!(classrooms.join(",").len() > 400);

    let template_bytes = build_import_template(&[7, 8, 9], &classrooms)?;
    assert!(template_bytes.starts_with(b"PK\x03\x04"));
    assert_template_workbook_structure(&template_bytes, &classrooms)?;

    let fallback_bytes = build_import_template(&[], &[])?;
    assert!(fallback_bytes.starts_with(b"PK\x03\x04"));

    let parsed_template = parse_students_xlsx(&template_bytes)?;
    assert_eq!(parsed_template.len(), 1);
    assert_eq!(parsed_template[0].gender.as_deref(), Some("MALE"));
    assert_eq!(parsed_template[0].birth_date, "2010-01-01");
    assert_eq!(parsed_template[0].grade, Some(7));
    assert_eq!(
        parsed_template[0].classroom_code.as_deref(),
        Some("VII-A01")
    );

    let filled_bytes = build_filled_alias_workbook()?;
    let rows = parse_students_xlsx(&filled_bytes)?;
    assert_eq!(rows.len(), 2);
    assert_parsed_alias_rows(&rows);
    Ok(())
}

fn assert_template_workbook_structure(bytes: &[u8], classrooms: &[String]) -> TestResult {
    let mut workbook: Xlsx<_> = Xlsx::new(Cursor::new(bytes))?;
    assert_eq!(
        workbook.sheet_names(),
        vec!["Template Import Siswa".to_owned(), "Referensi".to_owned(),]
    );
    let meta = workbook.sheets_metadata();
    assert_eq!(meta[0].visible, SheetVisible::Visible);
    assert_eq!(meta[1].visible, SheetVisible::Hidden);

    let main_range = workbook.worksheet_range("Template Import Siswa")?;
    let mut main_rows = main_range.rows();
    let header_row = main_rows.next().ok_or("missing header row")?;
    let headers: Vec<String> = header_row.iter().map(ToString::to_string).collect();
    assert_eq!(headers, EXPECTED_TEMPLATE_HEADERS);

    let ref_range = workbook.worksheet_range("Referensi")?;
    assert_eq!(
        ref_range.get((0, 0)).and_then(DataType::as_string),
        Some("L".to_owned())
    );
    assert_eq!(
        ref_range.get((1, 0)).and_then(DataType::as_string),
        Some("P".to_owned())
    );
    assert_eq!(ref_range.get((0, 1)).and_then(DataType::as_i64), Some(7));
    assert_eq!(ref_range.get((2, 1)).and_then(DataType::as_i64), Some(9));
    assert_eq!(
        ref_range.get((59, 2)).and_then(DataType::as_string),
        Some(classrooms[59].clone())
    );
    Ok(())
}

fn assert_parsed_alias_rows(rows: &[student_service::shared::excel::ParsedStudentRow]) {
    let first = &rows[0];
    assert_eq!(first.password.len(), 32);
    assert_ne!(first.password, first.nis);
    assert_eq!(
        *first,
        student_service::shared::excel::ParsedStudentRow {
            identifier: "2024001".to_owned(),
            password: first.password.clone(),
            name: "Ahmad Fauzi".to_owned(),
            nik: "3201010101100001".to_owned(),
            gender: Some("MALE".to_owned()),
            birth_place: "Bandung".to_owned(),
            birth_date: "2010-05-17".to_owned(),
            email: Some("ahmad@example.com".to_owned()),
            phone: Some("08123456789".to_owned()),
            grade: Some(7),
            classroom_code: Some("VII-A01".to_owned()),
            nis: "2024001".to_owned(),
            nisn: "0012345678".to_owned(),
        }
    );
    assert_eq!(
        rows[1],
        student_service::shared::excel::ParsedStudentRow {
            identifier: "siti.custom".to_owned(),
            password: "SecretPass123".to_owned(),
            name: "Siti Aminah".to_owned(),
            nik: "3201010101100002".to_owned(),
            gender: Some("FEMALE".to_owned()),
            birth_place: "Garut".to_owned(),
            birth_date: "2011-08-20".to_owned(),
            email: None,
            phone: None,
            grade: Some(8),
            classroom_code: Some("VIII-A02".to_owned()),
            nis: "2024002".to_owned(),
            nisn: "0012345679".to_owned(),
        }
    );
}

#[test]
fn excel_parser_rejects_empty_non_zip_oversized_and_header_only_files() -> TestResult {
    assert_bad_request(parse_students_xlsx(&[]))?;
    assert_bad_request(parse_students_xlsx(b"plain text not a zip archive"))?;
    assert_bad_request(parse_students_xlsx(b"PK\x03\x04corrupted-zip-body"))?;

    let mut oversized = vec![0u8; MAX_IMPORT_FILE_BYTES + 1];
    oversized[..4].copy_from_slice(b"PK\x03\x04");
    assert_bad_request(parse_students_xlsx(&oversized))?;

    let header_only = build_header_only_xlsx(false)?;
    assert_bad_request(parse_students_xlsx(&header_only))?;

    let whitespace_only = build_header_only_xlsx(true)?;
    assert_bad_request(parse_students_xlsx(&whitespace_only))?;
    Ok(())
}

fn expected_export_rows() -> [Vec<&'static str>; 2] {
    [
        vec![
            "2024001",
            "0012345678",
            "Ahmad Fauzi",
            "3201010101100001",
            "L",
            "Bandung",
            "2010-05-17",
            "ahmad@example.com",
            "08123456789",
            "7",
            "VII-A",
            "ACTIVE",
            "2024001",
            "Aktif",
        ],
        vec![
            "2024002",
            "0012345679",
            "Siti Aminah",
            "3201010101100002",
            "P",
            "Garut",
            "2011-08-20",
            "",
            "",
            "",
            "",
            "GRADUATED",
            "siti.aminah",
            "Nonaktif",
        ],
    ]
}

#[test]
fn excel_export_writes_exact_14_indonesian_headers_and_rows() -> TestResult {
    let rows = sample_export_rows();
    let bytes = build_students_export(&rows)?;
    assert!(bytes.starts_with(b"PK\x03\x04"));

    let mut workbook: Xlsx<_> = Xlsx::new(Cursor::new(&bytes))?;
    assert_eq!(workbook.sheet_names(), vec!["Data Siswa".to_owned()]);

    let range = workbook.worksheet_range("Data Siswa")?;
    let extracted: Vec<Vec<String>> = range
        .rows()
        .map(|row| row.iter().map(ToString::to_string).collect())
        .collect();
    let expected = expected_export_rows();
    assert_eq!(extracted.len(), 3);
    assert_eq!(extracted[0], EXPECTED_EXPORT_HEADERS);
    assert_eq!(extracted[1], expected[0]);
    assert_eq!(extracted[2], expected[1]);

    let empty_bytes = build_students_export(&[])?;
    let mut empty_wb: Xlsx<_> = Xlsx::new(Cursor::new(&empty_bytes))?;
    let empty_range = empty_wb.worksheet_range("Data Siswa")?;
    let empty_headers: Vec<String> = empty_range
        .rows()
        .next()
        .ok_or("missing headers on empty export")?
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(empty_headers, EXPECTED_EXPORT_HEADERS);
    Ok(())
}
