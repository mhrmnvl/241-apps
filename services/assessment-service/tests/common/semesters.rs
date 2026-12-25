use assessment_service::clients::academic_lookup::{SemesterContext, SemesterTypeCode};
use uuid::Uuid;

#[must_use]
pub(crate) fn semester(id: Uuid, year_id: Uuid, type_name: &str, year: &str) -> SemesterContext {
    SemesterContext {
        id,
        academic_year_id: year_id,
        academic_year_name: Some(year.to_owned()),
        type_code: match type_name {
            "Genap" => SemesterTypeCode::Even,
            _ => SemesterTypeCode::Odd,
        },
        type_name: Some(type_name.to_owned()),
        ..SemesterContext::default()
    }
}
