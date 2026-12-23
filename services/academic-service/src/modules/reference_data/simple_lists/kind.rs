#[derive(Copy, Clone, Debug)]
struct SimpleListMeta {
    table: &'static str,
    path: &'static str,
    perm_read: &'static str,
    perm_create: &'static str,
    perm_update: &'static str,
    perm_delete: &'static str,
    label: &'static str,
    name: &'static str,
    tag: &'static str,
}

macro_rules! define_simple_lists {
    ($( $variant:ident => ($table:literal, $path:literal, $label:literal, $tag:literal, $name:literal) ),+ $(,)?) => {
        #[derive(Copy, Clone, Debug, PartialEq, Eq)]
        pub(crate) enum SimpleListKind {
            $( $variant, )+
        }

        impl SimpleListKind {
            pub(crate) const ALL: [Self; 17] = [ $( Self::$variant, )+ ];

            const fn meta(self) -> SimpleListMeta {
                match self {
                    $(
                        Self::$variant => SimpleListMeta {
                            table: $table,
                            path: $path,
                            perm_read: concat!($path, ".read"),
                            perm_create: concat!($path, ".create"),
                            perm_update: concat!($path, ".update"),
                            perm_delete: concat!($path, ".delete"),
                            label: $label,
                            name: $name,
                            tag: $tag,
                        },
                    )+
                }
            }
        }
    };
}

define_simple_lists! {
    Occupation => ("occupations", "occupations", "Occupation", "Occupations", "Pekerjaan"),
    Education => ("educations", "educations", "Education", "Educations", "Pendidikan"),
    IncomeRange => ("income_ranges", "income-ranges", "Income range", "Income ranges", "Rentang penghasilan"),
    FinancingSource => ("financing_sources", "financing-sources", "Financing source", "Financing sources", "Pembiaya sekolah"),
    DisabilityType => ("disability_types", "disability-types", "Disability type", "Disability types", "Jenis disabilitas"),
    SpecialNeed => ("special_needs", "special-needs", "Special need", "Special needs", "Kebutuhan khusus"),
    StudentResidence => ("student_residences", "student-residences", "Student residence", "Student residences", "Tempat tinggal siswa"),
    ParentResidence => ("parent_residences", "parent-residences", "Parent residence", "Parent residences", "Tempat tinggal orang tua"),
    Transportation => ("transportations", "transportations", "Transportation", "Transportations", "Transportasi"),
    TravelDistance => ("travel_distances", "travel-distances", "Travel distance", "Travel distances", "Jarak tempat tinggal"),
    TravelTime => ("travel_times", "travel-times", "Travel time", "Travel times", "Waktu tempuh"),
    ParentLifeStatus => ("parent_life_statuses", "parent-life-statuses", "Parent life status", "Parent life statuses", "Status orang tua"),
    Domicile => ("domiciles", "domiciles", "Domicile", "Domiciles", "Domisili"),
    ScholarshipCategory => ("scholarship_categories", "scholarship-categories", "Scholarship category", "Scholarship categories", "Kategori beasiswa"),
    ScholarshipProviderType => ("scholarship_provider_types", "scholarship-provider-types", "Scholarship provider type", "Scholarship provider types", "Instansi pemberi beasiswa"),
    CompetitionField => ("competition_fields", "competition-fields", "Competition field", "Competition fields", "Bidang lomba"),
    CompetitionLevel => ("competition_levels", "competition-levels", "Competition level", "Competition levels", "Tingkat lomba"),
}

impl SimpleListKind {
    pub(crate) const fn table_name(self) -> &'static str {
        self.meta().table
    }

    pub(crate) const fn path(self) -> &'static str {
        self.meta().path
    }

    pub(crate) const fn permission_prefix(self) -> &'static str {
        self.meta().path
    }

    pub(crate) const fn read_permission(self) -> &'static str {
        self.meta().perm_read
    }

    pub(crate) const fn create_permission(self) -> &'static str {
        self.meta().perm_create
    }

    pub(crate) const fn update_permission(self) -> &'static str {
        self.meta().perm_update
    }

    pub(crate) const fn delete_permission(self) -> &'static str {
        self.meta().perm_delete
    }

    pub(crate) const fn label(self) -> &'static str {
        self.meta().label
    }

    pub(crate) const fn name(self) -> &'static str {
        self.meta().name
    }

    pub(crate) const fn tag(self) -> &'static str {
        self.meta().tag
    }

    pub(crate) const fn checks_occupation_usage(self) -> bool {
        matches!(self, Self::Occupation)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::SimpleListKind;

    #[test]
    fn allowlist_has_17_unique_tables_paths_and_permissions() {
        let mut tables = HashSet::new();
        let mut paths = HashSet::new();
        let mut tags = HashSet::new();

        for kind in SimpleListKind::ALL {
            assert!(tables.insert(kind.table_name()));
            assert!(paths.insert(kind.path()));
            assert!(tags.insert(kind.tag()));
            assert_eq!(kind.permission_prefix(), kind.path());
            assert_eq!(
                kind.read_permission(),
                format!("{}.read", kind.permission_prefix())
            );
            assert_eq!(
                kind.create_permission(),
                format!("{}.create", kind.permission_prefix())
            );
            assert_eq!(
                kind.update_permission(),
                format!("{}.update", kind.permission_prefix())
            );
            assert_eq!(
                kind.delete_permission(),
                format!("{}.delete", kind.permission_prefix())
            );
            assert_ne!(kind.label(), "");
            assert_eq!(
                kind.checks_occupation_usage(),
                kind == SimpleListKind::Occupation
            );
        }
        assert_eq!(tables.len(), 17);
        assert_eq!(paths.len(), 17);
        assert_eq!(tags.len(), 17);
    }
}
