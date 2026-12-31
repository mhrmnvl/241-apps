use service_kit::error::AppError;

pub(crate) fn validate_required_text(
    raw: &str,
    max_len: usize,
    label: &str,
) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let count = trimmed.chars().count();
    if count == 0 || count > max_len {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("min", 1)
            .with("field", label)
            .with("max", max_len));
    }
    Ok(trimmed.to_owned())
}

pub(crate) fn validate_line(raw: &str, max_len: usize, label: &str) -> Result<String, AppError> {
    let words = raw.replace(char::is_control, " ");
    let line = words.split_whitespace().collect::<Vec<_>>().join(" ");
    validate_required_text(&line, max_len, label)
}

pub(crate) fn validate_paragraphs(
    raw: &str,
    max_len: usize,
    label: &str,
) -> Result<String, AppError> {
    let text = raw.replace(|c: char| c.is_control() && c != '\n' && c != '\t', "");
    validate_required_text(&text, max_len, label)
}
