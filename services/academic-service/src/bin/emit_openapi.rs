use std::path::Path;

use academic_service::openapi::build_openapi_document;
use platform_core::openapi::emit;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contract =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/academic/openapi.json");
    emit(build_openapi_document(), &contract)
}
