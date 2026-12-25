use platform_core::openapi::document;
use utoipa::OpenApi;

use crate::shared::day::Day;
use crate::shared::person_refs::{
    EmployeePersonRef, StudentPersonRef, UserProfileNameDto, UserRefDto,
};

#[derive(OpenApi)]
#[openapi(
    info(title = "241 Academic Service API"),
    components(schemas(
        Day,
        UserProfileNameDto,
        UserRefDto,
        EmployeePersonRef,
        StudentPersonRef,
    ))
)]
pub struct AcademicOpenApi;

pub fn build_openapi_document() -> utoipa::openapi::OpenApi {
    let mut doc = AcademicOpenApi::openapi();
    crate::modules::merge_openapi(&mut doc);
    document(doc, env!("CARGO_PKG_VERSION"))
}
