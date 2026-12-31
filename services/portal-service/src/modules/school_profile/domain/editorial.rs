use std::collections::HashSet;
use std::hash::Hash;

use service_kit::error::AppError;

use super::day_activities::validate_day_activities;
use super::downloads::validate_downloads;
use super::facilities::validate_facilities;
use super::guides::{validate_pillars, validate_safety_guides, validate_support_ways};
use super::hero_rules::validate_hero;
use super::models::{
    SchoolProfileAboutDto, SchoolProfileAccreditationDto, SchoolProfileEditorialDto,
    SchoolProfileHighlightDto,
};
use super::school_life::{
    validate_graduates, validate_letters, validate_milestones, validate_organizations,
};
use super::structure::validate_structure;
use super::uniforms::validate_uniforms;
use super::visits::{validate_video, validate_visit};

pub(crate) fn trim_bounds(
    raw: &str,
    min_len: usize,
    max_len: usize,
    label: &str,
) -> Result<String, AppError> {
    let trimmed = raw.trim();
    let count = trimmed.chars().count();
    if count < min_len || count > max_len {
        return Err(AppError::bad_request("FIELD_LENGTH_OUT_OF_RANGE")
            .with("field", label)
            .with("min", min_len)
            .with("max", max_len));
    }
    Ok(trimmed.to_owned())
}

pub(super) fn check_count(count: usize, max: usize, label: &str) -> Result<(), AppError> {
    if count > max {
        return Err(AppError::bad_request("TOO_MANY_ENTRIES")
            .with("field", label)
            .with("max", max));
    }
    Ok(())
}

pub(super) fn check_range(value: i32, min: i32, max: i32, label: &str) -> Result<i32, AppError> {
    if (min..=max).contains(&value) {
        return Ok(value);
    }
    Err(AppError::bad_request("FIELD_OUT_OF_RANGE")
        .with("field", label)
        .with("min", min)
        .with("max", max))
}

pub(super) fn refuse_repeats<T: Eq + Hash>(
    items: impl IntoIterator<Item = T>,
    label: &str,
) -> Result<(), AppError> {
    let mut seen = HashSet::new();
    if items.into_iter().all(|item| seen.insert(item)) {
        return Ok(());
    }
    Err(AppError::bad_request("DUPLICATE_ENTRIES").with("field", label))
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
        return Err(AppError::bad_request("FIELD_TOO_LONG")
            .with("field", label)
            .with("max", max_len));
    }
    Ok(Some(trimmed.to_owned()))
}

fn validate_accreditation(
    acc: SchoolProfileAccreditationDto,
) -> Result<SchoolProfileAccreditationDto, AppError> {
    if let Some(year) = acc.year
        && !(1950..=2100).contains(&year)
    {
        return Err(AppError::bad_request("YEAR_OUT_OF_RANGE")
            .with("min", 1950)
            .with("max", 2100));
    }
    Ok(SchoolProfileAccreditationDto {
        grade: trim_bounds(&acc.grade, 1, 20, "accreditationGrade")?,
        certificate_number: trim_nullable(acc.certificate_number, 100, "certificateNumber")?,
        year: acc.year,
    })
}

fn validate_about(about: SchoolProfileAboutDto) -> Result<SchoolProfileAboutDto, AppError> {
    if about.missions.len() > 20 {
        return Err(AppError::bad_request("TOO_MANY_MISSIONS").with("max", 20));
    }
    let missions = about
        .missions
        .into_iter()
        .map(|item| trim_bounds(&item, 1, 400, "mission"))
        .collect::<Result<Vec<_>, _>>()?;
    let accreditation = about
        .accreditation
        .map(validate_accreditation)
        .transpose()?;
    Ok(SchoolProfileAboutDto {
        principal_greeting_title: trim_nullable(
            about.principal_greeting_title,
            120,
            "welcomeTitle",
        )?,
        principal_greeting_body: trim_nullable(about.principal_greeting_body, 4000, "welcomeBody")?,
        principal_photo_file_id: about.principal_photo_file_id,
        history: trim_nullable(about.history, 5000, "history")?,
        vision: trim_nullable(about.vision, 1000, "vision")?,
        missions,
        service_hours: trim_nullable(about.service_hours, 300, "serviceHours")?,
        accreditation,
    })
}

pub(crate) fn validate_editorial(
    input: SchoolProfileEditorialDto,
) -> Result<SchoolProfileEditorialDto, AppError> {
    if input.highlights.len() > 8 {
        return Err(AppError::bad_request("TOO_MANY_HIGHLIGHTS").with("max", 8));
    }
    if input.gravity_pills.len() > 16 {
        return Err(AppError::bad_request("TOO_MANY_BADGES").with("max", 16));
    }
    let highlights = input
        .highlights
        .into_iter()
        .map(|item| {
            Ok(SchoolProfileHighlightDto {
                title: trim_bounds(&item.title, 1, 100, "highlightTitle")?,
                description: trim_bounds(&item.description, 1, 400, "highlightDescription")?,
            })
        })
        .collect::<Result<Vec<_>, AppError>>()?;
    let gravity_pills = input
        .gravity_pills
        .into_iter()
        .map(|pill| trim_bounds(&pill, 1, 50, "badge"))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(SchoolProfileEditorialDto {
        hero: validate_hero(input.hero)?,
        about: validate_about(input.about)?,
        highlights,
        gravity_pills,
        structure: validate_structure(input.structure)?,
        downloads: validate_downloads(input.downloads)?,
        organizations: validate_organizations(input.organizations)?,
        milestones: validate_milestones(input.milestones)?,
        graduates: validate_graduates(input.graduates)?,
        day_activities: validate_day_activities(input.day_activities)?,
        letters: validate_letters(input.letters)?,
        facilities: validate_facilities(input.facilities)?,
        uniforms: validate_uniforms(input.uniforms)?,
        video: validate_video(input.video)?,
        visit: validate_visit(input.visit)?,
        pillars: validate_pillars(input.pillars)?,
        support_ways: validate_support_ways(input.support_ways)?,
        safety_guides: validate_safety_guides(input.safety_guides)?,
    })
}
