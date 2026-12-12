import type { components } from '@mts241alikhlash/admission-api'

export type BankAccountDto = components['schemas']['BankAccountDto']
export type CreateBankAccountRequest =
  components['schemas']['CreateBankAccountRequest']
export type UpdateBankAccountRequest =
  components['schemas']['UpdateBankAccountRequest']

export interface BankAccountFormPayload {
  bankName: string
  accountNumber: string
  accountHolder: string
  isActive: boolean
}
