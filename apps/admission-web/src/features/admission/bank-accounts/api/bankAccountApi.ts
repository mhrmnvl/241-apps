import { admissionClient, unwrap } from '@/shared/api/clients'
import type {
  BankAccountDto,
  CreateBankAccountRequest,
  UpdateBankAccountRequest,
} from '../types'

export async function listBankAccounts(): Promise<BankAccountDto[]> {
  return unwrap(admissionClient.GET('/admissions/bank-accounts'))
}

export async function createBankAccount(
  body: CreateBankAccountRequest,
): Promise<BankAccountDto> {
  return unwrap(admissionClient.POST('/admissions/bank-accounts', { body }))
}

export async function updateBankAccount(
  id: string,
  body: UpdateBankAccountRequest,
): Promise<BankAccountDto> {
  return unwrap(
    admissionClient.PATCH('/admissions/bank-accounts/{id}', {
      params: { path: { id } },
      body,
    }),
  )
}

export async function deleteBankAccount(id: string): Promise<void> {
  await unwrap(
    admissionClient.DELETE('/admissions/bank-accounts/{id}', {
      params: { path: { id } },
    }),
  )
}
