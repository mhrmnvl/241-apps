import * as z from 'zod'
import { blankToNull } from '@/shared/format'
import type {
  CreateCategoryInput,
  CreateConditionInput,
  CreateFundingSourceInput,
  CreateLocationInput,
  CreateStatusInput,
  InventoryStatus,
  InventoryStatusKey,
  UpdateCategoryInput,
  UpdateConditionInput,
  UpdateFundingSourceInput,
  UpdateLocationInput,
  UpdateStatusInput,
} from '../types'

export const STATUS_NONE_VALUE = 'NONE'

const STATUS_KEY_ENUM = z.enum([
  'AVAILABLE',
  'LOAN_PENDING',
  'LOAN_APPROVED',
  'LOANED',
  'LOAN_RETURNED',
  'LOAN_REJECTED',
  'LOAN_CANCELLED',
])

export const categoryFormSchema = z.object({
  code: z.string().trim().min(1, 'Kode wajib diisi.'),
  name: z.string().trim().min(1, 'Nama wajib diisi.'),
  depreciationRatePercent: z.coerce
    .number({ error: 'Penyusutan harus berupa angka.' })
    .min(0, 'Minimal 0%.')
    .max(100, 'Maksimal 100%.'),
})

export type CategoryFormValues = z.infer<typeof categoryFormSchema>

export const fundingSourceFormSchema = z.object({
  code: z.string().trim().min(1, 'Kode wajib diisi.'),
  name: z.string().trim().min(1, 'Nama sumber dana wajib diisi.'),
  description: z.string().default(''),
})

export type FundingSourceFormValues = z.infer<typeof fundingSourceFormSchema>

export const locationFormSchema = z.object({
  code: z.string().trim().min(1, 'Kode wajib diisi.'),
  name: z.string().trim().min(1, 'Nama lokasi wajib diisi.'),
  building: z.string().default(''),
  room: z.string().default(''),
  rack: z.string().default(''),
  description: z.string().default(''),
})

export type LocationFormValues = z.infer<typeof locationFormSchema>

export const conditionFormSchema = z.object({
  code: z.string().trim().min(1, 'Kode wajib diisi.'),
  name: z.string().trim().min(1, 'Nama kondisi wajib diisi.'),
  isUsable: z.boolean().default(true),
})

export type ConditionFormValues = z.infer<typeof conditionFormSchema>

export const statusFormSchema = z.object({
  code: z.string().trim().min(1, 'Kode wajib diisi.'),
  name: z.string().trim().min(1, 'Nama status wajib diisi.'),
  allowTransactions: z.boolean().default(true),
  systemKey: z.string().default(STATUS_NONE_VALUE),
})

export type StatusFormValues = z.infer<typeof statusFormSchema>

export interface StatusProtectionState {
  systemKeyLocked: boolean
  allowTransactionsLocked: boolean
  canDelete: boolean
}

export function statusProtectionState(
  status: InventoryStatus | null | undefined,
): StatusProtectionState {
  const key = status?.systemKey ?? null
  if (!key) {
    return {
      systemKeyLocked: false,
      allowTransactionsLocked: false,
      canDelete: true,
    }
  }
  return {
    systemKeyLocked: true,
    allowTransactionsLocked: key !== 'AVAILABLE',
    canDelete: false,
  }
}

function parseSystemKey(value: string): InventoryStatusKey | null {
  if (value === STATUS_NONE_VALUE) return null
  const parsed = STATUS_KEY_ENUM.safeParse(value)
  return parsed.success ? parsed.data : null
}

export function buildCategoryCreatePayload(
  values: CategoryFormValues,
): CreateCategoryInput {
  return {
    code: values.code.trim(),
    name: values.name.trim(),
    depreciationRatePercent: Number(values.depreciationRatePercent),
  }
}

export function buildCategoryUpdatePayload(
  values: CategoryFormValues,
): UpdateCategoryInput {
  return {
    name: values.name.trim(),
    depreciationRatePercent: Number(values.depreciationRatePercent),
  }
}

export function buildFundingSourceCreatePayload(
  values: FundingSourceFormValues,
): CreateFundingSourceInput {
  return {
    code: values.code.trim(),
    name: values.name.trim(),
    description: blankToNull(values.description),
  }
}

export function buildFundingSourceUpdatePayload(
  values: FundingSourceFormValues,
): UpdateFundingSourceInput {
  return {
    name: values.name.trim(),
    description: blankToNull(values.description),
  }
}

export function buildLocationCreatePayload(
  values: LocationFormValues,
): CreateLocationInput {
  return {
    code: values.code.trim(),
    name: values.name.trim(),
    building: blankToNull(values.building),
    room: blankToNull(values.room),
    rack: blankToNull(values.rack),
    description: blankToNull(values.description),
  }
}

export function buildLocationUpdatePayload(
  values: LocationFormValues,
): UpdateLocationInput {
  return {
    name: values.name.trim(),
    building: blankToNull(values.building),
    room: blankToNull(values.room),
    rack: blankToNull(values.rack),
    description: blankToNull(values.description),
  }
}

export function buildConditionCreatePayload(
  values: ConditionFormValues,
): CreateConditionInput {
  return {
    code: values.code.trim(),
    name: values.name.trim(),
    isUsable: values.isUsable,
  }
}

export function buildConditionUpdatePayload(
  values: ConditionFormValues,
): UpdateConditionInput {
  return {
    name: values.name.trim(),
    isUsable: values.isUsable,
  }
}

export function buildStatusCreatePayload(
  values: StatusFormValues,
): CreateStatusInput {
  return {
    code: values.code.trim(),
    name: values.name.trim(),
    allowTransactions: values.allowTransactions,
    systemKey: parseSystemKey(values.systemKey),
  }
}

export function buildStatusUpdatePayload(
  values: StatusFormValues,
  existing: InventoryStatus,
): UpdateStatusInput {
  const protection = statusProtectionState(existing)
  const payload: UpdateStatusInput = {
    name: values.name.trim(),
  }
  if (!protection.allowTransactionsLocked) {
    payload.allowTransactions = values.allowTransactions
  }
  if (!protection.systemKeyLocked) {
    payload.systemKey = parseSystemKey(values.systemKey)
  }
  return payload
}
