mod employees;
mod payroll;

use platform_core::openapi::document;
use utoipa::OpenApi;
use utoipa::openapi::OpenApi as OpenApiDoc;

#[derive(OpenApi)]
#[openapi(info(title = "241 Employee Service API"))]
pub struct EmployeeOpenApi;

pub fn build_openapi_document() -> OpenApiDoc {
    let mut doc = EmployeeOpenApi::openapi();
    doc.merge(employees::EmployeesOpenApi::openapi());
    doc.merge(payroll::PayrollOpenApi::openapi());
    document(doc, env!("CARGO_PKG_VERSION"))
}
