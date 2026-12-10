use platform_core::error::AppError;

use super::update_refs::SettledParent;
use crate::modules::applicant::domain::dto_detail::ApplicationDetailDto;
use crate::modules::applicant::domain::dto_request::UpdateMyApplicationRequest;
use crate::modules::applicant::domain::region::{
    RegionCodes, ResolvedRegion, collect_region_codes, resolve_region,
};
use crate::modules::applicant::repo::models::{ParentDbInput, SharedParentAddress};
use crate::platform::region_lookup::{RegionLookupPort, RegionRef};

pub type ResolvedAddresses = (
    Option<ResolvedRegion>,
    Option<Vec<ParentDbInput>>,
    Option<SharedParentAddress>,
);

fn stored_region(app: &ApplicationDetailDto) -> ResolvedRegion {
    ResolvedRegion {
        province_code: app.province_code.clone(),
        regency_code: app.regency_code.clone(),
        district_code: app.district_code.clone(),
        village_code: app.village_code.clone(),
        province: app.province.clone(),
        city: app.city.clone(),
        district: app.district.clone(),
        village: app.village.clone(),
    }
}

fn gather_wanted_codes(student_codes: &[String], parents: Option<&[SettledParent]>) -> Vec<String> {
    let mut wanted = student_codes.to_vec();
    if let Some(list) = parents {
        for p in list
            .iter()
            .filter(|p| p.req.same_address_as_student == Some(false))
        {
            wanted.extend(collect_region_codes(&RegionCodes {
                province: p.req.province_code.as_deref(),
                regency: p.req.regency_code.as_deref(),
                district: p.req.district_code.as_deref(),
                village: p.req.village_code.as_deref(),
            }));
        }
    }
    wanted
}

pub async fn resolve_addresses(
    app: &ApplicationDetailDto,
    req: &UpdateMyApplicationRequest,
    parents: Option<&[SettledParent]>,
    region_lookup: &dyn RegionLookupPort,
) -> Result<ResolvedAddresses, AppError> {
    let student_codes = RegionCodes {
        province: req.province_code.as_deref(),
        regency: req.regency_code.as_deref(),
        district: req.district_code.as_deref(),
        village: req.village_code.as_deref(),
    };
    let student_vec = collect_region_codes(&student_codes);
    let touches_region = !student_vec.is_empty();
    let wanted = gather_wanted_codes(&student_vec, parents);
    let found = if wanted.is_empty() {
        Vec::new()
    } else {
        region_lookup.by_codes(&wanted).await?
    };

    let student_region = if touches_region {
        Some(resolve_region(&student_codes, &found)?)
    } else {
        None
    };
    let shared = SharedParentAddress {
        street: req.street.clone().or_else(|| app.street.clone()),
        rt: req.rt.clone().or_else(|| app.rt.clone()),
        rw: req.rw.clone().or_else(|| app.rw.clone()),
        postal_code: req.postal_code.clone().or_else(|| app.postal_code.clone()),
        region: student_region.clone().unwrap_or_else(|| stored_region(app)),
    };
    let parent_inputs = parents
        .map(|list| {
            list.iter()
                .map(|p| map_parent_input(p, &shared, &found))
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?;
    let address_touched = touches_region
        || req.street.is_some()
        || req.rt.is_some()
        || req.rw.is_some()
        || req.postal_code.is_some();
    let shared_prop = (parents.is_none() && address_touched).then_some(shared);
    Ok((student_region, parent_inputs, shared_prop))
}

fn map_parent_input(
    p: &SettledParent,
    shared: &SharedParentAddress,
    found: &[RegionRef],
) -> Result<ParentDbInput, AppError> {
    let own = p.req.same_address_as_student == Some(false);
    let (same_address_as_student, street, rt, rw, postal_code, region) = if own {
        let resolved = resolve_region(
            &RegionCodes {
                province: p.req.province_code.as_deref(),
                regency: p.req.regency_code.as_deref(),
                district: p.req.district_code.as_deref(),
                village: p.req.village_code.as_deref(),
            },
            found,
        )?;
        (
            false,
            p.req.street.clone(),
            p.req.rt.clone(),
            p.req.rw.clone(),
            p.req.postal_code.clone(),
            resolved,
        )
    } else {
        (
            true,
            shared.street.clone(),
            shared.rt.clone(),
            shared.rw.clone(),
            shared.postal_code.clone(),
            shared.region.clone(),
        )
    };
    Ok(ParentDbInput {
        relation: p.req.relation,
        name: p.req.name.clone(),
        nik: p.req.nik.clone(),
        birth_place: p.req.birth_place.clone(),
        birth_date: p.birth_date,
        phone: p.req.phone.clone(),
        occupation_id: p.req.occupation_id,
        education_id: p.req.education_id,
        income_range_id: p.req.income_range_id,
        life_status_id: p.req.life_status_id,
        domicile_id: p.req.domicile_id,
        residence_id: p.req.residence_id,
        same_address_as_student,
        street,
        rt,
        rw,
        postal_code,
        region,
        is_primary: p.is_primary,
    })
}
