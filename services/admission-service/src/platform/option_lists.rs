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
    ($($variant:ident => ($slug:literal, $label:literal)),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum OptionListKey {
            $($variant,)+
        }

        impl OptionListKey {
            pub const ALL: [Self; 17] = [$(Self::$variant,)+];

            const fn meta(self) -> (&'static str, &'static str) {
                match self {
                    $(Self::$variant => ($slug, $label),)+
                }
            }
        }
    };
}

define_option_lists! {
    Occupations => ("occupations", "Pekerjaan"),
    Educations => ("educations", "Pendidikan"),
    IncomeRanges => ("income-ranges", "Penghasilan"),
    FinancingSources => ("financing-sources", "Yang membiayai sekolah"),
    DisabilityTypes => ("disability-types", "Kebutuhan disabilitas"),
    SpecialNeeds => ("special-needs", "Kebutuhan khusus"),
    StudentResidences => ("student-residences", "Status tempat tinggal"),
    ParentResidences => ("parent-residences", "Status tempat tinggal orang tua"),
    Transportations => ("transportations", "Transportasi"),
    TravelDistances => ("travel-distances", "Jarak tempat tinggal"),
    TravelTimes => ("travel-times", "Waktu tempuh"),
    ParentLifeStatuses => ("parent-life-statuses", "Status orang tua"),
    Domiciles => ("domiciles", "Domisili"),
    ScholarshipCategories => ("scholarship-categories", "Kategori beasiswa"),
    ScholarshipProviderTypes => ("scholarship-provider-types", "Jenis instansi pemberi beasiswa"),
    CompetitionFields => ("competition-fields", "Bidang lomba"),
    CompetitionLevels => ("competition-levels", "Tingkat lomba"),
}

impl OptionListKey {
    pub const fn slug(self) -> &'static str {
        self.meta().0
    }

    pub const fn label(self) -> &'static str {
        self.meta().1
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn all_17_option_lists_have_unique_slugs_and_indonesian_labels() {
        assert_eq!(OptionListKey::ALL.len(), 17);
        let mut slugs = HashSet::new();
        for key in OptionListKey::ALL {
            assert!(slugs.insert(key.slug()));
            assert_ne!(key.slug(), "");
            assert_ne!(key.label(), "");
        }
        assert_eq!(OptionListKey::IncomeRanges.slug(), "income-ranges");
        assert_eq!(OptionListKey::IncomeRanges.label(), "Penghasilan");
        assert_eq!(
            OptionListKey::ScholarshipProviderTypes.slug(),
            "scholarship-provider-types"
        );
    }
}
