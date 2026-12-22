use std::path::Path;

use identity_service::openapi::build_openapi_document;
use platform_core::openapi::emit;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contract =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/identity/openapi.json");
    emit(build_openapi_document(), &contract)
}
