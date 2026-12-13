import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import { PAYER_KIND_VALUES, PAYMENT_METHOD_VALUES } from '../../shared/config'
import type { BillLineItem, PaymentAllocationPayload } from '../../shared/types'

export const paymentFormSchema = toTypedSchema(
  z.object({
    payerKind: z.enum(PAYER_KIND_VALUES),
    payerUserId: z.string().min(1, 'Pembayar wajib dipilih'),
    paymentDate: z.string().min(1, 'Tanggal pembayaran wajib diisi'),
    cashAccountId: z.string().min(1, 'Akun kas wajib dipilih'),
    paymentMethod: z.enum(PAYMENT_METHOD_VALUES),
    note: z
      .string()
      .max(1000, 'Catatan maksimal 1000 karakter')
      .optional()
      .default(''),
  }),
)

export interface AllocationValidationResult {
  valid: boolean
  totalAllocated: number
  itemErrors: Record<string, string>
  summaryError: string | null
  entries: PaymentAllocationPayload[]
}

export function validatePaymentAllocations(
  allocations: Readonly<Record<string, number>>,
  itemsById: ReadonlyMap<string, BillLineItem>,
): AllocationValidationResult {
  const itemErrors: Record<string, string> = {}
  const entries: PaymentAllocationPayload[] = []
  let totalAllocated = 0

  for (const [billItemId, rawAmount] of Object.entries(allocations)) {
    const amount = Number(rawAmount) || 0
    if (amount <= 0) continue

    const item = itemsById.get(billItemId)
    if (!item) continue

    if (!Number.isInteger(amount)) {
      itemErrors[billItemId] = 'Nominal alokasi harus berupa bilangan bulat'
      continue
    }

    if (amount > item.remainingAmount) {
      itemErrors[billItemId] = 'Nominal alokasi melebihi sisa item tagihan'
      continue
    }

    totalAllocated += amount
    entries.push({
      billId: item.billId,
      billItemId: item.id,
      amount,
    })
  }

  const hasItemErrors = Object.keys(itemErrors).length > 0
  let summaryError: string | null = null
  if (!hasItemErrors && entries.length === 0) {
    summaryError = 'Isi nominal pembayaran minimal pada 1 item tagihan'
  } else if (hasItemErrors) {
    summaryError = 'Periksa kembali nominal alokasi yang melebihi sisa item'
  }

  return {
    valid: !hasItemErrors && entries.length > 0 && totalAllocated > 0,
    totalAllocated,
    itemErrors,
    summaryError,
    entries,
  }
}
