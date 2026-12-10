use platform_core::error::AppError;
use utoipa::IntoParams;
use uuid::Uuid;

use crate::shared::types::AssessmentType;

#[derive(Debug, Clone, Default, IntoParams)]
#[into_params(parameter_in = Query)]
pub(crate) struct AssessmentItemQuery {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    #[param(rename = "teachingAssignmentId")]
    pub teaching_assignment_id: Option<Uuid>,
    #[param(rename = "teachingAssignmentIds")]
    pub teaching_assignment_ids: Option<Vec<Uuid>>,
    #[param(rename = "type")]
    pub assessment_type: Option<AssessmentType>,
}

pub(super) fn parse_item_query(raw: Option<&str>) -> Result<AssessmentItemQuery, AppError> {
    let mut query = AssessmentItemQuery::default();
    let Some(raw) = raw.filter(|s| !s.is_empty()) else {
        return Ok(query);
    };
    let mut ta_ids = Vec::new();
    for pair in raw.split('&').filter(|s| !s.is_empty()) {
        let (key, val) = pair.split_once('=').unwrap_or((pair, ""));
        let decoded = decode_component(val)?;
        apply_query_pair(&mut query, &mut ta_ids, key, &decoded)?;
    }
    if !ta_ids.is_empty() {
        query.teaching_assignment_ids = Some(ta_ids);
    }
    Ok(query)
}

fn apply_query_pair(
    query: &mut AssessmentItemQuery,
    ta_ids: &mut Vec<Uuid>,
    key: &str,
    decoded: &str,
) -> Result<(), AppError> {
    match key {
        "page" if !decoded.is_empty() => {
            query.page = Some(
                decoded
                    .parse::<i64>()
                    .map_err(|_| AppError::bad_request("Parameter page tidak valid"))?,
            );
        }
        "limit" if !decoded.is_empty() => {
            query.limit = Some(
                decoded
                    .parse::<i64>()
                    .map_err(|_| AppError::bad_request("Parameter limit tidak valid"))?,
            );
        }
        "teachingAssignmentId" if !decoded.is_empty() => {
            query.teaching_assignment_id = Some(parse_uuid(decoded, "teachingAssignmentId")?);
        }
        "teachingAssignmentIds" => {
            for part in decoded.split(',').map(str::trim).filter(|s| !s.is_empty()) {
                ta_ids.push(parse_uuid(part, "teachingAssignmentIds")?);
            }
        }
        "type" if !decoded.is_empty() => {
            query.assessment_type = Some(parse_assessment_type(decoded)?);
        }
        _ => {}
    }
    Ok(())
}

fn parse_uuid(raw: &str, field: &str) -> Result<Uuid, AppError> {
    raw.parse::<Uuid>()
        .map_err(|_| AppError::bad_request(format!("Parameter {field} harus UUID valid")))
}

fn parse_assessment_type(raw: &str) -> Result<AssessmentType, AppError> {
    match raw {
        "DAILY" => Ok(AssessmentType::Daily),
        "MIDTERM" => Ok(AssessmentType::Midterm),
        "FINAL" => Ok(AssessmentType::Final),
        "ASSIGNMENT" => Ok(AssessmentType::Assignment),
        "PRACTICAL" => Ok(AssessmentType::Practical),
        _ => Err(AppError::bad_request("Parameter type tidak valid")),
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
                    .map_err(|_| AppError::bad_request("Parameter query tidak valid"))?;
                let byte = u8::from_str_radix(hex, 16)
                    .map_err(|_| AppError::bad_request("Parameter query tidak valid"))?;
                out.push(byte);
                idx += 3;
            }
            byte => {
                out.push(byte);
                idx += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|_| AppError::bad_request("Parameter query tidak valid"))
}
