use platform_core::error::AppError;

use crate::clients::option_lists::{OptionListKey, OptionRef};
use crate::clients::reference_lookup::ReferenceLookupPort;
use crate::modules::applicant::domain::dto::{FormOptionDto, FormOptionsDto};
use crate::modules::bank_accounts::{BankAccountRefDto, list_active_bank_accounts};
use crate::state::AdmissionState;

fn map_options(rows: Vec<OptionRef>) -> Vec<FormOptionDto> {
    rows.into_iter()
        .map(|row| FormOptionDto {
            id: row.id,
            name: row.name,
        })
        .collect()
}

struct GroupA {
    occupations: Vec<OptionRef>,
    educations: Vec<OptionRef>,
    income_ranges: Vec<OptionRef>,
    financing_sources: Vec<OptionRef>,
    disability_types: Vec<OptionRef>,
    special_needs: Vec<OptionRef>,
    student_residences: Vec<OptionRef>,
    parent_residences: Vec<OptionRef>,
}

struct GroupB {
    transportations: Vec<OptionRef>,
    travel_distances: Vec<OptionRef>,
    travel_times: Vec<OptionRef>,
    parent_life_statuses: Vec<OptionRef>,
    domiciles: Vec<OptionRef>,
    scholarship_categories: Vec<OptionRef>,
    scholarship_provider_types: Vec<OptionRef>,
    competition_fields: Vec<OptionRef>,
    competition_levels: Vec<OptionRef>,
}

async fn fetch_group_a(ref_port: &dyn ReferenceLookupPort) -> Result<GroupA, AppError> {
    let (
        occupations,
        educations,
        income_ranges,
        financing_sources,
        disability_types,
        special_needs,
        student_residences,
        parent_residences,
    ) = tokio::try_join!(
        ref_port.active_options(OptionListKey::Occupations),
        ref_port.active_options(OptionListKey::Educations),
        ref_port.active_options(OptionListKey::IncomeRanges),
        ref_port.active_options(OptionListKey::FinancingSources),
        ref_port.active_options(OptionListKey::DisabilityTypes),
        ref_port.active_options(OptionListKey::SpecialNeeds),
        ref_port.active_options(OptionListKey::StudentResidences),
        ref_port.active_options(OptionListKey::ParentResidences),
    )?;
    Ok(GroupA {
        occupations,
        educations,
        income_ranges,
        financing_sources,
        disability_types,
        special_needs,
        student_residences,
        parent_residences,
    })
}

async fn fetch_group_b(ref_port: &dyn ReferenceLookupPort) -> Result<GroupB, AppError> {
    let (
        transportations,
        travel_distances,
        travel_times,
        parent_life_statuses,
        domiciles,
        scholarship_categories,
        scholarship_provider_types,
        competition_fields,
        competition_levels,
    ) = tokio::try_join!(
        ref_port.active_options(OptionListKey::Transportations),
        ref_port.active_options(OptionListKey::TravelDistances),
        ref_port.active_options(OptionListKey::TravelTimes),
        ref_port.active_options(OptionListKey::ParentLifeStatuses),
        ref_port.active_options(OptionListKey::Domiciles),
        ref_port.active_options(OptionListKey::ScholarshipCategories),
        ref_port.active_options(OptionListKey::ScholarshipProviderTypes),
        ref_port.active_options(OptionListKey::CompetitionFields),
        ref_port.active_options(OptionListKey::CompetitionLevels),
    )?;
    Ok(GroupB {
        transportations,
        travel_distances,
        travel_times,
        parent_life_statuses,
        domiciles,
        scholarship_categories,
        scholarship_provider_types,
        competition_fields,
        competition_levels,
    })
}

pub(crate) async fn execute(state: &AdmissionState) -> Result<FormOptionsDto, AppError> {
    let ref_port = state.reference_lookup.as_ref();
    let (accounts, religions, group_a, group_b) = tokio::try_join!(
        list_active_bank_accounts(&state.pool),
        ref_port.active_religions(),
        fetch_group_a(ref_port),
        fetch_group_b(ref_port),
    )?;
    Ok(FormOptionsDto {
        bank_accounts: accounts.into_iter().map(BankAccountRefDto::from).collect(),
        religions: map_options(religions),
        occupations: map_options(group_a.occupations),
        educations: map_options(group_a.educations),
        income_ranges: map_options(group_a.income_ranges),
        financing_sources: map_options(group_a.financing_sources),
        disability_types: map_options(group_a.disability_types),
        special_needs: map_options(group_a.special_needs),
        student_residences: map_options(group_a.student_residences),
        parent_residences: map_options(group_a.parent_residences),
        transportations: map_options(group_b.transportations),
        travel_distances: map_options(group_b.travel_distances),
        travel_times: map_options(group_b.travel_times),
        parent_life_statuses: map_options(group_b.parent_life_statuses),
        domiciles: map_options(group_b.domiciles),
        scholarship_categories: map_options(group_b.scholarship_categories),
        scholarship_provider_types: map_options(group_b.scholarship_provider_types),
        competition_fields: map_options(group_b.competition_fields),
        competition_levels: map_options(group_b.competition_levels),
    })
}
