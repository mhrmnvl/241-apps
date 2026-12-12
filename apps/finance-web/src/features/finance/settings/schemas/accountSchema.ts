import { toTypedSchema } from '@mts241alikhlash/ui/form'
import * as z from 'zod'
import type { AccountItem, CashAccountItem } from '../../shared/types'

export const BANK_OPTIONS = [
  'Bank BSI',
  'Bank BJB',
  'Bank BJB Syariah',
  'Bank BRI',
  'Bank BNI',
  'Bank Mandiri',
  'Bank BCA',
  'Bank BCA Syariah',
  'Bank Muamalat',
  'Bank BTN',
  'Bank BTN Syariah',
  'Bank Mega Syariah',
  'Bank Danamon',
  'Bank CIMB Niaga',
  'Bank Permata',
] as const

export const OTHER_BANK = '__OTHER__'

export function buildAvailableCashCoaOptions(
  accounts: readonly AccountItem[],
  cashAccounts: readonly CashAccountItem[],
) {
  const boundIds = new Set(cashAccounts.map((item) => item.coaAccountId))
  return accounts
    .filter(
      (acc) =>
        acc.type === 'ASSET' &&
        acc.isPosting &&
        acc.isActive &&
        acc.code.startsWith('11') &&
        !boundIds.has(acc.id),
    )
    .map((acc) => ({
      value: acc.id,
      label: `${acc.code} - ${acc.name}`,
    }))
}

export const accountFormSchema = toTypedSchema(
  z.object({
    code: z
      .string()
      .trim()
      .min(1, 'Kode akun wajib diisi')
      .max(20, 'Kode akun maksimal 20 karakter'),
    name: z
      .string()
      .trim()
      .min(1, 'Nama akun wajib diisi')
      .max(150, 'Nama akun maksimal 150 karakter'),
    type: z.enum(['ASSET', 'LIABILITY', 'NET_ASSET', 'REVENUE', 'EXPENSE']),
    normalBalance: z.enum(['DEBIT', 'CREDIT']),
    restriction: z.enum(['NONE', 'UNRESTRICTED', 'RESTRICTED']),
    parentId: z.string(),
    isPosting: z.boolean(),
  }),
)

export const cashAccountFormSchema = toTypedSchema(
  z.object({
    code: z
      .string()
      .trim()
      .min(1, 'Kode akun kas wajib diisi')
      .max(30, 'Kode akun kas maksimal 30 karakter'),
    name: z
      .string()
      .trim()
      .min(1, 'Nama akun kas wajib diisi')
      .max(150, 'Nama akun kas maksimal 150 karakter'),
    type: z.enum(['CASH', 'BANK']),
    coaAccountId: z.string(),
    bankName: z.string().max(100, 'Nama bank maksimal 100 karakter'),
    accountNumber: z.string().max(50, 'Nomor rekening maksimal 50 karakter'),
    accountHolder: z.string().max(150, 'Nama pemilik maksimal 150 karakter'),
    isDefault: z.boolean(),
  }),
)
