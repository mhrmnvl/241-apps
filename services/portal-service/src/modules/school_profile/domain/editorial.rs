use platform_core::error::AppError;

use super::hero_rules::validate_hero;
use super::models::{
    SchoolProfileAboutDto, SchoolProfileAccreditationDto, SchoolProfileEditorialDto,
    SchoolProfileHighlightDto,
};

pub(crate) fn trim_bounds(
    raw: &str,
    min_len: usize,
    max_len: usize,
    label: &str,
) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let count = trimmed.chars().count();
    if count < min_len || count > max_len {
        return Err(AppError::bad_request(format!(
            "{label} harus berisi {min_len} hingga {max_len} karakter"
        )));
    }
    Ok(trimmed.to_owned())
}

fn trim_nullable(
    raw: Option<String>,
    max_len: usize,
    label: &str,
) -> Result<Option<String>, AppError> {
    let Some(val) = raw else {
        return Ok(None);
    };
    let trimmed = val.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::bad_request(format!(
            "{label} maksimal {max_len} karakter"
        )));
    }
    Ok(Some(trimmed.to_owned()))
}

fn validate_accreditation(
    acc: SchoolProfileAccreditationDto,
) -> Result<SchoolProfileAccreditationDto, AppError> {
    if let Some(year) = acc.year
        && !(1950..=2100).contains(&year)
    {
        return Err(AppError::bad_request(
            "Tahun akreditasi harus antara 1950 dan 2100",
        ));
    }
    Ok(SchoolProfileAccreditationDto {
        grade: trim_bounds(&acc.grade, 1, 20, "Peringkat akreditasi")?,
        certificate_number: trim_nullable(acc.certificate_number, 100, "Nomor sertifikat")?,
        year: acc.year,
    })
}

fn validate_about(about: SchoolProfileAboutDto) -> Result<SchoolProfileAboutDto, AppError> {
    if about.missions.len() > 20 {
        return Err(AppError::bad_request("Maksimal 20 poin misi"));
    }
    let missions = about
        .missions
        .into_iter()
        .map(|item| trim_bounds(&item, 1, 400, "Misi"))
        .collect::<Result<Vec<_>, _>>()?;
    let accreditation = about
        .accreditation
        .map(validate_accreditation)
        .transpose()?;
    Ok(SchoolProfileAboutDto {
        principal_greeting_title: trim_nullable(
            about.principal_greeting_title,
            120,
            "Judul sambutan kepala madrasah",
        )?,
        principal_greeting_body: trim_nullable(
            about.principal_greeting_body,
            4000,
            "Isi sambutan kepala madrasah",
        )?,
        principal_photo_file_id: about.principal_photo_file_id,
        history: trim_nullable(about.history, 5000, "Sejarah madrasah")?,
        vision: trim_nullable(about.vision, 1000, "Visi madrasah")?,
        missions,
        service_hours: trim_nullable(about.service_hours, 300, "Jam layanan")?,
        accreditation,
    })
}

pub(crate) fn validate_editorial(
    input: SchoolProfileEditorialDto,
) -> Result<SchoolProfileEditorialDto, AppError> {
    if input.highlights.len() > 8 {
        return Err(AppError::bad_request("Maksimal 8 poin keunggulan"));
    }
    if input.gravity_pills.len() > 16 {
        return Err(AppError::bad_request("Maksimal 16 label utama"));
    }
    let highlights = input
        .highlights
        .into_iter()
        .map(|item| {
            Ok(SchoolProfileHighlightDto {
                title: trim_bounds(&item.title, 1, 100, "Judul keunggulan")?,
                description: trim_bounds(&item.description, 1, 400, "Deskripsi keunggulan")?,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    let gravity_pills = input
        .gravity_pills
        .into_iter()
        .map(|pill| trim_bounds(&pill, 1, 50, "Label utama"))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(SchoolProfileEditorialDto {
        hero: validate_hero(input.hero)?,
        about: validate_about(input.about)?,
        highlights,
        gravity_pills,
    })
}
