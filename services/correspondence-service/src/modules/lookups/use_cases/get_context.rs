use crate::modules::lookups::domain::LookupContext;
use crate::state::CorrespondenceState;

pub(crate) async fn execute(state: &CorrespondenceState) -> LookupContext {
    let (academic, school) = tokio::join!(
        state.academic_lookup.get_active_academic_year(),
        state.identity_lookup.get_school_profile()
    );
    LookupContext {
        active_academic_year_name: academic.data.map(|year| year.name),
        school_profile: school.data,
        degraded: academic.degraded || school.degraded,
    }
}
