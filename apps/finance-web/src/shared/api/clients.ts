import { createApiClient as createFinanceClient } from '@mts241alikhlash/finance-api'
import type {
  components as FinanceComponents,
  paths as FinancePaths,
} from '@mts241alikhlash/finance-api'
import { createApiClient as createIdentityClient } from '@mts241alikhlash/identity-api'
import type { paths as IdentityPaths } from '@mts241alikhlash/identity-api'
import identityErrors from '@mts241alikhlash/web-shared/errors/identity.json'
import financeErrors from '@mts241alikhlash/web-shared/errors/finance.json'
import { createServiceClient } from '@mts241alikhlash/web-shared/utils/service-client'

export const financeClient = createServiceClient<FinancePaths>(
  createFinanceClient,
  financeErrors,
)

export const identityClient = createServiceClient<IdentityPaths>(
  createIdentityClient,
  identityErrors,
)

export function uploadProofFormData(file: File): {
  body: { file: string }
  bodySerializer: () => FormData
} {
  const form = new FormData()
  form.append('file', file)
  return {
    body: { file: file.name },
    bodySerializer: () => form,
  }
}

export interface CreateTransferConfirmationFormPayload {
  targetCashAccountId: string
  transferDate: string
  items: { billId: string; billItemId: string; amount: number }[]
  note?: string | null
  file: File
}

export function createTransferConfirmationFormData(
  payload: CreateTransferConfirmationFormPayload,
): {
  body: FinanceComponents['schemas']['CreateMeTransferConfirmationForm']
  bodySerializer: () => FormData
} {
  const itemsJson = JSON.stringify(payload.items)
  const trimmedNote = payload.note?.trim()
  const form = new FormData()
  form.append('targetCashAccountId', payload.targetCashAccountId)
  form.append('transferDate', payload.transferDate)
  form.append('items', itemsJson)
  if (trimmedNote) form.append('note', trimmedNote)
  form.append('file', payload.file)

  return {
    body: {
      targetCashAccountId: payload.targetCashAccountId,
      transferDate: payload.transferDate,
      items: itemsJson,
      ...(trimmedNote ? { note: trimmedNote } : {}),
      file: payload.file.name,
    },
    bodySerializer: () => form,
  }
}
