use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionRef {
    pub id: Uuid,
    pub name: String,
    pub is_active: bool,
}

macro_rules! define_option_lists {
    ($($variant:ident => $slug:literal),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum OptionListKey {
            $($variant,)+
        }

        impl OptionListKey {
            pub const ALL: [Self; 17] = [$(Self::$variant,)+];

            pub const fn slug(self) -> &'static str {
                match self {
                    $(Self::$variant => $slug,)+
                }
            }
        }
    };
}

define_option_lists! {
    Occupations => "occupations",
    Educations => "educations",
    IncomeRanges => "income-ranges",
    FinancingSources => "financing-sources",
    DisabilityTypes => "disability-types",
    SpecialNeeds => "special-needs",
    StudentResidences => "student-residences",
    ParentResidences => "parent-residences",
    Transportations => "transportations",
    TravelDistances => "travel-distances",
    TravelTimes => "travel-times",
    ParentLifeStatuses => "parent-life-statuses",
    Domiciles => "domiciles",
    ScholarshipCategories => "scholarship-categories",
    ScholarshipProviderTypes => "scholarship-provider-types",
    CompetitionFields => "competition-fields",
    CompetitionLevels => "competition-levels",
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn all_17_option_lists_have_unique_slugs() {
        assert_eq!(OptionListKey::ALL.len(), 17);
        let mut slugs = HashSet::new();
        for key in OptionListKey::ALL {
            assert!(slugs.insert(key.slug()));
            assert_ne!(key.slug(), "");
        }
        assert_eq!(OptionListKey::IncomeRanges.slug(), "income-ranges");
        assert_eq!(
            OptionListKey::ScholarshipProviderTypes.slug(),
            "scholarship-provider-types"
        );
    }
}
