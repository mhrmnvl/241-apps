use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

macro_rules! db_enum {
    ($name:ident { $($variant:ident => $db:literal),+ $(,)? }) => {
        impl $name {
            pub(crate) fn as_db(self) -> &'static str {
                match self {
                    $(Self::$variant => $db,)+
                }
            }

            pub(crate) fn from_db(raw: &str) -> Result<Self, AppError> {
                match raw {
                    $($db => Ok(Self::$variant),)+
                    _ => Err(AppError::internal(format!(
                        concat!("invalid ", stringify!($name), ": {}"),
                        raw
                    ))),
                }
            }
        }
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ActivityCategory {
    Ldks,
    Mabit,
    Matsama,
    Tahfidz,
    Competition,
    Social,
    Other,
}

db_enum!(ActivityCategory {
    Ldks => "LDKS",
    Mabit => "MABIT",
    Matsama => "MATSAMA",
    Tahfidz => "TAHFIDZ",
    Competition => "COMPETITION",
    Social => "SOCIAL",
    Other => "OTHER",
});

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ActivityStatus {
    #[default]
    Planned,
    Ongoing,
    Completed,
    Archived,
}

db_enum!(ActivityStatus {
    Planned => "PLANNED",
    Ongoing => "ONGOING",
    Completed => "COMPLETED",
    Archived => "ARCHIVED",
});

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ActivityDocType {
    Proposal,
    Rundown,
    AttendanceList,
    Material,
    Rab,
    Lpj,
    Photo,
    Letter,
    Other,
}

db_enum!(ActivityDocType {
    Proposal => "PROPOSAL",
    Rundown => "RUNDOWN",
    AttendanceList => "ATTENDANCE_LIST",
    Material => "MATERIAL",
    Rab => "RAB",
    Lpj => "LPJ",
    Photo => "PHOTO",
    Letter => "LETTER",
    Other => "OTHER",
});

impl ActivityDocType {
    pub(crate) fn parse_input(raw: &str) -> Result<Self, AppError> {
        match raw.trim() {
            "PROPOSAL" => Ok(Self::Proposal),
            "RUNDOWN" => Ok(Self::Rundown),
            "ATTENDANCE_LIST" => Ok(Self::AttendanceList),
            "MATERIAL" => Ok(Self::Material),
            "RAB" => Ok(Self::Rab),
            "LPJ" => Ok(Self::Lpj),
            "PHOTO" => Ok(Self::Photo),
            "LETTER" => Ok(Self::Letter),
            "OTHER" => Ok(Self::Other),
            _ => Err(AppError::bad_request("Jenis dokumen kegiatan tidak valid")),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum ActivitySortBy {
    #[default]
    #[serde(alias = "startDate")]
    StartDate,
    #[serde(alias = "title")]
    Title,
    #[serde(alias = "status")]
    Status,
    #[serde(alias = "createdAt")]
    CreatedAt,
}

impl ActivitySortBy {
    pub(crate) fn as_sql_column(self) -> &'static str {
        match self {
            Self::StartDate => "sa.start_date",
            Self::Title => "sa.title",
            Self::Status => "sa.status",
            Self::CreatedAt => "sa.created_at",
        }
    }
}
