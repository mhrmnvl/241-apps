import type { components } from '@mts241alikhlash/employee-api'

export type OfficialCode = components['schemas']['OfficialCode']

export const NO_OFFICIAL_CODE = 'NONE'

export const OFFICIAL_CODE_LABELS: Record<OfficialCode, string> = {
  PRINCIPAL: 'Kepala Madrasah',
  VICE_PRINCIPAL_CURRICULUM: 'Wakil Kepala Bidang Kurikulum',
  VICE_PRINCIPAL_STUDENT_AFFAIRS: 'Wakil Kepala Bidang Kesantrian',
  TREASURER: 'Bendahara',
}

export function isOfficialCode(value: unknown): value is OfficialCode {
  return typeof value === 'string' && Object.hasOwn(OFFICIAL_CODE_LABELS, value)
}
