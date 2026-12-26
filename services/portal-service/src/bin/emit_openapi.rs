use std::path::Path;

use portal_service::openapi::build_openapi_document;
use service_kit::openapi::emit;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contract =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/portal/openapi.json");
    emit(build_openapi_document(), &contract)
}
