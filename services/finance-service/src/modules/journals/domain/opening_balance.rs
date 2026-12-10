use std::collections::HashMap;
use std::hash::BuildHasher;

use platform_core::error::AppError;
use uuid::Uuid;

use crate::modules::ledger::PostJournalLineInput;
use crate::shared::enums::{FundKind, FundRestriction};

const NET_ASSET_UNRESTRICTED_CODE: &str = "3101";
const NET_ASSET_RESTRICTED_CODE: &str = "3201";
const OPENING_OFFSET_MEMO: &str = "Auto-offset opening balance equity";

#[derive(Debug, Clone)]
pub struct OpeningAccountRef {
    pub id: Uuid,
    pub code: String,
    pub is_active: bool,
    pub is_posting: bool,
}

#[derive(Debug, Clone)]
pub struct OpeningFundRef {
    pub id: Uuid,
    pub code: String,
    pub restriction: FundRestriction,
    pub kind: FundKind,
    pub is_active: bool,
}

#[derive(Debug, Clone)]
pub struct OpeningLineCandidate {
    pub account_id: Uuid,
    pub fund_id: Option<Uuid>,
    pub debit: i64,
    pub credit: i64,
    pub memo: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpeningBalanceBucket {
    pub restriction: FundRestriction,
    pub fund_id: Option<Uuid>,
    pub net: i128,
}

pub fn validate_opening_line_amounts(lines: &[OpeningLineCandidate]) -> Result<(), AppError> {
    if lines.is_empty() {
        return Err(AppError::bad_request("Saldo awal minimal memiliki 1 baris"));
    }
    for (idx, line) in lines.iter().enumerate() {
        let num = idx + 1;
        if line.debit < 0 || line.credit < 0 {
            return Err(AppError::bad_request_code(
                "UNBALANCED_JOURNAL",
                format!("Baris {num} tidak boleh memiliki debit atau kredit negatif"),
            ));
        }
        if line.debit > 0 && line.credit > 0 {
            return Err(AppError::bad_request_code(
                "UNBALANCED_JOURNAL",
                format!("Baris {num} tidak boleh mengisi debit dan kredit sekaligus"),
            ));
        }
        if line.debit == 0 && line.credit == 0 {
            return Err(AppError::bad_request_code(
                "UNBALANCED_JOURNAL",
                format!("Baris {num} harus mengisi salah satu debit atau kredit"),
            ));
        }
    }
    Ok(())
}

pub fn validate_opening_references<S1: BuildHasher, S2: BuildHasher>(
    lines: &[OpeningLineCandidate],
    accounts: &HashMap<Uuid, OpeningAccountRef, S1>,
    funds: &HashMap<Uuid, OpeningFundRef, S2>,
) -> Result<(), AppError> {
    for (idx, line) in lines.iter().enumerate() {
        let num = idx + 1;
        let account = accounts.get(&line.account_id).ok_or_else(|| {
            AppError::not_found(format!("Baris {num} merujuk akun tidak dikenal"))
        })?;
        if !account.is_active {
            return Err(AppError::bad_request(format!(
                "Baris {num} merujuk akun yang tidak aktif"
            )));
        }
        if !account.is_posting {
            return Err(AppError::bad_request(format!(
                "Baris {num} harus merujuk akun posting"
            )));
        }
        if account.code == NET_ASSET_UNRESTRICTED_CODE || account.code == NET_ASSET_RESTRICTED_CODE
        {
            return Err(AppError::bad_request(
                "Baris saldo awal tidak boleh langsung menggunakan akun aset neto 3101 atau 3201",
            ));
        }
        if let Some(fund_id) = line.fund_id {
            validate_opening_fund(num, fund_id, funds)?;
        }
    }
    Ok(())
}

fn validate_opening_fund<S: BuildHasher>(
    line_num: usize,
    fund_id: Uuid,
    funds: &HashMap<Uuid, OpeningFundRef, S>,
) -> Result<(), AppError> {
    let fund = funds.get(&fund_id).ok_or_else(|| {
        AppError::not_found(format!("Baris {line_num} merujuk dana tidak dikenal"))
    })?;
    if fund.kind == FundKind::Savings {
        return Err(AppError::conflict(
            "SAVINGS_OPENING_USE_SUBLEDGER",
            "Saldo awal dana tabungan harus dicatat melalui subledger tabungan santri",
        ));
    }
    if !fund.is_active {
        return Err(AppError::bad_request(format!(
            "Baris {line_num} merujuk dana yang tidak aktif"
        )));
    }
    Ok(())
}

pub fn compute_opening_buckets<S: BuildHasher>(
    lines: &[OpeningLineCandidate],
    funds: &HashMap<Uuid, OpeningFundRef, S>,
) -> Vec<OpeningBalanceBucket> {
    let mut index_by_key: HashMap<(FundRestriction, Option<Uuid>), usize> = HashMap::new();
    let mut buckets: Vec<OpeningBalanceBucket> = Vec::new();
    for line in lines {
        let restriction = line
            .fund_id
            .and_then(|id| funds.get(&id))
            .map_or(FundRestriction::Unrestricted, |f| f.restriction);
        let key = (restriction, line.fund_id);
        let delta = i128::from(line.debit) - i128::from(line.credit);
        if let Some(&idx) = index_by_key.get(&key) {
            buckets[idx].net += delta;
        } else {
            index_by_key.insert(key, buckets.len());
            buckets.push(OpeningBalanceBucket {
                restriction,
                fund_id: line.fund_id,
                net: delta,
            });
        }
    }
    buckets.into_iter().filter(|b| b.net != 0).collect()
}

pub fn build_opening_offset_lines(
    buckets: &[OpeningBalanceBucket],
    unrestricted_account_id: Option<Uuid>,
    restricted_account_id: Option<Uuid>,
) -> Result<Vec<PostJournalLineInput>, AppError> {
    let mut lines = Vec::with_capacity(buckets.len());
    for bucket in buckets {
        let account_id = match bucket.restriction {
            FundRestriction::Restricted => restricted_account_id,
            FundRestriction::Unrestricted => unrestricted_account_id,
        }
        .ok_or_else(|| {
            AppError::not_found(format!(
                "Akun aset neto sistem untuk {} tidak ditemukan",
                bucket.restriction.as_str()
            ))
        })?;
        let amount = i64::try_from(bucket.net.abs())
            .map_err(|_| AppError::bad_request("Nominal offset saldo awal melebihi batas"))?;
        lines.push(PostJournalLineInput {
            account_id,
            fund_id: bucket.fund_id,
            category_id: None,
            debit: if bucket.net < 0 { amount } else { 0 },
            credit: if bucket.net > 0 { amount } else { 0 },
            memo: Some(OPENING_OFFSET_MEMO.to_owned()),
        });
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn acc(id: Uuid, code: &str, active: bool, posting: bool) -> OpeningAccountRef {
        OpeningAccountRef {
            id,
            code: code.to_owned(),
            is_active: active,
            is_posting: posting,
        }
    }

    fn fund(
        id: Uuid,
        code: &str,
        restriction: FundRestriction,
        kind: FundKind,
        active: bool,
    ) -> OpeningFundRef {
        OpeningFundRef {
            id,
            code: code.to_owned(),
            restriction,
            kind,
            is_active: active,
        }
    }

    fn cand(
        account_id: Uuid,
        fund_id: Option<Uuid>,
        debit: i64,
        credit: i64,
    ) -> OpeningLineCandidate {
        OpeningLineCandidate {
            account_id,
            fund_id,
            debit,
            credit,
            memo: None,
        }
    }

    fn op_fund(id: Uuid, code: &str, restriction: FundRestriction) -> OpeningFundRef {
        fund(id, code, restriction, FundKind::Operational, true)
    }

    #[test]
    fn opening_balance_buckets_by_restriction_and_fund_id_and_builds_offsets() -> TestResult {
        let cash = Uuid::new_v4();
        let payable = Uuid::new_v4();
        let spp = Uuid::new_v4();
        let bos = Uuid::new_v4();
        let eq_unres = Uuid::new_v4();
        let eq_res = Uuid::new_v4();
        let funds = HashMap::from([
            (spp, op_fund(spp, "SPP", FundRestriction::Unrestricted)),
            (bos, op_fund(bos, "BOS", FundRestriction::Restricted)),
        ]);
        let lines = vec![
            cand(cash, Some(spp), 500_000, 0),
            cand(payable, Some(spp), 0, 100_000),
            cand(cash, Some(bos), 250_000, 0),
            cand(payable, None, 0, 75_000),
        ];

        let buckets = compute_opening_buckets(&lines, &funds);
        assert_eq!(buckets.len(), 3);
        let nets: Vec<i128> = buckets.iter().map(|b| b.net).collect();
        assert_eq!(nets, vec![400_000, 250_000, -75_000]);

        let offsets = build_opening_offset_lines(&buckets, Some(eq_unres), Some(eq_res))?;
        let summary: Vec<(Uuid, i64, i64)> = offsets
            .iter()
            .map(|o| (o.account_id, o.debit, o.credit))
            .collect();
        assert_eq!(
            summary,
            vec![
                (eq_unres, 0, 400_000),
                (eq_res, 0, 250_000),
                (eq_unres, 75_000, 0)
            ]
        );
        Ok(())
    }

    #[test]
    fn opening_balance_rejects_direct_3101_3201_and_savings_fund() -> TestResult {
        let a_3101 = Uuid::new_v4();
        let a_3201 = Uuid::new_v4();
        let a_cash = Uuid::new_v4();
        let f_sav = Uuid::new_v4();

        let accounts = HashMap::from([
            (a_3101, acc(a_3101, "3101", true, true)),
            (a_3201, acc(a_3201, "3201", true, true)),
            (a_cash, acc(a_cash, "1101", true, true)),
        ]);
        let funds = HashMap::from([(
            f_sav,
            fund(
                f_sav,
                "TABUNGAN",
                FundRestriction::Restricted,
                FundKind::Savings,
                true,
            ),
        )]);

        for eq_id in [a_3101, a_3201] {
            let err = validate_opening_references(&[cand(eq_id, None, 100, 0)], &accounts, &funds)
                .err()
                .ok_or("expected 400")?;
            assert_eq!(err.status_code(), StatusCode::BAD_REQUEST);
        }

        let sav_err =
            validate_opening_references(&[cand(a_cash, Some(f_sav), 100, 0)], &accounts, &funds)
                .err()
                .ok_or("expected 409 savings")?;
        assert_eq!(sav_err.status_code(), StatusCode::CONFLICT);
        assert!(matches!(
            sav_err,
            AppError::Conflict {
                code: Some(ref code),
                ..
            } if code == "SAVINGS_OPENING_USE_SUBLEDGER"
        ));
        Ok(())
    }
}
