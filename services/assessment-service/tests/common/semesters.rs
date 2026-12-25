use assessment_service::platform::academic_lookup::{
    ActiveSemester, SemesterSummary, SemesterTypeCode,
};
use uuid::Uuid;

fn type_code_of(type_name: &str) -> SemesterTypeCode {
    if type_name == "Genap" {
        SemesterTypeCode::Even
    } else {
        SemesterTypeCode::Odd
    }
}

pub fn semester(id: Uuid, type_name: &str, year: &str) -> SemesterSummary {
    SemesterSummary {
        id,
        type_code: type_code_of(type_name),
        type_name: Some(type_name.to_owned()),
        academic_year_name: Some(year.to_owned()),
    }
}

pub fn active_semester(id: Uuid, year_id: Uuid, type_name: &str, year: &str) -> ActiveSemester {
    ActiveSemester {
        id,
        academic_year_id: year_id,
        type_code: type_code_of(type_name),
        type_name: Some(type_name.to_owned()),
        academic_year_name: Some(year.to_owned()),
    }
}
