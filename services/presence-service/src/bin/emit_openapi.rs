use std::path::Path;

use platform_core::openapi::emit;
use presence_service::openapi::build_openapi_document;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contract =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/presence/openapi.json");
    emit(build_openapi_document(), &contract)
}
