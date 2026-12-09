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
pub(crate) enum GatePassDirection {
    ExitReturn,
    ExitEarly,
}

db_enum!(GatePassDirection {
    ExitReturn => "EXIT_RETURN",
    ExitEarly => "EXIT_EARLY",
});

impl GatePassDirection {
    pub(crate) fn initial_status(self) -> GatePassStatus {
        match self {
            Self::ExitReturn => GatePassStatus::Out,
            Self::ExitEarly => GatePassStatus::Completed,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum GatePassReasonCategory {
    Illness,
    Family,
    Competition,
    SchoolDuty,
    Other,
}

db_enum!(GatePassReasonCategory {
    Illness => "ILLNESS",
    Family => "FAMILY",
    Competition => "COMPETITION",
    SchoolDuty => "SCHOOL_DUTY",
    Other => "OTHER",
});

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum GatePassStatus {
    Out,
    Returned,
    Completed,
    Cancelled,
}

db_enum!(GatePassStatus {
    Out => "OUT",
    Returned => "RETURNED",
    Completed => "COMPLETED",
    Cancelled => "CANCELLED",
});

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum GatePassSortBy {
    #[default]
    #[serde(alias = "passDate")]
    PassDate,
    #[serde(alias = "departureTime")]
    DepartureTime,
    #[serde(alias = "status")]
    Status,
    #[serde(alias = "createdAt")]
    CreatedAt,
}

impl GatePassSortBy {
    pub(crate) fn as_sql_column(self) -> &'static str {
        match self {
            Self::PassDate => "gp.pass_date",
            Self::DepartureTime => "gp.departure_time",
            Self::Status => "gp.status",
            Self::CreatedAt => "gp.created_at",
        }
    }
}
