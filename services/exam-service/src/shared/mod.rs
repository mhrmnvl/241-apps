pub mod access_code;
pub mod archive_guard;
pub mod grading_scope;
pub mod html_sanitizer;
pub mod multipart;
pub mod policy;
pub mod schedule_scope;
pub mod score_payload;
pub mod shuffle;
pub mod teacher_scope;
pub mod upload_magic;
pub mod xlsx_guard;

pub fn trunc_micros(ts: jiff::Timestamp) -> jiff::Timestamp {
    jiff::Timestamp::new(ts.as_second(), (ts.subsec_nanosecond() / 1_000) * 1_000).unwrap_or(ts)
}
