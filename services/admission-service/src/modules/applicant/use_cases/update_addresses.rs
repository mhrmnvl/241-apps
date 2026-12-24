use platform_core::error::AppError;
use platform_core::patch::PatchField;

use super::update_refs::SettledParent;
use crate::clients::region_lookup::{RegionLookupPort, RegionRef};
use crate::modules::applicant::domain::dto_detail::ApplicationDetailDto;
use crate::modules::applicant::domain::dto_request::UpdateMyApplicationRequest;
use crate::modules::applicant::domain::region::{
    RegionCodes, ResolvedRegion, collect_region_codes, resolve_region,
};
use crate::modules::applicant::repo::models::ParentDbInput;

pub(crate) type ResolvedAddresses = (Option<ResolvedRegion>, Option<Vec<ParentDbInput>>, bool);

fn clean_patch(field: &PatchField<String>) -> Option<&str> {
    field
        .value()
        .map(String::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

fn student_region_plan<'a>(
    app: &'a ApplicationDetailDto,
    req: &'a UpdateMyApplicationRequest,
) -> (bool, [Option<&'a str>; 4]) {
    let fields = [
        &req.province_code,
        &req.regency_code,
        &req.district_code,
        &req.village_code,
    ];
    let touches_non_empty = fields.iter().any(|f| clean_patch(f).is_some());
    if touches_non_empty {
        return (
            true,
            [
                clean_patch(fields[0]),
                clean_patch(fields[1]),
                clean_patch(fields[2]),
                clean_patch(fields[3]),
            ],
        );
    }
    let Some(clear_idx) = fields.iter().position(|f| matches!(f, PatchField::Clear)) else {
        return (false, [None, None, None, None]);
    };
    let stored = [
        app.province_code.as_deref(),
        app.regency_code.as_deref(),
        app.district_code.as_deref(),
        app.village_code.as_deref(),
    ];
    let mut codes = [None, None, None, None];
    for ((code, field), stored_code) in codes.iter_mut().zip(fields).zip(stored).take(clear_idx) {
        *code = match field {
            PatchField::Unchanged => stored_code,
            PatchField::Clear | PatchField::Set(_) => None,
        };
    }
    (true, codes)
}

fn gather_wanted_codes(
    touches_student: bool,
    student_codes: &[Option<&str>; 4],
    parents: Option<&[SettledParent]>,
) -> Vec<String> {
    let mut wanted = if touches_student {
        student_codes
            .iter()
            .flatten()
            .map(|s| (*s).to_owned())
            .collect()
    } else {
        Vec::new()
    };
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

pub(crate) async fn resolve_addresses(
    app: &ApplicationDetailDto,
    req: &UpdateMyApplicationRequest,
    parents: Option<&[SettledParent]>,
    region_lookup: &dyn RegionLookupPort,
) -> Result<ResolvedAddresses, AppError> {
    let (touches_region, student_codes) = student_region_plan(app, req);
    let wanted = gather_wanted_codes(touches_region, &student_codes, parents);
    let found = if wanted.is_empty() {
        Vec::new()
    } else {
        region_lookup.by_codes(&wanted).await?
    };

    let student_region = if touches_region {
        Some(resolve_region(
            &RegionCodes {
                province: student_codes[0],
                regency: student_codes[1],
                district: student_codes[2],
                village: student_codes[3],
            },
            &found,
        )?)
    } else {
        None
    };

    let parent_inputs = parents
        .map(|list| {
            list.iter()
                .map(|p| map_parent_input(p, &found))
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?;

    let address_touched = touches_region
        || req.street.is_changed()
        || req.rt.is_changed()
        || req.rw.is_changed()
        || req.postal_code.is_changed();
    let sync_shared_address = parents.is_some() || address_touched;
    Ok((student_region, parent_inputs, sync_shared_address))
}

fn map_parent_input(p: &SettledParent, found: &[RegionRef]) -> Result<ParentDbInput, AppError> {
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
        (true, None, None, None, None, ResolvedRegion::default())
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
