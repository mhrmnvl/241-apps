import { todayWib } from '@mts241alikhlash/web-shared/utils/format'
import * as z from 'zod'
import { normalizePhone } from '@/shared/format'
import { LIFE_STATUS } from '../../shared/constants'

export interface NamedOption {
  id: string
  name: string
}

export type OptionSource = NamedOption[] | (() => NamedOption[])

export function resolveOptions(source: OptionSource): NamedOption[] {
  return typeof source === 'function' ? source() : source
}

export const requiredPostalCodeSchema = z
  .string()
  .trim()
  .refine((v) => /^\d{5}$/.test(v), {
    error: (issue) =>
      issue.input ? 'Kode pos harus 5 digit angka' : 'Kode pos wajib diisi',
  })

export const optionalPostalCodeSchema = z
  .string()
  .max(10)
  .optional()
  .default('')
  .refine((v) => !v || /^\d{5}$/.test(v), 'Kode pos harus 5 digit angka')

export const optionalRtRw = (label: string) =>
  z
    .string()
    .optional()
    .default('')
    .refine((v) => !v || /^\d{1,3}$/.test(v), `${label} harus 1–3 digit angka`)

export const requiredRtRw = (label: string) =>
  z
    .string()
    .trim()
    .refine((v) => /^\d{1,3}$/.test(v), {
      error: (issue) =>
        issue.input ? `${label} harus 1–3 digit angka` : `${label} wajib diisi`,
    })

export const nikSchema = z
  .string()
  .optional()
  .default('')
  .refine((v) => !v || /^\d{16}$/.test(v), 'NIK harus 16 digit angka')

export const phoneSchema = z
  .string()
  .max(20)
  .optional()
  .default('')
  .refine(
    (v) => !v || /^(\+62|0)8\d{8,11}$/.test(normalizePhone(v)),
    'Nomor HP harus nomor seluler (08… atau +628…)',
  )

export function countSchema(min: number, message: string) {
  return z
    .string()
    .optional()
    .default('')
    .refine(
      (v) => !v || (/^\d+$/.test(v) && Number(v) >= min && Number(v) <= 30),
      message,
    )
}

export function currentYear(): number {
  return new Date().getFullYear()
}

export function todayJakarta(): string {
  return todayWib()
}

export const yearSchema = z
  .string()
  .refine((v) => Number(v) >= 2015 && Number(v) <= currentYear(), {
    error: () => `Tahun harus antara 2015 dan ${currentYear()}`,
  })

export function isGone(lifeStatuses: NamedOption[], id: string): boolean {
  const name = lifeStatuses.find((status) => status.id === id)?.name
  return name === LIFE_STATUS.dead || name === LIFE_STATUS.unknown
}

export function isAlive(lifeStatuses: NamedOption[], id: string): boolean {
  return (
    lifeStatuses.find((status) => status.id === id)?.name === LIFE_STATUS.alive
  )
}

export function addressOwnerOf<
  T extends { relation: string; lifeStatusId: string; isPrimary: boolean },
>(parents: T[], lifeStatuses: NamedOption[]): T['relation'] {
  const father = parents.find((parent) => parent.relation === 'FATHER')
  if (father && !isGone(lifeStatuses, father.lifeStatusId)) return 'FATHER'
  return parents.find((parent) => parent.isPrimary)?.relation ?? 'FATHER'
}

export const KIP_CATEGORY = 'KIP/PIP'

export function isKipScholarship(
  categories: NamedOption[],
  categoryId: string,
): boolean {
  return (
    categories.find((category) => category.id === categoryId)?.name ===
    KIP_CATEGORY
  )
}
