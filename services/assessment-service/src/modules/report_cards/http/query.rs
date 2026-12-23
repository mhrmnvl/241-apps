use platform_core::error::AppError;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::modules::report_cards::use_cases::queries::ReportCardListFilter;
use crate::shared::pagination::LocalPaginationParams;

#[derive(Debug, Clone, Default, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct ReportCardQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    #[param(rename = "studentId")]
    pub student_id: Option<Uuid>,
    #[param(rename = "classroomId")]
    pub classroom_id: Option<Uuid>,
    #[param(rename = "classroomIds")]
    pub classroom_ids: Option<Vec<Uuid>>,
    #[param(rename = "semesterId")]
    pub semester_id: Option<Uuid>,
    #[param(rename = "isPublished")]
    pub is_published: Option<bool>,
}

impl ReportCardQuery {
    pub(super) fn into_parts(self) -> (ReportCardListFilter, LocalPaginationParams) {
        let filter = ReportCardListFilter {
            student_id: self.student_id,
            classroom_id: self.classroom_id,
            classroom_ids: self.classroom_ids,
            semester_id: self.semester_id,
            is_published: self.is_published,
        };
        let page = LocalPaginationParams {
            page: self.page,
            limit: self.limit,
        };
        (filter, page)
    }
}

pub(super) fn parse_report_card_query(raw: Option<&str>) -> Result<ReportCardQuery, AppError> {
    let mut query = ReportCardQuery::default();
    let Some(raw) = raw.filter(|s| !s.is_empty()) else {
        return Ok(query);
    };
    let mut cls_ids = Vec::new();
    for pair in raw.split('&').filter(|s| !s.is_empty()) {
        let (key, val) = pair.split_once('=').unwrap_or((pair, ""));
        let decoded = decode_component(val)?;
        apply_pair(&mut query, &mut cls_ids, key, &decoded)?;
    }
    if !cls_ids.is_empty() {
        query.classroom_ids = Some(cls_ids);
    }
    Ok(query)
}

fn apply_pair(
    query: &mut ReportCardQuery,
    cls_ids: &mut Vec<Uuid>,
    key: &str,
    decoded: &str,
) -> Result<(), AppError> {
    if decoded.is_empty() {
        return Ok(());
    }
    match key {
        "page" => query.page = Some(parse_i64(decoded, "page")?),
        "limit" => query.limit = Some(parse_i64(decoded, "limit")?),
        "studentId" => query.student_id = Some(parse_uuid(decoded, "studentId")?),
        "classroomId" => query.classroom_id = Some(parse_uuid(decoded, "classroomId")?),
        "semesterId" => query.semester_id = Some(parse_uuid(decoded, "semesterId")?),
        "isPublished" => query.is_published = Some(parse_bool(decoded)?),
        "classroomIds" => {
            for part in decoded.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                cls_ids.push(parse_uuid(part, "classroomIds")?);
            }
        }
        _ => {}
    }
    Ok(())
}

fn parse_i64(raw: &str, field: &str) -> Result<i64, AppError> {
    raw.parse::<i64>()
        .map_err(|_| AppError::bad_request(format!("Parameter {field} tidak valid")))
}

fn parse_uuid(raw: &str, field: &str) -> Result<Uuid, AppError> {
    raw.parse::<Uuid>()
        .map_err(|_| AppError::bad_request(format!("Parameter {field} tidak valid")))
}

fn parse_bool(raw: &str) -> Result<bool, AppError> {
    match raw {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(AppError::bad_request("Parameter isPublished tidak valid")),
    }
}

fn decode_component(raw: &str) -> Result<String, AppError> {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut idx = 0;
    while idx < bytes.len() {
        match bytes[idx] {
            b'+' => {
                out.push(b' ');
                idx += 1;
            }
            b'%' if idx + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[idx + 1..idx + 3])
                    .map_err(|_| AppError::bad_request("Alamat permintaan tidak valid"))?;
                let byte = u8::from_str_radix(hex, 16)
                    .map_err(|_| AppError::bad_request("Alamat permintaan tidak valid"))?;
                out.push(byte);
                idx += 3;
            }
            byte => {
                out.push(byte);
                idx += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| AppError::bad_request("Alamat permintaan tidak valid"))
}
