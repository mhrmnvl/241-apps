use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_files::upload_exam_image;
use crate::modules::question_imports::docx_reader::ExtractedImage;
use crate::modules::question_imports::use_cases::analyse::PreparedRow;
use crate::modules::questions::QuestionContent;
use crate::shared::upload_magic::{EXAM_IMAGE_MAX_BYTES, detect_image_type};
use crate::state::ExamState;

pub(super) fn validate_extracted_images(images: &[ExtractedImage]) -> Result<(), ExamError> {
    for img in images {
        if img.bytes.len() > EXAM_IMAGE_MAX_BYTES {
            return Err(ExamError::payload_too_large("Ukuran gambar maksimal 2 MB"));
        }
        if detect_image_type(&img.bytes).is_none() {
            return Err(ExamError::bad_request("Gambar harus JPG, PNG, atau WebP"));
        }
    }
    Ok(())
}

fn replace_all(html: &mut String, pairs: &[(String, String)]) {
    for (from, to) in pairs {
        if html.contains(from.as_str()) {
            *html = html.replace(from.as_str(), to.as_str());
        }
    }
}

pub(super) async fn upload_and_substitute_images(
    state: &ExamState,
    user_id: Uuid,
    images: Vec<ExtractedImage>,
    rows: &mut [PreparedRow],
) -> Result<(), ExamError> {
    if images.is_empty() {
        return Ok(());
    }
    let mut pairs = Vec::with_capacity(images.len());
    for img in images {
        let saved = upload_exam_image(state, img.bytes, "gambar-impor", user_id).await?;
        pairs.push((
            format!("data-file-id=\"{}\"", img.placeholder_id),
            format!("data-file-id=\"{}\"", saved.id),
        ));
    }
    for row in rows {
        replace_all(&mut row.body_html, &pairs);
        match &mut row.content {
            QuestionContent::MultipleChoice(mc) => {
                for ch in &mut mc.choices {
                    replace_all(&mut ch.html, &pairs);
                }
            }
            QuestionContent::MultipleResponse(mr) => {
                for ch in &mut mr.choices {
                    replace_all(&mut ch.html, &pairs);
                }
            }
            QuestionContent::Essay(essay) => {
                if let Some(ref mut guide) = essay.guide_html {
                    replace_all(guide, &pairs);
                }
            }
            QuestionContent::TrueFalse(_) | QuestionContent::ShortAnswer(_) => {}
        }
    }
    Ok(())
}
