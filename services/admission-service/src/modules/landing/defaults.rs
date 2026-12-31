use service_kit::error::AppError;

use super::domain::{LandingPublishedSections, LandingSectionKey};
use super::dto::{LandingPublishedDto, LandingSectionsDto};
use super::schemas::is_readable_section;

const DEFAULT_SECTIONS: &str = include_str!("defaults.json");

pub(super) fn default_sections() -> Result<LandingSectionsDto, AppError> {
    serde_json::from_str(DEFAULT_SECTIONS)
        .map_err(|err| AppError::internal(format!("landing defaults are unreadable: {err}")))
}

pub(super) fn with_defaults(
    published: LandingPublishedSections,
    defaults: LandingSectionsDto,
) -> LandingPublishedDto {
    let mut default_sections = Vec::new();
    let mut choose = |key: LandingSectionKey, stored: Option<_>, default| {
        if let Some(content) = stored {
            if is_readable_section(key, &content) {
                return content;
            }
            tracing::error!(
                section = key.as_str(),
                "published landing section is unreadable"
            );
        }
        default_sections.push(key);
        default
    };
    let sections = LandingSectionsDto {
        hero: choose(LandingSectionKey::Hero, published.hero, defaults.hero),
        life: choose(LandingSectionKey::Life, published.life, defaults.life),
        info: choose(LandingSectionKey::Info, published.info, defaults.info),
        steps: choose(LandingSectionKey::Steps, published.steps, defaults.steps),
        faq: choose(LandingSectionKey::Faq, published.faq, defaults.faq),
        stories: choose(
            LandingSectionKey::Stories,
            published.stories,
            defaults.stories,
        ),
        closing: choose(
            LandingSectionKey::Closing,
            published.closing,
            defaults.closing,
        ),
    };
    LandingPublishedDto {
        sections,
        default_sections,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;
    use crate::modules::landing::schemas::parse_landing_section;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const NOTHING_PUBLISHED: LandingPublishedSections = LandingPublishedSections {
        hero: None,
        life: None,
        info: None,
        steps: None,
        faq: None,
        stories: None,
        closing: None,
    };

    #[test]
    fn every_default_could_be_saved_by_hand_once_the_sample_marks_are_gone() -> TestResult {
        let mut defaults = serde_json::to_value(default_sections()?)?;
        let stories = defaults["stories"]["items"].as_array_mut();
        for story in stories.ok_or("stories")? {
            let mark = story.as_object_mut().and_then(|s| s.remove("placeholder"));
            assert_eq!(mark, Some(json!(true)));
        }
        let sections = defaults.as_object().ok_or("sections")?;
        assert_eq!(sections.len(), 7);
        for (key, content) in sections {
            let saved = parse_landing_section(LandingSectionKey::parse(key)?, content.clone())?;
            assert_eq!(&saved, content, "{key}");
        }
        Ok(())
    }

    #[test]
    fn a_published_section_wins_and_an_unreadable_one_gives_way_to_the_default() -> TestResult {
        let steps = json!({ "title": "Alur", "description": "D", "items": [] });
        let published = LandingPublishedSections {
            steps: Some(steps.clone()),
            faq: Some(json!({ "title": "FAQ" })),
            ..NOTHING_PUBLISHED
        };
        let answer = serde_json::to_value(with_defaults(published, default_sections()?))?;
        let defaults = serde_json::to_value(default_sections()?)?;
        assert_eq!(answer["steps"], steps);
        assert_eq!(answer["faq"], defaults["faq"]);
        assert_eq!(
            answer["defaultSections"],
            json!(["hero", "life", "info", "faq", "stories", "closing"])
        );
        assert_ne!(answer["hero"], Value::Null);
        Ok(())
    }
}
