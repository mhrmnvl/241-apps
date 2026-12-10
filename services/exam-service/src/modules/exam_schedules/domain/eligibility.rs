use chrono::{DateTime, Utc};

use super::enums::{MakeupRefusal, SittingStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SittingOutcome {
    Sat,
    InProgress,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eligibility {
    Eligible,
    Refused(MakeupRefusal),
}

impl Eligibility {
    pub const fn is_eligible(self) -> bool {
        matches!(self, Self::Eligible)
    }

    pub const fn refusal(self) -> Option<MakeupRefusal> {
        match self {
            Self::Eligible => None,
            Self::Refused(reason) => Some(reason),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sitting {
    pub status: SittingStatus,
    pub submitted_at: Option<DateTime<Utc>>,
    pub answer_count: i64,
}

pub const fn refusal_message(reason: MakeupRefusal) -> &'static str {
    match reason {
        MakeupRefusal::AlreadySat => "sudah mengikuti ujian ini",
        MakeupRefusal::InProgress => "sedang mengerjakan ujian ini",
        MakeupRefusal::OnLiveMakeup => "sudah terdaftar di susulan lain",
    }
}

pub const fn sitting_outcome(sitting: Sitting) -> SittingOutcome {
    if matches!(sitting.status, SittingStatus::InProgress) {
        return SittingOutcome::InProgress;
    }
    if sitting.submitted_at.is_some() || sitting.answer_count > 0 {
        return SittingOutcome::Sat;
    }
    SittingOutcome::None
}

pub fn assess_makeup_eligibility(sittings: &[Sitting], on_live_makeup: bool) -> Eligibility {
    let mut has_in_progress = false;
    for &sitting in sittings {
        match sitting_outcome(sitting) {
            SittingOutcome::Sat => return Eligibility::Refused(MakeupRefusal::AlreadySat),
            SittingOutcome::InProgress => has_in_progress = true,
            SittingOutcome::None => {}
        }
    }
    if has_in_progress {
        return Eligibility::Refused(MakeupRefusal::InProgress);
    }
    if on_live_makeup {
        return Eligibility::Refused(MakeupRefusal::OnLiveMakeup);
    }
    Eligibility::Eligible
}

#[cfg(test)]
mod tests {
    use chrono::Utc;

    use super::*;

    fn sitting(status: SittingStatus, submitted: bool, answer_count: i64) -> Sitting {
        Sitting {
            status,
            submitted_at: submitted.then(Utc::now),
            answer_count,
        }
    }

    #[test]
    fn sitting_outcome_classifies_in_progress_sat_and_empty_expired() {
        assert_eq!(
            sitting_outcome(sitting(SittingStatus::InProgress, false, 0)),
            SittingOutcome::InProgress
        );
        assert_eq!(
            sitting_outcome(sitting(SittingStatus::Submitted, true, 0)),
            SittingOutcome::Sat
        );
        assert_eq!(
            sitting_outcome(sitting(SittingStatus::Graded, false, 3)),
            SittingOutcome::Sat
        );
        for st in [
            SittingStatus::Expired,
            SittingStatus::Graded,
            SittingStatus::Submitted,
        ] {
            assert_eq!(sitting_outcome(sitting(st, false, 0)), SittingOutcome::None);
        }
    }

    #[test]
    fn assess_makeup_eligibility_accepts_empty_and_refuses_sat_or_in_progress() {
        assert_eq!(assess_makeup_eligibility(&[], false), Eligibility::Eligible);
        for st in [
            SittingStatus::Expired,
            SittingStatus::Graded,
            SittingStatus::Submitted,
        ] {
            assert_eq!(
                assess_makeup_eligibility(&[sitting(st, false, 0)], false),
                Eligibility::Eligible
            );
        }
        assert_eq!(
            assess_makeup_eligibility(&[sitting(SittingStatus::Graded, false, 2)], false),
            Eligibility::Refused(MakeupRefusal::AlreadySat)
        );
        assert_eq!(
            assess_makeup_eligibility(&[sitting(SittingStatus::Submitted, true, 0)], false),
            Eligibility::Refused(MakeupRefusal::AlreadySat)
        );
        assert_eq!(
            assess_makeup_eligibility(&[sitting(SittingStatus::InProgress, false, 0)], false),
            Eligibility::Refused(MakeupRefusal::InProgress)
        );
    }

    #[test]
    fn assess_makeup_eligibility_applies_refusal_priority() {
        assert_eq!(
            assess_makeup_eligibility(
                &[
                    sitting(SittingStatus::Graded, false, 0),
                    sitting(SittingStatus::Graded, false, 1),
                ],
                false
            ),
            Eligibility::Refused(MakeupRefusal::AlreadySat)
        );
        assert_eq!(
            assess_makeup_eligibility(&[], true),
            Eligibility::Refused(MakeupRefusal::OnLiveMakeup)
        );
        assert_eq!(
            assess_makeup_eligibility(&[sitting(SittingStatus::Submitted, true, 0)], true),
            Eligibility::Refused(MakeupRefusal::AlreadySat)
        );
        assert_eq!(
            assess_makeup_eligibility(
                &[
                    sitting(SittingStatus::InProgress, false, 0),
                    sitting(SittingStatus::Submitted, true, 0),
                ],
                true
            ),
            Eligibility::Refused(MakeupRefusal::AlreadySat)
        );
        assert_eq!(
            assess_makeup_eligibility(&[sitting(SittingStatus::InProgress, false, 0)], true),
            Eligibility::Refused(MakeupRefusal::InProgress)
        );
    }
}
