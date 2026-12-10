use std::collections::HashMap;
use std::hash::BuildHasher;

use platform_core::error::AppError;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct JournalLineCandidate {
    pub account_id: Uuid,
    pub fund_id: Option<Uuid>,
    pub category_id: Option<Uuid>,
    pub debit: i64,
    pub credit: i64,
    pub memo: Option<String>,
}

#[derive(Debug, Clone)]
pub struct JournalAccountRule {
    pub id: Uuid,
    pub is_posting: bool,
    pub is_active: bool,
    pub is_cash_account_coa: bool,
}

pub fn validate_journal_lines<S: BuildHasher>(
    lines: &[JournalLineCandidate],
    accounts_by_id: &HashMap<Uuid, JournalAccountRule, S>,
    allow_inactive_or_deleted: bool,
) -> Result<(i64, i64), AppError> {
    if lines.len() < 2 {
        return Err(AppError::bad_request_code(
            "UNBALANCED_JOURNAL",
            "Jurnal harus memiliki minimal 2 baris",
        ));
    }

    let mut total_debit: i64 = 0;
    let mut total_credit: i64 = 0;

    for (idx, line) in lines.iter().enumerate() {
        validate_single_line(idx + 1, line, accounts_by_id, allow_inactive_or_deleted)?;
        total_debit = total_debit.checked_add(line.debit).ok_or_else(|| {
            AppError::bad_request_code("UNBALANCED_JOURNAL", "Total debit overflow")
        })?;
        total_credit = total_credit.checked_add(line.credit).ok_or_else(|| {
            AppError::bad_request_code("UNBALANCED_JOURNAL", "Total kredit overflow")
        })?;
    }

    if total_debit != total_credit {
        return Err(AppError::bad_request_code(
            "UNBALANCED_JOURNAL",
            "Total debit harus sama dengan total kredit",
        ));
    }

    Ok((total_debit, total_credit))
}

fn validate_single_line<S: BuildHasher>(
    line_num: usize,
    line: &JournalLineCandidate,
    accounts_by_id: &HashMap<Uuid, JournalAccountRule, S>,
    allow_inactive_or_deleted: bool,
) -> Result<(), AppError> {
    if line.debit < 0 || line.credit < 0 {
        return Err(AppError::bad_request_code(
            "UNBALANCED_JOURNAL",
            format!("Baris {line_num} tidak boleh memiliki debit atau kredit negatif"),
        ));
    }
    if line.debit > 0 && line.credit > 0 {
        return Err(AppError::bad_request_code(
            "UNBALANCED_JOURNAL",
            format!("Baris {line_num} tidak boleh mengisi debit dan kredit sekaligus"),
        ));
    }
    if line.debit == 0 && line.credit == 0 {
        return Err(AppError::bad_request_code(
            "UNBALANCED_JOURNAL",
            format!("Baris {line_num} harus mengisi salah satu debit atau kredit"),
        ));
    }
    let account = accounts_by_id.get(&line.account_id).ok_or_else(|| {
        AppError::bad_request(format!("Baris {line_num} merujuk akun tidak dikenal"))
    })?;
    if !allow_inactive_or_deleted && !account.is_active {
        return Err(AppError::bad_request(format!(
            "Baris {line_num} merujuk akun yang tidak aktif"
        )));
    }
    if !allow_inactive_or_deleted && !account.is_posting {
        return Err(AppError::bad_request(format!(
            "Baris {line_num} harus merujuk akun posting"
        )));
    }
    if account.is_cash_account_coa && line.fund_id.is_none() {
        return Err(AppError::bad_request(format!(
            "Baris {line_num} merujuk akun kas dan wajib menyertakan fundId"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;

    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    fn rule(id: Uuid, is_posting: bool, is_active: bool, is_cash: bool) -> JournalAccountRule {
        JournalAccountRule {
            id,
            is_posting,
            is_active,
            is_cash_account_coa: is_cash,
        }
    }

    fn line(
        account_id: Uuid,
        fund_id: Option<Uuid>,
        debit: i64,
        credit: i64,
    ) -> JournalLineCandidate {
        JournalLineCandidate {
            account_id,
            fund_id,
            category_id: None,
            debit,
            credit,
            memo: None,
        }
    }

    #[test]
    fn validates_balanced_lines_and_enforces_cash_fund_and_posting_rules() -> TestResult {
        let cash_coa = Uuid::new_v4();
        let rev_coa = Uuid::new_v4();
        let header_coa = Uuid::new_v4();
        let inactive_coa = Uuid::new_v4();
        let fund = Uuid::new_v4();

        let accounts = HashMap::from([
            (cash_coa, rule(cash_coa, true, true, true)),
            (rev_coa, rule(rev_coa, true, true, false)),
            (header_coa, rule(header_coa, false, true, false)),
            (inactive_coa, rule(inactive_coa, true, false, false)),
        ]);

        let valid = vec![
            line(cash_coa, Some(fund), 100_000, 0),
            line(rev_coa, Some(fund), 0, 100_000),
        ];
        assert_eq!(
            validate_journal_lines(&valid, &accounts, false)?,
            (100_000, 100_000)
        );

        let unbalanced = vec![
            line(cash_coa, Some(fund), 100_000, 0),
            line(rev_coa, Some(fund), 0, 90_000),
        ];
        let err = validate_journal_lines(&unbalanced, &accounts, false)
            .err()
            .ok_or("expected unbalanced error")?;
        assert_eq!(err.status_code(), StatusCode::BAD_REQUEST);

        let missing_fund = vec![
            line(cash_coa, None, 100_000, 0),
            line(rev_coa, None, 0, 100_000),
        ];
        assert!(validate_journal_lines(&missing_fund, &accounts, false).is_err());

        let header_entry = vec![
            line(header_coa, None, 50_000, 0),
            line(rev_coa, None, 0, 50_000),
        ];
        assert!(validate_journal_lines(&header_entry, &accounts, false).is_err());

        let inactive_entry = vec![
            line(inactive_coa, None, 50_000, 0),
            line(rev_coa, None, 0, 50_000),
        ];
        assert!(validate_journal_lines(&inactive_entry, &accounts, false).is_err());
        assert_eq!(
            validate_journal_lines(&inactive_entry, &accounts, true)?,
            (50_000, 50_000)
        );
        Ok(())
    }
}
