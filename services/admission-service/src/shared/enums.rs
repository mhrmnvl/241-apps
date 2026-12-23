use std::fmt;
use std::str::FromStr;

use platform_core::error::AppError;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumParseError {
    pub enum_name: &'static str,
    pub value: String,
}

impl fmt::Display for EnumParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid {} value: {}", self.enum_name, self.value)
    }
}

impl std::error::Error for EnumParseError {}

macro_rules! define_admission_enum {
    ($name:ident { $($variant:ident => $wire:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
        #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
        pub enum $name {
            $($variant,)+
        }

        impl $name {
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $wire,)+
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = EnumParseError;

            fn from_str(raw: &str) -> Result<Self, Self::Err> {
                match raw {
                    $($wire => Ok(Self::$variant),)+
                    _ => Err(EnumParseError {
                        enum_name: stringify!($name),
                        value: raw.to_owned(),
                    }),
                }
            }
        }
    };
}

define_admission_enum!(UserGender {
    Male => "MALE",
    Female => "FEMALE",
});

define_admission_enum!(AdmissionType {
    New => "NEW",
    Transfer => "TRANSFER",
});

define_admission_enum!(AdmissionStatus {
    Draft => "DRAFT",
    Submitted => "SUBMITTED",
    RevisionNeeded => "REVISION_NEEDED",
    Verified => "VERIFIED",
    Accepted => "ACCEPTED",
    Enrolling => "ENROLLING",
    Rejected => "REJECTED",
    Enrolled => "ENROLLED",
});

define_admission_enum!(AdmissionDocumentRequirement {
    Required => "REQUIRED",
    Later => "LATER",
    Optional => "OPTIONAL",
});

define_admission_enum!(AdmissionDocumentStatus {
    Pending => "PENDING",
    Approved => "APPROVED",
    Rejected => "REJECTED",
});

define_admission_enum!(AdmissionPaymentStatus {
    Unpaid => "UNPAID",
    Pending => "PENDING",
    Verified => "VERIFIED",
    Rejected => "REJECTED",
});

define_admission_enum!(AdmissionNotificationType {
    StatusChange => "STATUS_CHANGE",
    Document => "DOCUMENT",
    Payment => "PAYMENT",
    Announcement => "ANNOUNCEMENT",
    General => "GENERAL",
});

define_admission_enum!(ParentRelation {
    Father => "FATHER",
    Mother => "MOTHER",
    Guardian => "GUARDIAN",
});

pub const APPLICATION_CHANGED_MESSAGE: &str =
    "Pendaftaran berubah saat Anda bekerja, muat ulang dan coba lagi";

pub const fn is_editable(status: AdmissionStatus) -> bool {
    matches!(
        status,
        AdmissionStatus::Draft | AdmissionStatus::RevisionNeeded
    )
}

pub const fn can_transition(from: AdmissionStatus, to: AdmissionStatus) -> bool {
    matches!(
        (from, to),
        (
            AdmissionStatus::Draft | AdmissionStatus::RevisionNeeded | AdmissionStatus::Rejected,
            AdmissionStatus::Submitted
        ) | (
            AdmissionStatus::Submitted,
            AdmissionStatus::RevisionNeeded | AdmissionStatus::Verified | AdmissionStatus::Rejected
        ) | (
            AdmissionStatus::Verified,
            AdmissionStatus::Accepted | AdmissionStatus::Rejected
        ) | (
            AdmissionStatus::Accepted,
            AdmissionStatus::Enrolling | AdmissionStatus::Verified
        ) | (
            AdmissionStatus::Enrolling,
            AdmissionStatus::Enrolling | AdmissionStatus::Enrolled
        )
    )
}

pub fn assert_transition(from: AdmissionStatus, to: AdmissionStatus) -> Result<(), AppError> {
    if can_transition(from, to) {
        Ok(())
    } else {
        Err(AppError::conflict(
            "INVALID_STATUS_TRANSITION",
            "Status pendaftaran sudah berubah sehingga tindakan ini tidak dapat dilakukan. Muat ulang halaman.",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn round_trips_admission_enums() -> TestResult {
        assert_eq!(AdmissionStatus::RevisionNeeded.as_str(), "REVISION_NEEDED");
        assert_eq!(
            "REVISION_NEEDED".parse::<AdmissionStatus>()?,
            AdmissionStatus::RevisionNeeded
        );
        assert_eq!(
            "STATUS_CHANGE".parse::<AdmissionNotificationType>()?,
            AdmissionNotificationType::StatusChange
        );
        assert!("BOGUS".parse::<AdmissionStatus>().is_err());
        Ok(())
    }

    #[test]
    fn allows_valid_status_transitions_and_rejects_invalid_ones() {
        let allowed = [
            (AdmissionStatus::Draft, AdmissionStatus::Submitted),
            (AdmissionStatus::Submitted, AdmissionStatus::RevisionNeeded),
            (AdmissionStatus::Submitted, AdmissionStatus::Verified),
            (AdmissionStatus::Submitted, AdmissionStatus::Rejected),
            (AdmissionStatus::RevisionNeeded, AdmissionStatus::Submitted),
            (AdmissionStatus::Verified, AdmissionStatus::Accepted),
            (AdmissionStatus::Verified, AdmissionStatus::Rejected),
            (AdmissionStatus::Accepted, AdmissionStatus::Enrolling),
            (AdmissionStatus::Accepted, AdmissionStatus::Verified),
            (AdmissionStatus::Enrolling, AdmissionStatus::Enrolling),
            (AdmissionStatus::Enrolling, AdmissionStatus::Enrolled),
            (AdmissionStatus::Rejected, AdmissionStatus::Submitted),
        ];
        for (from, to) in allowed {
            assert!(
                assert_transition(from, to).is_ok(),
                "expected {from} -> {to} to be allowed"
            );
        }

        let refused = [
            (AdmissionStatus::Draft, AdmissionStatus::Verified),
            (AdmissionStatus::Draft, AdmissionStatus::Accepted),
            (AdmissionStatus::Submitted, AdmissionStatus::Accepted),
            (AdmissionStatus::RevisionNeeded, AdmissionStatus::Verified),
            (AdmissionStatus::Verified, AdmissionStatus::Submitted),
            (AdmissionStatus::Accepted, AdmissionStatus::Accepted),
            (AdmissionStatus::Accepted, AdmissionStatus::Enrolled),
            (AdmissionStatus::Enrolling, AdmissionStatus::Verified),
            (AdmissionStatus::Rejected, AdmissionStatus::Verified),
            (AdmissionStatus::Rejected, AdmissionStatus::Accepted),
            (AdmissionStatus::Enrolled, AdmissionStatus::Verified),
            (AdmissionStatus::Enrolled, AdmissionStatus::Enrolled),
        ];
        for (from, to) in refused {
            let err = assert_transition(from, to);
            assert!(err.is_err(), "expected {from} -> {to} to be refused");
        }
    }

    #[test]
    fn checks_editable_statuses() {
        assert!(is_editable(AdmissionStatus::Draft));
        assert!(is_editable(AdmissionStatus::RevisionNeeded));
        for s in [
            AdmissionStatus::Submitted,
            AdmissionStatus::Verified,
            AdmissionStatus::Accepted,
            AdmissionStatus::Enrolling,
            AdmissionStatus::Rejected,
            AdmissionStatus::Enrolled,
        ] {
            assert!(!is_editable(s), "expected {s} not to be editable");
        }
    }
}
