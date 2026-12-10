use std::collections::HashMap;

use platform_core::error::AppError;

use crate::platform::region_lookup::{RegionLevel, RegionRef};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegionCodes<'a> {
    pub province: Option<&'a str>,
    pub regency: Option<&'a str>,
    pub district: Option<&'a str>,
    pub village: Option<&'a str>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResolvedRegion {
    pub province_code: Option<String>,
    pub regency_code: Option<String>,
    pub district_code: Option<String>,
    pub village_code: Option<String>,
    pub province: Option<String>,
    pub city: Option<String>,
    pub district: Option<String>,
    pub village: Option<String>,
}

struct StepSpec {
    level: RegionLevel,
    parent_label: Option<&'static str>,
    not_under: Option<&'static str>,
}

type StepOutcome<'a> = (Option<String>, Option<String>, Option<&'a RegionRef>);

const STEPS: [StepSpec; 4] = [
    StepSpec {
        level: RegionLevel::Province,
        parent_label: None,
        not_under: None,
    },
    StepSpec {
        level: RegionLevel::Regency,
        parent_label: Some("provinsi"),
        not_under: Some("Kabupaten/Kota tidak berada di provinsi yang dipilih"),
    },
    StepSpec {
        level: RegionLevel::District,
        parent_label: Some("kabupaten/kota"),
        not_under: Some("Kecamatan tidak berada di kabupaten/kota yang dipilih"),
    },
    StepSpec {
        level: RegionLevel::Village,
        parent_label: Some("kecamatan"),
        not_under: Some("Desa/Kelurahan tidak berada di kecamatan yang dipilih"),
    },
];

fn clean_code(raw: Option<&str>) -> Option<&str> {
    raw.map(str::trim).filter(|s| !s.is_empty())
}

pub fn collect_region_codes(codes: &RegionCodes<'_>) -> Vec<String> {
    [codes.province, codes.regency, codes.district, codes.village]
        .into_iter()
        .filter_map(clean_code)
        .map(str::to_owned)
        .collect()
}

fn resolve_step<'a>(
    step: &StepSpec,
    code: Option<&'a str>,
    prev: Option<&RegionRef>,
    has_prev: bool,
    by_code: &'a HashMap<&'a str, &'a RegionRef>,
) -> Result<StepOutcome<'a>, AppError> {
    let Some(code_str) = code else {
        return Ok((None, None, None));
    };
    if let Some(parent_label) = step.parent_label
        && !has_prev
    {
        return Err(AppError::bad_request(format!(
            "Pilih {parent_label} terlebih dahulu"
        )));
    }
    let row = by_code
        .get(code_str)
        .copied()
        .ok_or_else(|| AppError::bad_request(format!("Kode wilayah tidak dikenal: {code_str}")))?;
    if row.level != step.level {
        return Err(AppError::bad_request("Tingkat wilayah tidak sesuai"));
    }
    if let Some(parent) = prev
        && row.parent_code.as_deref() != Some(parent.code.as_str())
    {
        let msg = step.not_under.unwrap_or("Wilayah tidak sesuai induknya");
        return Err(AppError::bad_request(msg));
    }
    Ok((Some(code_str.to_owned()), Some(row.name.clone()), Some(row)))
}

pub fn resolve_region(
    codes: &RegionCodes<'_>,
    found: &[RegionRef],
) -> Result<ResolvedRegion, AppError> {
    let by_code: HashMap<&str, &RegionRef> =
        found.iter().map(|row| (row.code.as_str(), row)).collect();
    let inputs = [
        clean_code(codes.province),
        clean_code(codes.regency),
        clean_code(codes.district),
        clean_code(codes.village),
    ];
    let mut chosen: [Option<String>; 4] = [None, None, None, None];
    let mut names: [Option<String>; 4] = [None, None, None, None];
    let mut prev: Option<&RegionRef> = None;

    for (idx, step) in STEPS.iter().enumerate() {
        let has_prev = idx == 0 || chosen[idx - 1].is_some();
        let (code, name, row) = resolve_step(step, inputs[idx], prev, has_prev, &by_code)?;
        chosen[idx] = code;
        names[idx] = name;
        prev = row;
    }

    let [province_code, regency_code, district_code, village_code] = chosen;
    let [province, city, district, village] = names;
    Ok(ResolvedRegion {
        province_code,
        regency_code,
        district_code,
        village_code,
        province,
        city,
        district,
        village,
    })
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn sample_regions() -> Vec<RegionRef> {
        vec![
            RegionRef {
                code: "32".to_owned(),
                name: "JAWA BARAT".to_owned(),
                level: RegionLevel::Province,
                parent_code: None,
            },
            RegionRef {
                code: "32.04".to_owned(),
                name: "KAB. BANDUNG".to_owned(),
                level: RegionLevel::Regency,
                parent_code: Some("32".to_owned()),
            },
            RegionRef {
                code: "32.04.10".to_owned(),
                name: "SOREANG".to_owned(),
                level: RegionLevel::District,
                parent_code: Some("32.04".to_owned()),
            },
            RegionRef {
                code: "32.04.10.2001".to_owned(),
                name: "PARUNGSERAB".to_owned(),
                level: RegionLevel::Village,
                parent_code: Some("32.04.10".to_owned()),
            },
            RegionRef {
                code: "31".to_owned(),
                name: "DKI JAKARTA".to_owned(),
                level: RegionLevel::Province,
                parent_code: None,
            },
            RegionRef {
                code: "31.71".to_owned(),
                name: "JAKARTA PUSAT".to_owned(),
                level: RegionLevel::Regency,
                parent_code: Some("31".to_owned()),
            },
        ]
    }

    #[test]
    fn resolves_partial_and_full_top_down_prefixes() -> TestResult {
        let found = sample_regions();
        let partial = resolve_region(
            &RegionCodes {
                province: Some("32"),
                regency: Some("32.04"),
                district: None,
                village: None,
            },
            &found,
        )?;
        assert_eq!(partial.province.as_deref(), Some("JAWA BARAT"));
        assert_eq!(partial.city.as_deref(), Some("KAB. BANDUNG"));
        assert_eq!(partial.district, None);
        assert_eq!(partial.village, None);

        let full = resolve_region(
            &RegionCodes {
                province: Some("32"),
                regency: Some("32.04"),
                district: Some("32.04.10"),
                village: Some("32.04.10.2001"),
            },
            &found,
        )?;
        assert_eq!(full.village.as_deref(), Some("PARUNGSERAB"));
        Ok(())
    }

    #[test]
    fn rejects_child_without_parent_level_mismatch_and_parent_mismatch() -> TestResult {
        let found = sample_regions();
        let no_parent = resolve_region(
            &RegionCodes {
                province: None,
                regency: Some("32.04"),
                district: None,
                village: None,
            },
            &found,
        )
        .err()
        .ok_or("expected missing parent error")?;
        assert_eq!(no_parent.status_code(), StatusCode::BAD_REQUEST);
        assert_eq!(no_parent.to_string(), "Pilih provinsi terlebih dahulu");

        let bad_level = resolve_region(
            &RegionCodes {
                province: Some("32.04"),
                regency: None,
                district: None,
                village: None,
            },
            &found,
        )
        .err()
        .ok_or("expected level mismatch")?;
        assert_eq!(bad_level.status_code(), StatusCode::BAD_REQUEST);
        assert_eq!(bad_level.to_string(), "Tingkat wilayah tidak sesuai");

        let bad_parent = resolve_region(
            &RegionCodes {
                province: Some("32"),
                regency: Some("31.71"),
                district: None,
                village: None,
            },
            &found,
        )
        .err()
        .ok_or("expected parent mismatch")?;
        assert_eq!(bad_parent.status_code(), StatusCode::BAD_REQUEST);
        assert_eq!(
            bad_parent.to_string(),
            "Kabupaten/Kota tidak berada di provinsi yang dipilih"
        );
        Ok(())
    }
}
