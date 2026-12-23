use platform_core::error::AppError;

const UNITS: [&str; 10] = [
    "", "satu", "dua", "tiga", "empat", "lima", "enam", "tujuh", "delapan", "sembilan",
];

pub fn number_to_indonesian_words(value: f64) -> Result<String, AppError> {
    if !value.is_finite() {
        return Err(AppError::bad_request(format!(
            "Nilai {value} tidak dapat ditulis dengan huruf karena harus antara 0 dan 100"
        )));
    }
    let rounded = value.round();
    if !(0.0..=100.0).contains(&rounded) {
        return Err(AppError::bad_request(format!(
            "Nilai {value} tidak dapat ditulis dengan huruf karena harus antara 0 dan 100"
        )));
    }
    let Some(n) = (0_u8..=100).find(|&candidate| (f64::from(candidate) - rounded).abs() < 0.5)
    else {
        return Err(AppError::bad_request(format!(
            "Nilai {value} tidak dapat ditulis dengan huruf karena harus antara 0 dan 100"
        )));
    };
    let words = match n {
        0 => "nol".to_owned(),
        10 => "sepuluh".to_owned(),
        11 => "sebelas".to_owned(),
        1..=9 => UNITS[usize::from(n)].to_owned(),
        12..=19 => format!("{} belas", UNITS[usize::from(n - 10)]),
        20..=99 => {
            let tens = n / 10;
            let rest = n % 10;
            let head = format!("{} puluh", UNITS[usize::from(tens)]);
            if rest == 0 {
                head
            } else {
                format!("{head} {}", UNITS[usize::from(rest)])
            }
        }
        _ => "seratus".to_owned(),
    };
    Ok(words)
}

pub fn phase_of_grade_level(level: Option<i32>) -> Option<&'static str> {
    let level = level?;
    let phase = match level {
        ..=2 => "A",
        3..=4 => "B",
        5..=6 => "C",
        7..=9 => "D",
        10 => "E",
        _ => "F",
    };
    Some(phase)
}

pub fn class_name_with_words(grade_name: Option<&str>, grade_level: Option<i32>) -> Option<String> {
    let name = grade_name.filter(|text| !text.is_empty())?;
    let Some(level) = grade_level.filter(|&lvl| (0..=100).contains(&lvl)) else {
        return Some(name.to_owned());
    };
    let Ok(words) = number_to_indonesian_words(f64::from(level)) else {
        return Some(name.to_owned());
    };
    let mut chars = words.chars();
    let capitalized = match chars.next() {
        Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
        None => words,
    };
    Some(format!("{name} ({capitalized})"))
}
