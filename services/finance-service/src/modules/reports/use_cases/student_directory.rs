use std::collections::HashMap;

use uuid::Uuid;

use super::payer_mapper::from_lookup_ref;
use crate::modules::reports::domain::ResolvedStudent;
use crate::platform::student_lookup::find_students_fail_soft;
use crate::state::FinanceState;

pub(super) async fn resolve_students_by_user_ids(
    state: &FinanceState,
    user_ids: &[Uuid],
) -> HashMap<Uuid, ResolvedStudent> {
    find_students_fail_soft(&*state.student_lookup, user_ids)
        .await
        .into_iter()
        .map(|(user_id, student)| (user_id, from_lookup_ref(student)))
        .collect()
}
