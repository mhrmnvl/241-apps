use platform_core::error::AppError;

use super::editorial::trim_bounds;
use super::models::{SchoolProfileHeroDto, SchoolProfileHeroSlideDto};

fn validate_primary_cta_url(raw: &str) -> Result<String, AppError> {
    let trimmed = trim_bounds(raw, 1, 300, "primaryCtaUrl")?;
    if trimmed
        .bytes()
        .any(|b| matches!(b, b'\\' | b'\r' | b'\n' | b'\t') || b < 0x20 || b == 0x7f)
    {
        return Err(AppError::bad_request(
            "primaryCtaUrl mengandung karakter tidak valid",
        ));
    }
    if trimmed.starts_with('/') {
        if trimmed.starts_with("//") {
            return Err(AppError::bad_request("primaryCtaUrl relatif tidak valid"));
        }
        return Ok(trimmed);
    }
    let parsed = reqwest::Url::parse(&trimmed).map_err(|_| {
        AppError::bad_request("primaryCtaUrl harus berupa URL atau path '/' yang valid")
    })?;
    if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
        return Err(AppError::bad_request(
            "primaryCtaUrl harus menggunakan skema http/https atau path '/'",
        ));
    }
    Ok(trimmed)
}

fn is_valid_built_in_hero_src(src: &str) -> bool {
    let Some(prefix) = src.get(..6) else {
        return false;
    };
    if !prefix.eq_ignore_ascii_case("/hero/") {
        return false;
    }
    let rest = &src[6..];
    let Some((stem, ext)) = rest.rsplit_once('.') else {
        return false;
    };
    let valid_stem = !stem.is_empty()
        && stem
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'));
    let valid_ext = matches!(
        ext.to_ascii_lowercase().as_str(),
        "webp" | "png" | "jpg" | "jpeg" | "avif"
    );
    valid_stem && valid_ext
}

fn validate_slide(slide: SchoolProfileHeroSlideDto) -> Result<SchoolProfileHeroSlideDto, AppError> {
    let built_in_src = match slide.built_in_src {
        Some(raw) => {
            let trimmed = raw.trim();
            if !is_valid_built_in_hero_src(trimmed) {
                return Err(AppError::bad_request(
                    "builtInSrc harus berformat /hero/<nama>.<webp|png|jpg|jpeg|avif>",
                ));
            }
            Some(trimmed.to_owned())
        }
        None => None,
    };
    if slide.file_id.is_none() && built_in_src.is_none() {
        return Err(AppError::bad_request(
            "Setiap slide wajib memiliki fileId atau builtInSrc",
        ));
    }
    Ok(SchoolProfileHeroSlideDto {
        file_id: slide.file_id,
        built_in_src,
        title: trim_bounds(&slide.title, 1, 100, "Judul slide")?,
        caption: trim_bounds(&slide.caption, 0, 240, "Keterangan slide")?,
        alt: trim_bounds(&slide.alt, 1, 200, "Teks alternatif slide")?,
    })
}

pub(crate) fn validate_hero(hero: SchoolProfileHeroDto) -> Result<SchoolProfileHeroDto, AppError> {
    if hero.slides.len() > 10 {
        return Err(AppError::bad_request("Maksimal 10 slide hero"));
    }
    let slides = hero
        .slides
        .into_iter()
        .map(validate_slide)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(SchoolProfileHeroDto {
        headline: trim_bounds(&hero.headline, 1, 160, "Headline hero")?,
        description: trim_bounds(&hero.description, 1, 400, "Deskripsi hero")?,
        primary_cta_label: trim_bounds(&hero.primary_cta_label, 1, 60, "Label CTA utama")?,
        primary_cta_url: validate_primary_cta_url(&hero.primary_cta_url)?,
        slides,
    })
}
