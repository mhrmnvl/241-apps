import * as z from 'zod'
import { blankToNull } from '@/shared/format'
import type {
  CreateAssetInput,
  UpdateAssetInput,
  UpdateUnitInput,
} from '../types'

export const ASSET_NONE_FUNDING_VALUE = 'none'

const baseAssetFields = {
  name: z
    .string()
    .trim()
    .min(1, 'Nama aset wajib diisi.')
    .max(150, 'Nama aset tidak boleh lebih dari 150 karakter.'),
  categoryId: z.string().min(1, 'Silakan pilih kategori aset.'),
  brand: z
    .string()
    .max(100, 'Merek tidak boleh lebih dari 100 karakter.')
    .default(''),
  model: z
    .string()
    .max(100, 'Model tidak boleh lebih dari 100 karakter.')
    .default(''),
  purchaseDate: z.string().min(1, 'Mohon tentukan tanggal pembelian.'),
  purchasePrice: z
    .union([
      z.number({ error: 'Nilai pembelian harus berupa angka.' }),
      z.string().trim().min(1, 'Nilai pembelian wajib diisi.'),
    ])
    .transform((value) => Number(value))
    .pipe(
      z
        .number({ error: 'Nilai pembelian harus berupa angka.' })
        .min(0, 'Nilai pembelian tidak boleh kurang dari 0.'),
    ),
  fundingSourceId: z.string().default(ASSET_NONE_FUNDING_VALUE),
  notes: z.string().default(''),
}

export const createAssetSchema = z.object({
  ...baseAssetFields,
  quantity: z.coerce
    .number({ error: 'Jumlah harus berupa angka.' })
    .int('Jumlah harus bilangan bulat.')
    .min(1, 'Jumlah minimal 1.')
    .max(500, 'Jumlah maksimal 500.'),
  locationId: z.string().min(1, 'Silakan pilih lokasi penempatan.'),
  statusId: z.string().min(1, 'Silakan tentukan status aset.'),
  conditionId: z.string().min(1, 'Silakan tentukan kondisi aset.'),
})

export type CreateAssetFormValues = z.infer<typeof createAssetSchema>

export const updateAssetSchema = z.object(baseAssetFields)

export type UpdateAssetFormValues = z.infer<typeof updateAssetSchema>

export const unitEditSchema = z.object({
  conditionId: z.string().min(1, 'Pilih kondisi.'),
  statusId: z.string().min(1, 'Pilih status.'),
  locationId: z.string().min(1, 'Pilih lokasi.'),
  barcode: z
    .string()
    .max(100, 'Barcode tidak boleh lebih dari 100 karakter.')
    .default(''),
  notes: z.string().default(''),
})

export type UnitEditFormValues = z.infer<typeof unitEditSchema>

function normalizeFundingSource(value: string): string | null {
  const trimmed = value.trim()
  if (trimmed.length === 0 || trimmed === ASSET_NONE_FUNDING_VALUE) return null
  return trimmed
}

export function buildAssetCreatePayload(
  values: CreateAssetFormValues,
): CreateAssetInput {
  return {
    name: values.name.trim(),
    categoryId: values.categoryId,
    brand: blankToNull(values.brand),
    model: blankToNull(values.model),
    purchaseDate: values.purchaseDate,
    purchasePrice: Math.trunc(Number(values.purchasePrice)),
    fundingSourceId: normalizeFundingSource(values.fundingSourceId),
    quantity: Math.trunc(Number(values.quantity)),
    locationId: values.locationId,
    statusId: values.statusId,
    conditionId: values.conditionId,
    notes: blankToNull(values.notes),
  }
}

export function buildAssetUpdatePayload(
  values: UpdateAssetFormValues,
): UpdateAssetInput {
  return {
    name: values.name.trim(),
    categoryId: values.categoryId,
    brand: blankToNull(values.brand),
    model: blankToNull(values.model),
    purchaseDate: values.purchaseDate,
    purchasePrice: Math.trunc(Number(values.purchasePrice)),
    fundingSourceId: normalizeFundingSource(values.fundingSourceId),
    notes: blankToNull(values.notes),
  }
}

export function buildUnitUpdatePayload(
  values: UnitEditFormValues,
  statusLocked: boolean,
): UpdateUnitInput {
  const payload: UpdateUnitInput = {
    conditionId: values.conditionId,
    locationId: values.locationId,
    barcode: blankToNull(values.barcode),
    notes: blankToNull(values.notes),
  }
  if (!statusLocked) {
    payload.statusId = values.statusId
  }
  return payload
}
