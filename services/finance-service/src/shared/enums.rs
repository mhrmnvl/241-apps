use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use utoipa::ToSchema;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("invalid {enum_name} value: {value}")]
pub struct EnumParseError {
    pub enum_name: &'static str,
    pub value: String,
}

macro_rules! define_finance_enum {
    ($name:ident { $($variant:ident => $wire:literal),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, ToSchema)]
        #[serde(rename_all = "SCREAMING_SNAKE_CASE")]
        pub enum $name {
            $($variant,)+
        }

        impl $name {
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $wire,)+
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(self.as_str())
            }
        }

        impl FromStr for $name {
            type Err = EnumParseError;

            fn from_str(raw: &str) -> Result<Self, Self::Err> {
                match raw {
                    $($wire => Ok(Self::$variant),)+
                    _ => Err(EnumParseError {
                        enum_name: stringify!($name),
                        value: raw.to_owned(),
                    }),
                }
            }
        }
    };
}

define_finance_enum!(AccountType {
    Asset => "ASSET",
    Liability => "LIABILITY",
    NetAsset => "NET_ASSET",
    Revenue => "REVENUE",
    Expense => "EXPENSE",
});

define_finance_enum!(NormalBalance {
    Debit => "DEBIT",
    Credit => "CREDIT",
});

define_finance_enum!(FundRestriction {
    Unrestricted => "UNRESTRICTED",
    Restricted => "RESTRICTED",
});

define_finance_enum!(FundKind {
    Operational => "OPERATIONAL",
    Savings => "SAVINGS",
});

define_finance_enum!(CashAccountType {
    Cash => "CASH",
    Bank => "BANK",
});

define_finance_enum!(CategoryDirection {
    Inflow => "INFLOW",
    Outflow => "OUTFLOW",
});

define_finance_enum!(CategoryScope {
    Internal => "INTERNAL",
    External => "EXTERNAL",
    General => "GENERAL",
});

define_finance_enum!(FiscalPeriodStatus {
    Open => "OPEN",
    Closed => "CLOSED",
});

define_finance_enum!(JournalSourceType {
    OpeningBalance => "OPENING_BALANCE",
    CashInflow => "CASH_INFLOW",
    CashOutflow => "CASH_OUTFLOW",
    CashTransfer => "CASH_TRANSFER",
    FundTransfer => "FUND_TRANSFER",
    BillIssue => "BILL_ISSUE",
    BillPayment => "BILL_PAYMENT",
    BillWaiver => "BILL_WAIVER",
    BillWriteoff => "BILL_WRITEOFF",
    SavingsDeposit => "SAVINGS_DEPOSIT",
    SavingsWithdrawal => "SAVINGS_WITHDRAWAL",
    AdmissionImport => "ADMISSION_IMPORT",
    PayrollImport => "PAYROLL_IMPORT",
    ManualAdjustment => "MANUAL_ADJUSTMENT",
    Reversal => "REVERSAL",
});

define_finance_enum!(JournalStatus {
    Posted => "POSTED",
    Reversed => "REVERSED",
});

define_finance_enum!(CashTransactionStatus {
    Draft => "DRAFT",
    PendingApproval => "PENDING_APPROVAL",
    Approved => "APPROVED",
    Rejected => "REJECTED",
    Voided => "VOIDED",
});

define_finance_enum!(TransferStatus {
    Posted => "POSTED",
    Voided => "VOIDED",
});

define_finance_enum!(DocPrefix {
    Ju => "JU",
    Km => "KM",
    Kk => "KK",
    Kt => "KT",
    Inv => "INV",
    Kwt => "KWT",
    Tab => "TAB",
    Trf => "TRF",
    Str => "STR",
});

define_finance_enum!(BillingCycle {
    Monthly => "MONTHLY",
    Semester => "SEMESTER",
    OneTime => "ONE_TIME",
});

define_finance_enum!(PayerKind {
    Applicant => "APPLICANT",
    Student => "STUDENT",
});

define_finance_enum!(DiscountType {
    Percentage => "PERCENTAGE",
    FixedAmount => "FIXED_AMOUNT",
});

define_finance_enum!(BillScheduleStatus {
    Settled => "SETTLED",
    Running => "RUNNING",
    Overdue => "OVERDUE",
});

define_finance_enum!(BillStatus {
    Open => "OPEN",
    Partial => "PARTIAL",
    Paid => "PAID",
    Waived => "WAIVED",
    WrittenOff => "WRITTEN_OFF",
    Voided => "VOIDED",
});

define_finance_enum!(BillAdjustmentKind {
    Waiver => "WAIVER",
    Writeoff => "WRITEOFF",
});

define_finance_enum!(PaymentMethod {
    Cash => "CASH",
    Transfer => "TRANSFER",
});

define_finance_enum!(PaymentStatus {
    Posted => "POSTED",
    Voided => "VOIDED",
});

define_finance_enum!(SavingsTxType {
    Deposit => "DEPOSIT",
    Withdrawal => "WITHDRAWAL",
    OpeningBalance => "OPENING_BALANCE",
});

define_finance_enum!(SavingsTxStatus {
    Posted => "POSTED",
    Voided => "VOIDED",
});

define_finance_enum!(BudgetPlanStatus {
    Draft => "DRAFT",
    Approved => "APPROVED",
    Superseded => "SUPERSEDED",
});

define_finance_enum!(TransferConfirmationStatus {
    Pending => "PENDING",
    Approved => "APPROVED",
    Rejected => "REJECTED",
});

define_finance_enum!(CashierDepositStatus {
    Draft => "DRAFT",
    Submitted => "SUBMITTED",
    Received => "RECEIVED",
    Rejected => "REJECTED",
});

define_finance_enum!(CashierDepositSourceType {
    BillPayment => "BILL_PAYMENT",
    SavingsDeposit => "SAVINGS_DEPOSIT",
    CashInflow => "CASH_INFLOW",
});

#[cfg(test)]
mod tests {
    use super::*;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn round_trips_screaming_snake_case_enums() -> TestResult {
        assert_eq!(AccountType::NetAsset.as_str(), "NET_ASSET");
        assert_eq!("NET_ASSET".parse::<AccountType>()?, AccountType::NetAsset);
        assert_eq!(
            serde_json::to_string(&JournalSourceType::OpeningBalance)?,
            "\"OPENING_BALANCE\""
        );
        assert_eq!(
            "CASH_INFLOW".parse::<CashierDepositSourceType>()?,
            CashierDepositSourceType::CashInflow
        );
        assert_eq!(DocPrefix::Str.as_str(), "STR");
        assert_eq!("WRITTEN_OFF".parse::<BillStatus>()?, BillStatus::WrittenOff);
        assert!("UNKNOWN".parse::<BillStatus>().is_err());
        Ok(())
    }
}
