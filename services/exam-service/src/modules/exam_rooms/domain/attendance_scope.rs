use std::str::FromStr;

use chrono::{DateTime, Duration, NaiveDate, TimeZone, Utc};
use chrono_tz::Asia::Jakarta;
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::ExamError;
use crate::shared::upload_magic::{DetectedReportFile, REPORT_FILE_MAX_BYTES, detect_report_file};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AttendanceKind {
    Student,
    Supervisor,
    Technician,
}

impl AttendanceKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Student => "STUDENT",
            Self::Supervisor => "SUPERVISOR",
            Self::Technician => "TECHNICIAN",
        }
    }

    pub const fn file_label(self) -> &'static str {
        match self {
            Self::Student => "peserta",
            Self::Supervisor => "pengawas",
            Self::Technician => "teknisi",
        }
    }
}

impl FromStr for AttendanceKind {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "STUDENT" => Ok(Self::Student),
            "SUPERVISOR" => Ok(Self::Supervisor),
            "TECHNICIAN" => Ok(Self::Technician),
            _ => Err(ExamError::bad_request("Jenis daftar hadir tidak valid")),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttendanceScope {
    pub event_id: Uuid,
    pub kind: AttendanceKind,
    pub room_id: Option<Uuid>,
    pub slot_id: Option<Uuid>,
    pub day: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttendanceFile {
    pub id: Uuid,
    pub event_id: Uuid,
    pub kind: AttendanceKind,
    pub room_id: Option<Uuid>,
    pub slot_id: Option<Uuid>,
    pub day: String,
    pub storage_key: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub original_name: String,
    pub uploaded_by_id: Uuid,
    pub uploaded_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct NewAttendanceFile {
    pub event_id: Uuid,
    pub kind: AttendanceKind,
    pub room_id: Option<Uuid>,
    pub slot_id: Option<Uuid>,
    pub day: String,
    pub storage_key: String,
    pub mime_type: String,
    pub size_bytes: i32,
    pub original_name: String,
    pub uploaded_by_id: Uuid,
    pub uploaded_at: DateTime<Utc>,
}

pub fn attendance_scope_key(scope: &AttendanceScope) -> String {
    let room = scope
        .room_id
        .map_or_else(|| "-".to_owned(), |id| id.to_string());
    let slot = scope
        .slot_id
        .map_or_else(|| "-".to_owned(), |id| id.to_string());
    format!(
        "{}:{}:{room}:{slot}:{}",
        scope.event_id,
        scope.kind.as_str(),
        scope.day
    )
}

pub fn is_calendar_day(value: &str) -> bool {
    let b = value.as_bytes();
    if !(b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b[0..4].iter().all(u8::is_ascii_digit)
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[8..10].iter().all(u8::is_ascii_digit))
    {
        return false;
    }
    NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok()
}

pub fn wib_day(instant: DateTime<Utc>) -> String {
    instant
        .with_timezone(&Jakarta)
        .format("%Y-%m-%d")
        .to_string()
}

pub fn local_day_range(instant: DateTime<Utc>, tz: Tz) -> (DateTime<Utc>, DateTime<Utc>) {
    let date = instant.with_timezone(&tz).date_naive();
    let next_date = date + Duration::days(1);
    let resolve = |d: NaiveDate| -> DateTime<Utc> {
        d.and_hms_opt(0, 0, 0)
            .and_then(|dt| tz.from_local_datetime(&dt).earliest())
            .map_or(instant, |dt| dt.with_timezone(&Utc))
    };
    (resolve(date), resolve(next_date))
}

pub fn sanitize_room_code(room_code: &str) -> String {
    room_code
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect()
}

fn format_wib_stamp(instant: DateTime<Utc>) -> String {
    instant
        .with_timezone(&Jakarta)
        .format("%Y%m%d-%H%M")
        .to_string()
}

pub fn attendance_file_name(
    kind: AttendanceKind,
    room_code: Option<&str>,
    uploaded_at: DateTime<Utc>,
    extension: &str,
) -> String {
    let stamp = format_wib_stamp(uploaded_at);
    let code = room_code.map(sanitize_room_code).unwrap_or_default();
    let middle = if code.is_empty() {
        String::new()
    } else {
        format!("{code}-")
    };
    format!(
        "daftar-hadir-{}-{middle}{stamp}.{extension}",
        kind.file_label()
    )
}

pub fn report_file_name(room_code: &str, uploaded_at: DateTime<Utc>, extension: &str) -> String {
    let stamp = format_wib_stamp(uploaded_at);
    let code = sanitize_room_code(room_code);
    format!("berita-acara-{code}-{stamp}.{extension}")
}

pub fn validate_report_upload(
    bytes: &[u8],
    missing_message: &str,
) -> Result<DetectedReportFile, ExamError> {
    if bytes.is_empty() {
        return Err(ExamError::bad_request(missing_message));
    }
    if bytes.len() > REPORT_FILE_MAX_BYTES {
        return Err(ExamError::payload_too_large("Ukuran berkas maksimal 10 MB"));
    }
    detect_report_file(bytes)
        .ok_or_else(|| ExamError::bad_request("Berkas harus PDF, JPG, atau PNG"))
}

pub fn truncate_original_name(name: &str) -> String {
    name.chars().take(255).collect()
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use chrono::TimeZone;
    use chrono_tz::Asia::Jakarta;

    use crate::shared::upload_magic::{REPORT_FILE_MAX_BYTES, ReportFileMime};

    use super::*;

    fn ts(year: i32, month: u32, day: u32, hour: u32, min: u32, sec: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(year, month, day, hour, min, sec)
            .single()
            .unwrap_or_else(Utc::now)
    }

    #[test]
    fn builds_scope_key_with_dashes_for_absent_ids() {
        let event_id = Uuid::from_u128(0x1111_1111_1111_4111_8111_1111_1111_1111);
        let room_id = Uuid::from_u128(0x2222_2222_2222_4222_8222_2222_2222_2222);
        let slot_id = Uuid::from_u128(0x3333_3333_3333_4333_8333_3333_3333_3333);

        let student = AttendanceScope {
            event_id,
            kind: AttendanceKind::Student,
            room_id: Some(room_id),
            slot_id: Some(slot_id),
            day: "2026-11-18".to_owned(),
        };
        assert_eq!(
            attendance_scope_key(&student),
            format!("{event_id}:STUDENT:{room_id}:{slot_id}:2026-11-18")
        );

        let supervisor = AttendanceScope {
            event_id,
            kind: AttendanceKind::Supervisor,
            room_id: None,
            slot_id: None,
            day: "2026-11-18".to_owned(),
        };
        assert_eq!(
            attendance_scope_key(&supervisor),
            format!("{event_id}:SUPERVISOR:-:-:2026-11-18")
        );

        let technician = AttendanceScope {
            event_id,
            kind: AttendanceKind::Technician,
            room_id: Some(room_id),
            slot_id: None,
            day: "2026-11-18".to_owned(),
        };
        assert_eq!(
            attendance_scope_key(&technician),
            format!("{event_id}:TECHNICIAN:{room_id}:-:2026-11-18")
        );
    }

    #[test]
    fn validates_strict_calendar_days() {
        assert!(is_calendar_day("2026-11-18"));
        assert!(is_calendar_day("2024-02-29"));
        assert!(!is_calendar_day("2026-02-29"));
        assert!(!is_calendar_day("2026-02-31"));
        assert!(!is_calendar_day("2026-13-01"));
        assert!(!is_calendar_day("2026-1-01"));
        assert!(!is_calendar_day("2026-11-18T00:00:00Z"));
        assert!(!is_calendar_day(""));
    }

    #[test]
    fn computes_wib_day_and_local_day_range_across_midnight_boundary() {
        assert_eq!(wib_day(ts(2026, 11, 17, 16, 59, 59)), "2026-11-17");
        assert_eq!(wib_day(ts(2026, 11, 17, 17, 0, 0)), "2026-11-18");
        assert_eq!(wib_day(ts(2026, 11, 17, 18, 30, 0)), "2026-11-18");

        let (from, to) = local_day_range(ts(2026, 11, 5, 23, 45, 0), Jakarta);
        assert_eq!(from, ts(2026, 11, 5, 17, 0, 0));
        assert_eq!(to, ts(2026, 11, 6, 17, 0, 0));
    }

    #[test]
    fn formats_safe_attendance_and_report_download_filenames_in_wib() {
        let uploaded_at = ts(2026, 11, 2, 2, 5, 0);
        assert_eq!(
            attendance_file_name(
                AttendanceKind::Student,
                Some("R-01/../x"),
                uploaded_at,
                "pdf"
            ),
            "daftar-hadir-peserta-R-01x-20261102-0905.pdf"
        );
        assert_eq!(
            attendance_file_name(AttendanceKind::Supervisor, None, uploaded_at, "png"),
            "daftar-hadir-pengawas-20261102-0905.png"
        );
        assert_eq!(
            attendance_file_name(
                AttendanceKind::Technician,
                Some("LAB_1"),
                uploaded_at,
                "jpg"
            ),
            "daftar-hadir-teknisi-LAB_1-20261102-0905.jpg"
        );
        assert_eq!(
            report_file_name("R-01/../x", uploaded_at, "pdf"),
            "berita-acara-R-01x-20261102-0905.pdf"
        );
    }

    #[test]
    fn validates_report_upload_magic_bytes_and_10mb_limit() {
        let pdf = validate_report_upload(b"%PDF-1.7 body", "Wajib").ok();
        assert_eq!(
            pdf.map(|d| (d.mime_type, d.extension)),
            Some((ReportFileMime::Pdf, "pdf"))
        );

        let jpg = validate_report_upload(&[0xFF, 0xD8, 0xFF, 0xE0], "Wajib").ok();
        assert_eq!(
            jpg.map(|d| (d.mime_type, d.extension)),
            Some((ReportFileMime::Jpeg, "jpg"))
        );

        let png = validate_report_upload(&[0x89, 0x50, 0x4E, 0x47, 0x0D], "Wajib").ok();
        assert_eq!(
            png.map(|d| (d.mime_type, d.extension)),
            Some((ReportFileMime::Png, "png"))
        );

        let empty_err = validate_report_upload(b"", "Berkas wajib").err();
        assert_eq!(
            empty_err.map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let fake_err = validate_report_upload(b"MZ evil.exe", "Berkas wajib").err();
        assert_eq!(
            fake_err.map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let webp_err =
            validate_report_upload(b"RIFF\x24\x00\x00\x00WEBPVP8 ", "Berkas wajib").err();
        assert_eq!(
            webp_err.map(|e| e.status_code()),
            Some(StatusCode::BAD_REQUEST)
        );

        let mut exact_max = vec![0_u8; REPORT_FILE_MAX_BYTES];
        exact_max[..5].copy_from_slice(b"%PDF-");
        assert!(validate_report_upload(&exact_max, "Berkas wajib").is_ok());

        let mut too_big = vec![0_u8; REPORT_FILE_MAX_BYTES + 1];
        too_big[..5].copy_from_slice(b"%PDF-");
        let big_err = validate_report_upload(&too_big, "Berkas wajib").err();
        assert_eq!(
            big_err.map(|e| e.status_code()),
            Some(StatusCode::PAYLOAD_TOO_LARGE)
        );
    }

    #[test]
    fn truncates_original_name_by_char_count() {
        let long_name = "a".repeat(300);
        assert_eq!(truncate_original_name(&long_name).chars().count(), 255);
    }
}
