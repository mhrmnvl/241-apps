pub mod access_code;
pub(crate) mod archive_guard;
pub(crate) mod grading_scope;
pub(crate) mod html_sanitizer;
pub(crate) mod multipart;
pub mod policy;
pub(crate) mod schedule_scope;
pub(crate) mod score_scale;
pub(crate) mod shuffle;
pub(crate) mod teacher_scope;
pub mod upload_magic;
pub(crate) mod xlsx_guard;

pub fn trunc_micros(ts: jiff::Timestamp) -> jiff::Timestamp {
    jiff::Timestamp::new(ts.as_second(), (ts.subsec_nanosecond() / 1_000) * 1_000).unwrap_or(ts)
}
