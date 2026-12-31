#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PositionCategory {
    Leadership,
    Educator,
    EducationStaff,
}

impl PositionCategory {
    const ALL: [Self; 3] = [Self::Leadership, Self::Educator, Self::EducationStaff];

    pub(crate) const fn code(self) -> &'static str {
        match self {
            Self::Leadership => "LEADERSHIP",
            Self::Educator => "EDUCATOR",
            Self::EducationStaff => "EDUCATION_STAFF",
        }
    }

    pub(crate) fn from_code(code: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|category| code.eq_ignore_ascii_case(category.code()))
    }
}
