mod item;

use std::collections::HashSet;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::ExamError;
use crate::modules::exam_schedules::{ExamSchedule, ExamScheduleKind};
use crate::modules::exam_sessions::{ExamAnswerRecord, ExamSession, ExamSessionStatus};
use crate::modules::questions::PaperSource;

pub use item::{
    GradingChoice, GradingItem, by_position, is_blank_answer, is_manual_question, to_grading_item,
    to_grading_session_detail,
};

pub const PAPER_NOTE: &str = "Dijawab di kertas";
pub const MAX_GRADE_NOTE_LEN: usize = 500;
pub const PUBLISH_BATCH: i64 = 50;
pub const MAX_PUBLISH_ROUNDS: usize = 20;
pub const MAX_PERMANENT_FAILURES: i32 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ScorePublicationStatus {
    Pending,
    Sent,
}

impl FromStr for ScorePublicationStatus {
    type Err = ExamError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "PENDING" => Ok(Self::Pending),
            "SENT" => Ok(Self::Sent),
            other => Err(ExamError::internal(format!(
                "invalid score publication status: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScheduleSessionCounts {
    pub sessions: i64,
    pub awaiting_grading: i64,
    pub graded: i64,
}

#[derive(Debug, Clone)]
pub struct GradingSchedule {
    pub schedule: ExamSchedule,
    pub classroom_name: Option<String>,
    pub counts: ScheduleSessionCounts,
}

#[derive(Debug, Clone)]
pub struct GradingSessionRow {
    pub session_id: Option<Uuid>,
    pub student_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub participant_number: Option<String>,
    pub status: Option<ExamSessionStatus>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub raw_score: Option<f64>,
    pub max_score: Option<f64>,
    pub awaiting_grading: bool,
    pub violation_count: i32,
    pub publication: Option<ScorePublicationStatus>,
    pub makeup: bool,
}

#[derive(Debug, Clone)]
pub struct GradingSessionSummary {
    pub session_id: Uuid,
    pub schedule_id: Uuid,
    pub student_id: Uuid,
    pub student_name: Option<String>,
    pub student_nis: Option<String>,
    pub participant_number: Option<String>,
    pub status: ExamSessionStatus,
    pub raw_score: Option<f64>,
    pub max_score: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct GradingSessionDetail {
    pub session: GradingSessionSummary,
    pub items: Vec<GradingItem>,
}

pub trait HasSessionSchedule {
    fn student_id(&self) -> Uuid;
    fn schedule_id(&self) -> Uuid;
}

impl HasSessionSchedule for ExamSession {
    fn student_id(&self) -> Uuid {
        self.student_id
    }

    fn schedule_id(&self) -> Uuid {
        self.schedule_id
    }
}

pub fn without_superseded_sessions<T: HasSessionSchedule>(
    sessions: Vec<T>,
    original_schedule_id: Uuid,
) -> Vec<T> {
    let sat_makeup: HashSet<Uuid> = sessions
        .iter()
        .filter(|s| s.schedule_id() != original_schedule_id)
        .map(HasSessionSchedule::student_id)
        .collect();
    sessions
        .into_iter()
        .filter(|s| {
            s.schedule_id() != original_schedule_id || !sat_makeup.contains(&s.student_id())
        })
        .collect()
}

pub const fn publication_wait_ms(attempts: i32) -> i64 {
    let shift = if attempts <= 0 {
        0_u32
    } else if attempts >= 6 {
        6_u32
    } else {
        attempts.cast_unsigned()
    };
    let minutes = 1_i64 << shift;
    let capped = if minutes > 60 { 60 } else { minutes };
    capped * 60_000
}

pub fn format_schedule_title(kind: ExamScheduleKind, package_title: Option<&str>) -> String {
    let base = package_title.unwrap_or("");
    if kind == ExamScheduleKind::Makeup {
        format!("{base} (Susulan)")
    } else {
        base.to_owned()
    }
}

pub fn validate_grade_input(
    source: &PaperSource,
    existing: Option<&ExamAnswerRecord>,
    score: f64,
    note: Option<&str>,
) -> Result<Option<String>, ExamError> {
    if let Some(raw_note) = note
        && raw_note.chars().count() > MAX_GRADE_NOTE_LEN
    {
        return Err(ExamError::bad_request("Catatan maksimal 500 karakter"));
    }
    let blank = is_blank_answer(existing);
    let reason = note.map_or("", str::trim);
    if !is_manual_question(source.question_type) {
        if !blank {
            return Err(ExamError::bad_request("Soal ini dinilai otomatis"));
        }
        if reason.is_empty() {
            return Err(ExamError::bad_request(
                "Isi alasan koreksi untuk soal yang tidak dijawab",
            ));
        }
    }
    if !score.is_finite() || score < 0.0 || score > source.points {
        return Err(ExamError::bad_request(format!(
            "Nilai harus antara 0 dan {}",
            source.points
        )));
    }
    if !reason.is_empty() {
        Ok(Some(reason.to_owned()))
    } else if blank {
        Ok(Some(PAPER_NOTE.to_owned()))
    } else {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;

    use super::*;
    use crate::modules::questions::{
        Choice, ChoiceKey, EssayContent, ItemResolution, MultipleChoiceContent, QuestionContent,
        QuestionType, ShortAnswerAnswer, ShortAnswerContent, SingleKeyAnswer,
    };

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct StubSession {
        id: &'static str,
        student: Uuid,
        schedule: Uuid,
    }

    impl HasSessionSchedule for StubSession {
        fn student_id(&self) -> Uuid {
            self.student
        }

        fn schedule_id(&self) -> Uuid {
            self.schedule
        }
    }

    fn make_answer(
        question_id: Uuid,
        payload: crate::modules::questions::AnswerPayload,
        score: Option<f64>,
    ) -> ExamAnswerRecord {
        let ts = Utc
            .timestamp_opt(1_700_000_000, 0)
            .single()
            .unwrap_or(DateTime::UNIX_EPOCH);
        ExamAnswerRecord {
            id: Uuid::new_v4(),
            session_id: Uuid::new_v4(),
            question_id,
            answer: payload,
            client_id: "c1".to_owned(),
            received_after_deadline: false,
            score,
            graded_by_id: None,
            graded_at: None,
            grade_note: None,
            created_at: ts,
            updated_at: ts,
        }
    }

    #[test]
    fn without_superseded_sessions_drops_regular_sitting_when_makeup_exists() {
        let orig = Uuid::from_u128(1);
        let makeup = Uuid::from_u128(2);
        let s1 = Uuid::from_u128(10);
        let s2 = Uuid::from_u128(20);
        let kept = without_superseded_sessions(
            vec![
                StubSession {
                    id: "orig-1",
                    student: s1,
                    schedule: orig,
                },
                StubSession {
                    id: "orig-2",
                    student: s2,
                    schedule: orig,
                },
                StubSession {
                    id: "mk-1",
                    student: s1,
                    schedule: makeup,
                },
            ],
            orig,
        );
        let ids: Vec<&str> = kept.iter().map(|s| s.id).collect();
        assert_eq!(ids, vec!["orig-2", "mk-1"]);
    }

    #[test]
    fn publication_wait_ms_caps_exponential_backoff_at_60_minutes() {
        assert_eq!(publication_wait_ms(0), 60_000);
        assert_eq!(publication_wait_ms(1), 120_000);
        assert_eq!(publication_wait_ms(2), 240_000);
        assert_eq!(publication_wait_ms(5), 1_920_000);
        assert_eq!(publication_wait_ms(6), 3_600_000);
        assert_eq!(publication_wait_ms(50), 3_600_000);
        assert_eq!(publication_wait_ms(-3), 60_000);
    }

    fn mc_source(q_mc: Uuid) -> PaperSource {
        PaperSource {
            question_id: q_mc,
            question_type: QuestionType::MultipleChoice,
            body_html: "<p>MC</p>".to_owned(),
            content: QuestionContent::MultipleChoice(MultipleChoiceContent {
                choices: vec![
                    Choice {
                        key: ChoiceKey::A,
                        html: "A".to_owned(),
                    },
                    Choice {
                        key: ChoiceKey::B,
                        html: "B".to_owned(),
                    },
                ],
                answer: SingleKeyAnswer { key: ChoiceKey::B },
            }),
            points: 2.0,
            position: Some(1),
            resolution: ItemResolution::Normal,
            override_content: None,
        }
    }

    fn essay_source(q_es: Uuid) -> PaperSource {
        PaperSource {
            question_id: q_es,
            question_type: QuestionType::Essay,
            body_html: "<p>Es</p>".to_owned(),
            content: QuestionContent::Essay(EssayContent {
                guide_html: Some("<p>G</p>".to_owned()),
            }),
            points: 10.0,
            position: Some(2),
            resolution: ItemResolution::Normal,
            override_content: None,
        }
    }

    #[test]
    fn validate_grade_input_checks_objective_blank_and_reason_rules() {
        use crate::modules::questions::AnswerPayload;

        let q_mc = Uuid::new_v4();
        let mc_src = mc_source(q_mc);
        let answered_mc = make_answer(q_mc, AnswerPayload::Key { key: ChoiceKey::A }, Some(0.0));
        assert_eq!(
            validate_grade_input(&mc_src, Some(&answered_mc), 2.0, Some("alasan"))
                .err()
                .map(|e| e.to_string()),
            Some("Soal ini dinilai otomatis".to_owned())
        );
        assert_eq!(
            validate_grade_input(&mc_src, None, 2.0, None)
                .err()
                .map(|e| e.to_string()),
            Some("Isi alasan koreksi untuk soal yang tidak dijawab".to_owned())
        );
        assert_eq!(
            validate_grade_input(&mc_src, None, 2.0, Some(" kendala perangkat ")).ok(),
            Some(Some("kendala perangkat".to_owned()))
        );
    }

    #[test]
    fn validate_grade_input_checks_essay_bounds_paper_note_and_note_length() {
        use crate::modules::questions::AnswerPayload;

        let q_es = Uuid::new_v4();
        let es_src = essay_source(q_es);
        assert_eq!(
            validate_grade_input(&es_src, None, 6.0, None).ok(),
            Some(Some(PAPER_NOTE.to_owned()))
        );
        let answered_es = make_answer(
            q_es,
            AnswerPayload::Text {
                text: "jawab".to_owned(),
            },
            None,
        );
        assert_eq!(
            validate_grade_input(&es_src, Some(&answered_es), 7.5, Some("cukup")).ok(),
            Some(Some("cukup".to_owned()))
        );
        for bad in [10.5, -1.0, f64::NAN] {
            assert_eq!(
                validate_grade_input(&es_src, Some(&answered_es), bad, None)
                    .err()
                    .map(|e| e.to_string()),
                Some("Nilai harus antara 0 dan 10".to_owned())
            );
        }
        let long_note = "a".repeat(501);
        assert!(validate_grade_input(&es_src, Some(&answered_es), 5.0, Some(&long_note)).is_err());
    }

    #[test]
    fn to_grading_item_maps_key_override_bonus_and_needs_grading() {
        use crate::modules::questions::AnswerPayload;

        let q_sa = Uuid::new_v4();
        let sa_src = PaperSource {
            question_id: q_sa,
            question_type: QuestionType::ShortAnswer,
            body_html: "<p>Ibu kota?</p>".to_owned(),
            content: QuestionContent::ShortAnswer(ShortAnswerContent {
                answer: ShortAnswerAnswer {
                    accepted: vec!["Jakarta".to_owned()],
                    ignore_case: true,
                    ignore_harakat: false,
                },
            }),
            points: 4.0,
            position: Some(2),
            resolution: ItemResolution::KeyOverride,
            override_content: Some(QuestionContent::ShortAnswer(ShortAnswerContent {
                answer: ShortAnswerAnswer {
                    accepted: vec!["Nusantara".to_owned()],
                    ignore_case: true,
                    ignore_harakat: false,
                },
            })),
        };
        let ans = make_answer(
            q_sa,
            AnswerPayload::Text {
                text: "Bandung".to_owned(),
            },
            None,
        );
        let item = to_grading_item(&sa_src, 1, Some(&ans));
        assert!(item.manual);
        assert!(item.needs_grading);
        assert_eq!(item.accepted_answers, Some(vec!["Nusantara".to_owned()]));
        assert_eq!(item.score, None);

        let bonus = PaperSource {
            resolution: ItemResolution::BonusAll,
            ..sa_src
        };
        let bonus_item = to_grading_item(&bonus, 1, None);
        assert_eq!(bonus_item.score, Some(4.0));
        assert!(!bonus_item.needs_grading);
    }
}
