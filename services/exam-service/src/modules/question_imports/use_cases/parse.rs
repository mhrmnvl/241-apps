use std::path::Path;

use crate::error::ExamError;
use crate::modules::question_imports::docx_reader::ExtractedImage;
use crate::modules::question_imports::docx_table::parse_word_sheet_safe;
use crate::modules::question_imports::domain::ImportSheet;
use crate::modules::question_imports::use_cases::ImportInput;
use crate::modules::question_imports::use_cases::images::validate_extracted_images;
use crate::modules::question_imports::xlsx_guard::prepare_xlsx;
use crate::modules::question_imports::xlsx_parser::parse_excel_sheet;
use crate::shared::upload_magic::{IMPORT_MAX_BYTES, is_zip_magic};
use crate::state::ExamState;

pub(super) fn validate_upload_header(input: &ImportInput) -> Result<bool, ExamError> {
    if input.bytes.len() > IMPORT_MAX_BYTES {
        return Err(ExamError::payload_too_large("Ukuran berkas maksimal 10 MB"));
    }
    let ext = Path::new(&input.file_name).extension();
    let is_excel = ext.is_some_and(|e| e.eq_ignore_ascii_case("xlsx"));
    let is_word = ext.is_some_and(|e| e.eq_ignore_ascii_case("docx"));
    if !is_excel && !is_word {
        return Err(ExamError::bad_request("Berkas harus .xlsx atau .docx"));
    }
    if !is_zip_magic(&input.bytes) {
        return Err(ExamError::bad_request(
            "Isi berkas tidak sesuai dengan jenisnya",
        ));
    }
    Ok(is_excel)
}

pub(super) async fn parse_file(
    state: &ExamState,
    bytes: Vec<u8>,
    is_excel: bool,
    validate_images: bool,
) -> Result<(ImportSheet, Vec<ExtractedImage>), ExamError> {
    if is_excel {
        let _permit = state
            .excel_parse_semaphore
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| ExamError::internal("excel semaphore closed"))?;
        let sheet = tokio::task::spawn_blocking(move || {
            let prepared = prepare_xlsx(&bytes)?;
            parse_excel_sheet(&prepared)
        })
        .await
        .map_err(|err| ExamError::internal(format!("xlsx blocking task failed: {err}")))??;
        return Ok((sheet, Vec::new()));
    }
    let parsed = tokio::task::spawn_blocking(move || parse_word_sheet_safe(&bytes))
        .await
        .map_err(|err| ExamError::internal(format!("docx blocking task failed: {err}")))??;
    if validate_images {
        validate_extracted_images(&parsed.images)?;
    }
    Ok((parsed.sheet, parsed.images))
}
