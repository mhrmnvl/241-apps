use std::collections::{HashMap, HashSet};

use platform_core::error::AppError;
use uuid::Uuid;

use crate::platform::option_lists::{OptionListKey, OptionRef};

#[derive(Debug, Clone, Default)]
pub struct OptionCheck {
    pub pairs: Vec<(OptionListKey, Option<Uuid>, Option<Uuid>)>,
}

pub fn collect_wanted_option_ids(checks: &[OptionCheck]) -> HashMap<OptionListKey, Vec<Uuid>> {
    let mut grouped: HashMap<OptionListKey, HashSet<Uuid>> = HashMap::new();
    for check in checks {
        for &(key, chosen, _) in &check.pairs {
            if let Some(id) = chosen {
                grouped.entry(key).or_default().insert(id);
            }
        }
    }
    grouped
        .into_iter()
        .map(|(k, set)| (k, set.into_iter().collect()))
        .collect()
}

pub fn verify_option_checks(
    checks: &[OptionCheck],
    found: &HashMap<(OptionListKey, Uuid), OptionRef>,
) -> Result<(), AppError> {
    for check in checks {
        for &(key, chosen, previous) in &check.pairs {
            let Some(id) = chosen else {
                continue;
            };
            let row = found.get(&(key, id));
            if row.is_none_or(|opt| !opt.is_active && Some(id) != previous) {
                return Err(AppError::bad_request(format!(
                    "Pilihan tidak dikenal atau tidak aktif: {}",
                    key.label()
                )));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn allows_unchanged_inactive_option_and_rejects_new_inactive_or_missing() -> TestResult {
        let active_id = Uuid::new_v4();
        let inactive_id = Uuid::new_v4();
        let missing_id = Uuid::new_v4();
        let mut found = HashMap::new();
        found.insert(
            (OptionListKey::Transportations, active_id),
            OptionRef {
                id: active_id,
                name: "Sepeda".to_owned(),
                is_active: true,
            },
        );
        found.insert(
            (OptionListKey::Transportations, inactive_id),
            OptionRef {
                id: inactive_id,
                name: "Delman".to_owned(),
                is_active: false,
            },
        );

        verify_option_checks(
            &[OptionCheck {
                pairs: vec![(
                    OptionListKey::Transportations,
                    Some(inactive_id),
                    Some(inactive_id),
                )],
            }],
            &found,
        )?;

        assert!(
            verify_option_checks(
                &[OptionCheck {
                    pairs: vec![(OptionListKey::Transportations, Some(inactive_id), None)],
                }],
                &found,
            )
            .is_err()
        );

        assert!(
            verify_option_checks(
                &[OptionCheck {
                    pairs: vec![(OptionListKey::Transportations, Some(missing_id), None)],
                }],
                &found,
            )
            .is_err()
        );
        Ok(())
    }
}
