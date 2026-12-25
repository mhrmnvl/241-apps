use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use jiff::civil::Date;
use platform_core::error::AppError;
use tokio::task::JoinSet;
use uuid::Uuid;

use crate::clients::option_lists::{OptionListKey, OptionRef};
use crate::clients::reference_lookup::ReferenceLookupPort;
use crate::modules::applicant::domain::dto_detail::ApplicationDetailDto;
use crate::modules::applicant::domain::dto_request::{
    UpdateApplicationParentRequest, UpdateMyApplicationRequest,
};
use crate::modules::applicant::domain::options::{
    OptionCheck, collect_wanted_option_ids, verify_option_checks,
};
use crate::modules::applicant::domain::parents::GuardianCandidate;
use crate::shared::enums::ParentRelation;

#[derive(Debug, Clone)]
pub(crate) struct SettledParent {
    pub req: UpdateApplicationParentRequest,
    pub birth_date: Option<Date>,
    pub is_primary: bool,
}

impl GuardianCandidate for SettledParent {
    fn relation(&self) -> ParentRelation {
        self.req.relation
    }
    fn is_primary_flag(&self) -> Option<bool> {
        self.req.is_primary
    }
    fn set_primary_flag(&mut self, primary: bool) {
        self.is_primary = primary;
    }
}

fn held_id(iter: impl Iterator<Item = Option<Uuid>>, target: Uuid) -> Option<Uuid> {
    iter.flatten().find(|&id| id == target)
}

fn student_check(app: &ApplicationDetailDto, req: &UpdateMyApplicationRequest) -> OptionCheck {
    use OptionListKey::{
        DisabilityTypes, FinancingSources, SpecialNeeds, StudentResidences, Transportations,
        TravelDistances, TravelTimes,
    };
    let rows = [
        (
            FinancingSources,
            &req.financing_source_id,
            app.financing_source_id,
        ),
        (
            DisabilityTypes,
            &req.disability_type_id,
            app.disability_type_id,
        ),
        (SpecialNeeds, &req.special_need_id, app.special_need_id),
        (
            StudentResidences,
            &req.student_residence_id,
            app.student_residence_id,
        ),
        (
            TravelDistances,
            &req.travel_distance_id,
            app.travel_distance_id,
        ),
        (TravelTimes, &req.travel_time_id, app.travel_time_id),
        (
            Transportations,
            &req.transportation_id,
            app.transportation_id,
        ),
    ];
    OptionCheck {
        pairs: rows
            .into_iter()
            .map(|(k, f, prev)| (k, f.value().copied(), prev))
            .collect(),
    }
}

fn parent_check(app: &ApplicationDetailDto, p: &UpdateApplicationParentRequest) -> OptionCheck {
    use OptionListKey::{
        Domiciles, Educations, IncomeRanges, Occupations, ParentLifeStatuses, ParentResidences,
    };
    let prev = app.parents.iter().find(|row| row.relation == p.relation);
    let old = |id: fn(
        &crate::modules::applicant::domain::dto_parts::ApplicationParentDto,
    ) -> Option<Uuid>| prev.and_then(id);
    OptionCheck {
        pairs: vec![
            (Occupations, p.occupation_id, old(|r| r.occupation_id)),
            (Educations, p.education_id, old(|r| r.education_id)),
            (IncomeRanges, p.income_range_id, old(|r| r.income_range_id)),
            (
                ParentLifeStatuses,
                p.life_status_id,
                old(|r| r.life_status_id),
            ),
            (Domiciles, p.domicile_id, old(|r| r.domicile_id)),
            (ParentResidences, p.residence_id, old(|r| r.residence_id)),
        ],
    }
}

fn row_pair_check(
    first: (OptionListKey, Uuid, impl Iterator<Item = Option<Uuid>>),
    second: (OptionListKey, Uuid, impl Iterator<Item = Option<Uuid>>),
) -> OptionCheck {
    OptionCheck {
        pairs: vec![
            (first.0, Some(first.1), held_id(first.2, first.1)),
            (second.0, Some(second.1), held_id(second.2, second.1)),
        ],
    }
}

pub(crate) fn build_option_checks(
    app: &ApplicationDetailDto,
    req: &UpdateMyApplicationRequest,
    parents: Option<&[SettledParent]>,
) -> Vec<OptionCheck> {
    let mut checks = vec![student_check(app, req)];
    if let Some(list) = parents {
        checks.extend(list.iter().map(|p| parent_check(app, &p.req)));
    }
    if let Some(rows) = &req.achievements {
        checks.extend(rows.iter().map(|r| {
            row_pair_check(
                (
                    OptionListKey::CompetitionFields,
                    r.competition_field_id,
                    app.achievements.iter().map(|a| a.competition_field_id),
                ),
                (
                    OptionListKey::CompetitionLevels,
                    r.competition_level_id,
                    app.achievements.iter().map(|a| a.competition_level_id),
                ),
            )
        }));
    }
    if let Some(rows) = &req.scholarships {
        checks.extend(rows.iter().map(|r| {
            row_pair_check(
                (
                    OptionListKey::ScholarshipCategories,
                    r.category_id,
                    app.scholarships.iter().map(|s| s.category_id),
                ),
                (
                    OptionListKey::ScholarshipProviderTypes,
                    r.provider_type_id,
                    app.scholarships.iter().map(|s| s.provider_type_id),
                ),
            )
        }));
    }
    checks
}

pub(crate) async fn fetch_and_verify_options(
    checks: &[OptionCheck],
    lookup: &Arc<dyn ReferenceLookupPort>,
) -> Result<HashMap<(OptionListKey, Uuid), OptionRef>, AppError> {
    let wanted = collect_wanted_option_ids(checks);
    let mut set = JoinSet::new();
    for (key, ids) in wanted {
        let port = Arc::clone(lookup);
        set.spawn(async move {
            let rows = port.options_by_ids(key, &ids).await?;
            Ok::<_, AppError>((key, rows))
        });
    }
    let mut found = HashMap::new();
    while let Some(joined) = set.join_next().await {
        let (key, rows) = joined.map_err(|e| AppError::internal(e.to_string()))??;
        for row in rows {
            found.insert((key, row.id), row);
        }
    }
    verify_option_checks(checks, &found)?;
    Ok(found)
}

pub(crate) fn collect_attachment_file_ids(req: &UpdateMyApplicationRequest) -> Vec<Uuid> {
    let mut ids = HashSet::new();
    if let Some(rows) = &req.achievements {
        ids.extend(rows.iter().filter_map(|r| r.file_id));
    }
    if let Some(rows) = &req.scholarships {
        ids.extend(rows.iter().filter_map(|r| r.file_id));
    }
    ids.into_iter().collect()
}
