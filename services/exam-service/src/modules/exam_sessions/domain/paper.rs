use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use uuid::Uuid;

use crate::modules::questions::{Choice, ChoiceKey, PaperSource, QuestionContent, QuestionType};
use crate::shared::shuffle::seeded_shuffle;

pub const TYPE_ORDER: [QuestionType; 5] = [
    QuestionType::MultipleChoice,
    QuestionType::MultipleResponse,
    QuestionType::TrueFalse,
    QuestionType::ShortAnswer,
    QuestionType::Essay,
];

static FILE_REF_RE: LazyLock<Option<Regex>> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)data-file-id="([0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})""#,
    )
    .ok()
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaperChoice {
    pub key: ChoiceKey,
    pub html: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PaperQuestion {
    pub question_id: Uuid,
    pub number: usize,
    pub question_type: QuestionType,
    pub body_html: String,
    pub points: f64,
    pub choices: Option<Vec<PaperChoice>>,
}

#[derive(Debug, Clone, Copy)]
pub struct PaperOptions {
    pub shuffle_questions: bool,
    pub shuffle_choices: bool,
}

fn raw_choices(content: &QuestionContent) -> Option<&[Choice]> {
    match content {
        QuestionContent::MultipleChoice(mc) => Some(&mc.choices),
        QuestionContent::MultipleResponse(mr) => Some(&mr.choices),
        QuestionContent::TrueFalse(_)
        | QuestionContent::ShortAnswer(_)
        | QuestionContent::Essay(_) => None,
    }
}

fn choices_of(source: &PaperSource, seed: &str, shuffle: bool) -> Option<Vec<PaperChoice>> {
    let raw = raw_choices(&source.content)?;
    let ordered = if shuffle {
        seeded_shuffle(raw, &format!("{seed}:{}", source.question_id))
    } else {
        raw.to_vec()
    };
    Some(
        ordered
            .into_iter()
            .map(|c| PaperChoice {
                key: c.key,
                html: c.html,
            })
            .collect(),
    )
}

pub fn build_paper(
    sources: &[PaperSource],
    seed: &str,
    options: PaperOptions,
) -> Vec<PaperQuestion> {
    let mut ordered: Vec<&PaperSource> = Vec::with_capacity(sources.len());
    for q_type in TYPE_ORDER {
        let group: Vec<&PaperSource> = sources
            .iter()
            .filter(|s| s.question_type == q_type)
            .collect();
        if options.shuffle_questions {
            ordered.extend(seeded_shuffle(
                &group,
                &format!("{seed}:{}", q_type.as_str()),
            ));
        } else {
            ordered.extend(group);
        }
    }
    ordered
        .into_iter()
        .enumerate()
        .map(|(index, source)| PaperQuestion {
            question_id: source.question_id,
            number: index + 1,
            question_type: source.question_type,
            body_html: source.body_html.clone(),
            points: source.points,
            choices: choices_of(source, seed, options.shuffle_choices),
        })
        .collect()
}

fn collect_html_file_ids(html: &str, out: &mut HashSet<Uuid>) {
    let Some(re) = FILE_REF_RE.as_ref() else {
        return;
    };
    for cap in re.captures_iter(html) {
        if let Some(m) = cap.get(1)
            && let Ok(id) = Uuid::parse_str(m.as_str())
        {
            out.insert(id);
        }
    }
}

pub fn referenced_file_ids(sources: &[PaperSource]) -> HashSet<Uuid> {
    let mut ids = HashSet::new();
    for source in sources {
        collect_html_file_ids(&source.body_html, &mut ids);
        if let Some(choices) = raw_choices(&source.content) {
            for choice in choices {
                collect_html_file_ids(&choice.html, &mut ids);
            }
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use crate::modules::questions::{
        BooleanAnswer, Choice, EssayContent, ItemResolution, MultiKeyAnswer, MultipleChoiceContent,
        MultipleResponseContent, QuestionContent, ShortAnswerAnswer, ShortAnswerContent,
        SingleKeyAnswer, TrueFalseContent,
    };
    use crate::shared::shuffle::seeded_shuffle;

    use super::*;

    fn choice_list(keys: &[ChoiceKey]) -> Vec<Choice> {
        keys.iter()
            .map(|&key| Choice {
                key,
                html: format!("<p>{key:?}</p>"),
            })
            .collect()
    }

    fn src(
        id: Uuid,
        q_type: QuestionType,
        body_html: &str,
        content: QuestionContent,
    ) -> PaperSource {
        PaperSource {
            question_id: id,
            question_type: q_type,
            body_html: body_html.to_owned(),
            content,
            points: 2.0,
            position: None,
            resolution: ItemResolution::Normal,
            override_content: None,
        }
    }

    fn non_mc_sources(mc_choices: &[Choice]) -> Vec<PaperSource> {
        let sa = ShortAnswerContent {
            answer: ShortAnswerAnswer {
                accepted: vec!["ok".to_owned()],
                ignore_case: true,
                ignore_harakat: false,
            },
        };
        let mr = MultipleResponseContent {
            choices: mc_choices.to_vec(),
            answer: MultiKeyAnswer {
                keys: vec![ChoiceKey::A, ChoiceKey::B],
            },
        };
        vec![
            src(
                Uuid::from_u128(1),
                QuestionType::Essay,
                "<p>Essay</p>",
                QuestionContent::Essay(EssayContent { guide_html: None }),
            ),
            src(
                Uuid::from_u128(7),
                QuestionType::ShortAnswer,
                "<p>SA</p>",
                QuestionContent::ShortAnswer(sa),
            ),
            src(
                Uuid::from_u128(5),
                QuestionType::TrueFalse,
                "<p>TF</p>",
                QuestionContent::TrueFalse(TrueFalseContent {
                    answer: BooleanAnswer { value: true },
                }),
            ),
            src(
                Uuid::from_u128(6),
                QuestionType::MultipleResponse,
                "<p>MR</p>",
                QuestionContent::MultipleResponse(mr),
            ),
        ]
    }

    fn sample_mixed_sources() -> (Vec<PaperSource>, [Uuid; 3]) {
        let q_mc = [Uuid::from_u128(2), Uuid::from_u128(3), Uuid::from_u128(4)];
        let mc_choices = choice_list(&[ChoiceKey::A, ChoiceKey::B, ChoiceKey::C, ChoiceKey::D]);
        let mut sources = non_mc_sources(&mc_choices);
        for (id, key) in [
            (q_mc[0], ChoiceKey::A),
            (q_mc[1], ChoiceKey::B),
            (q_mc[2], ChoiceKey::C),
        ] {
            sources.push(src(
                id,
                QuestionType::MultipleChoice,
                "<p>MC</p>",
                QuestionContent::MultipleChoice(MultipleChoiceContent {
                    choices: mc_choices.clone(),
                    answer: SingleKeyAnswer { key },
                }),
            ));
        }
        (sources, q_mc)
    }

    #[test]
    fn groups_by_type_order_when_unshuffled() {
        let (sources, _) = sample_mixed_sources();
        let unshuffled = build_paper(
            &sources,
            "seed-x",
            PaperOptions {
                shuffle_questions: false,
                shuffle_choices: false,
            },
        );
        let types: Vec<QuestionType> = unshuffled.iter().map(|q| q.question_type).collect();
        assert_eq!(
            types,
            vec![
                QuestionType::MultipleChoice,
                QuestionType::MultipleChoice,
                QuestionType::MultipleChoice,
                QuestionType::MultipleResponse,
                QuestionType::TrueFalse,
                QuestionType::ShortAnswer,
                QuestionType::Essay,
            ]
        );
        assert_eq!(
            unshuffled.iter().map(|q| q.number).collect::<Vec<_>>(),
            vec![1, 2, 3, 4, 5, 6, 7]
        );
        assert!(unshuffled[4].choices.is_none());
        assert!(unshuffled[5].choices.is_none());
        assert!(unshuffled[6].choices.is_none());
    }

    #[test]
    fn shuffles_questions_and_choices_deterministically_with_mulberry32() {
        let (sources, q_mc) = sample_mixed_sources();
        let shuffled = build_paper(
            &sources,
            "seed-x",
            PaperOptions {
                shuffle_questions: true,
                shuffle_choices: true,
            },
        );
        let expected_mc_ids = seeded_shuffle(&q_mc, "seed-x:MULTIPLE_CHOICE");
        let actual_mc_ids: Vec<Uuid> = shuffled[0..3].iter().map(|q| q.question_id).collect();
        assert_eq!(actual_mc_ids, expected_mc_ids);

        let first_q = &shuffled[0];
        let expected_keys = seeded_shuffle(
            &[ChoiceKey::A, ChoiceKey::B, ChoiceKey::C, ChoiceKey::D],
            &format!("seed-x:{}", first_q.question_id),
        );
        let actual_keys: Vec<ChoiceKey> = first_q
            .choices
            .as_ref()
            .map(|c| c.iter().map(|x| x.key).collect())
            .unwrap_or_default();
        assert_eq!(actual_keys, expected_keys);
    }

    #[test]
    fn extracts_referenced_file_uuids_from_body_and_choices() {
        let f1 = Uuid::from_u128(0x1111_2222_3333_4444_5555_6666_7777_8888);
        let f2 = Uuid::from_u128(0xaaaa_bbbb_cccc_dddd_eeee_ffff_0000_1111);
        let sources = vec![src(
            Uuid::from_u128(9),
            QuestionType::MultipleChoice,
            &format!(
                "<p><img data-file-id=\"{}\"></p>",
                f1.to_string().to_uppercase()
            ),
            QuestionContent::MultipleChoice(MultipleChoiceContent {
                choices: vec![
                    Choice {
                        key: ChoiceKey::A,
                        html: format!("<p><img data-file-id=\"{f2}\"></p>"),
                    },
                    Choice {
                        key: ChoiceKey::B,
                        html: "<p><img data-file-id=\"not-a-uuid\"></p>".to_owned(),
                    },
                ],
                answer: SingleKeyAnswer { key: ChoiceKey::A },
            }),
        )];

        let ids = referenced_file_ids(&sources);
        assert!(ids.contains(&f1));
        assert!(ids.contains(&f2));
        assert_eq!(ids.len(), 2);
    }
}
