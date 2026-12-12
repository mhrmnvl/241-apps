import type { components, paths } from '@mts241alikhlash/finance-api'

export type FeeTypeItem = components['schemas']['FeeTypeDto']
export type CreateFeeTypePayload = components['schemas']['CreateFeeTypeRequest']
export type UpdateFeeTypePayload = components['schemas']['UpdateFeeTypeRequest']
export type ListFeeTypesQuery = NonNullable<
  paths['/finance-fee-configs/types']['get']['parameters']['query']
>

export type FeePackageLineItem = components['schemas']['FeePackageItemDto']
export type FeePackageItem = components['schemas']['FeePackageDto']
export type FeePackageLinePayload = components['schemas']['FeePackageItemInput']
export type CreateFeePackagePayload =
  components['schemas']['CreateFeePackageRequest']
export type UpdateFeePackagePayload =
  components['schemas']['UpdateFeePackageRequest']
export type ListFeePackagesQuery = NonNullable<
  paths['/finance-fee-configs/packages']['get']['parameters']['query']
>

export type StudentFeeConcessionItem =
  components['schemas']['StudentFeeConcessionDto']
export type CreateConcessionPayload =
  components['schemas']['CreateStudentFeeConcessionRequest']
export type UpdateConcessionPayload =
  components['schemas']['UpdateStudentFeeConcessionRequest']
export type ListConcessionsQuery = NonNullable<
  paths['/finance-fee-configs/concessions']['get']['parameters']['query']
>

export type BillLineItem = components['schemas']['BillItemDto']
export type BillAdjustmentItem = components['schemas']['BillAdjustmentDto']
export type StudentBillItem = components['schemas']['StudentBillDto']
export type ListBillsQuery = NonNullable<
  paths['/finance-bills']['get']['parameters']['query']
>
export type IssueBillPayload = components['schemas']['IssueBillRequest']
export type BulkSppPayload = components['schemas']['BulkSppRequest']
export type BulkSppResult = components['schemas']['BulkSppResponse']
export type AdjustBillPayload = components['schemas']['AdjustBillRequest']
export type VoidBillPayload = components['schemas']['VoidBillRequest']

export type StudentPaymentItem = components['schemas']['StudentPaymentDto']
export type StudentPaymentAllocationItem =
  components['schemas']['StudentPaymentAllocationDto']
export type PaymentProofFileItem = components['schemas']['PaymentProofFileDto']
export type PaymentReceiptItem = components['schemas']['PaymentReceiptDto']
export type PaymentReceiptLineItem =
  components['schemas']['PaymentReceiptItemDto']
export type PaymentReceiptBillItem =
  components['schemas']['PaymentReceiptBillDto']
export type CreatePaymentPayload = components['schemas']['CreatePaymentRequest']
export type PaymentAllocationPayload =
  components['schemas']['PaymentAllocationRequest']
export type VoidPaymentPayload = components['schemas']['VoidPaymentRequest']
export type ListPaymentsQuery = NonNullable<
  paths['/finance-payments']['get']['parameters']['query']
>

export type StudentSavingsAccountItem =
  components['schemas']['StudentSavingsAccountDto']
export type StudentSavingsAccountsMeta =
  components['schemas']['StudentSavingsAccountListMetaDto']
export type StudentSavingsTransactionItem =
  components['schemas']['StudentSavingsTransactionDto']
export type StudentSavingsTransactionsMeta =
  components['schemas']['StudentSavingsTransactionsMetaDto']
export type DepositSavingsPayload =
  components['schemas']['DepositSavingsRequest']
export type WithdrawSavingsPayload =
  components['schemas']['WithdrawSavingsRequest']
export type VoidSavingsTransactionPayload =
  components['schemas']['VoidSavingsTransactionRequest']
export type ListSavingsAccountsQuery = NonNullable<
  paths['/finance-savings']['get']['parameters']['query']
>
export type ListSavingsTransactionsQuery = NonNullable<
  paths['/finance-savings/{userId}/transactions']['get']['parameters']['query']
>

export type MeFinanceSummary = components['schemas']['MeFinanceSummaryDto']
export type MeSavingsMeta = components['schemas']['MeSavingsMetaDto']
export type MeBillsQuery = NonNullable<
  paths['/me/finance/bills']['get']['parameters']['query']
>
export type MePaymentsQuery = NonNullable<
  paths['/me/finance/payments']['get']['parameters']['query']
>
export type MeSavingsQuery = NonNullable<
  paths['/me/finance/savings']['get']['parameters']['query']
>

export type MeBankAccountItem = components['schemas']['MeBankAccountDto']
export type TransferConfirmationItem =
  components['schemas']['TransferConfirmationDto']
export type TransferConfirmationLineItem =
  components['schemas']['TransferConfirmationItemDto']
export type TransferConfirmationStatus =
  components['schemas']['TransferConfirmationStatus']
export type ListMeTransferConfirmationsQuery = NonNullable<
  paths['/me/finance/transfer-confirmations']['get']['parameters']['query']
>
export type ListTransferConfirmationsQuery = NonNullable<
  paths['/finance-payments/transfer-confirmations']['get']['parameters']['query']
>
export type ApproveTransferConfirmationPayload =
  components['schemas']['ApproveTransferConfirmationRequest']
export type RejectTransferConfirmationPayload =
  components['schemas']['RejectTransferConfirmationRequest']

export type UnremittedCashReceiptItem =
  components['schemas']['UnremittedCashReceiptDto']
export type CashierDepositSourceType =
  components['schemas']['CashierDepositSourceType']
export type CashierDepositSourceItemPayload =
  components['schemas']['CashierDepositSourceItemRequest']
export type CashierDepositItem = components['schemas']['CashierDepositDto']
export type CashierDepositLineItem =
  components['schemas']['CashierDepositItemDto']
export type CashierDepositDetailItem =
  components['schemas']['CashierDepositDetailDto']
export type CashierDepositStatus = components['schemas']['CashierDepositStatus']
export type ListUnremittedPaymentsQuery = NonNullable<
  paths['/finance-payments/deposits/unremitted']['get']['parameters']['query']
>
export type ListCashierDepositsQuery = NonNullable<
  paths['/finance-payments/deposits']['get']['parameters']['query']
>
export type CreateCashierDepositPayload =
  components['schemas']['CreateCashierDepositRequest']
export type UpdateCashierDepositPayload =
  components['schemas']['UpdateCashierDepositRequest']
export type RejectCashierDepositPayload =
  components['schemas']['RejectCashierDepositRequest']
