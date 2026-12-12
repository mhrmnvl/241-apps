import type {
  CreateEmployeeInput,
  Employee,
  UpdateEmployeeInput,
} from './types'

export interface EmployeeCreateFormValues {
  name: string
  nik: string
  gender: 'MALE' | 'FEMALE'
  birthPlace: string
  birthDate: string
  email?: string
  phone?: string
  nip?: string
  nuptk?: string
  employmentTypeId: string
  positionId?: string
}

export interface EmployeeEditFormValues {
  nip?: string
  nuptk?: string
  employmentTypeId: string
  positionId?: string
}

const POSITION_CATEGORY_LABELS: Record<string, string> = {
  ACADEMIC: 'Akademik',
  MANAGEMENT: 'Pimpinan',
  FINANCE: 'Keuangan',
  ADMIN: 'Tata Usaha',
}

export function getPrimaryPosition(employee: Employee): string {
  const primary = employee.positions?.find((ep) => ep.isPrimary)
  return primary?.position?.name ?? '-'
}

export function positionCategoryLabel(
  code?: string,
  fallback?: string,
): string {
  if (!code) return fallback ?? '-'
  return POSITION_CATEGORY_LABELS[code] ?? fallback ?? code
}

export function buildEmployeeCreatePayload(
  values: EmployeeCreateFormValues,
): CreateEmployeeInput {
  const nip = values.nip?.trim() || undefined
  const nuptk = values.nuptk?.trim() || undefined
  const nik = values.nik.trim()
  return {
    name: values.name.trim(),
    nik,
    gender: values.gender,
    birthPlace: values.birthPlace.trim(),
    birthDate: values.birthDate,
    employmentTypeId: values.employmentTypeId,
    positionId: values.positionId?.trim() || undefined,
    identifier: nip ?? nik,
    email: values.email?.trim() || undefined,
    phone: values.phone?.trim() || undefined,
    nip,
    nuptk,
  }
}

function patchNullableText(
  next: string | undefined,
  previous: string | null | undefined,
): string | null | undefined {
  const trimmed = next?.trim() ?? ''
  if (trimmed.length > 0) return trimmed
  return previous ? null : undefined
}

export function buildEmployeeUpdatePayload(
  values: EmployeeEditFormValues,
  original?: Pick<Employee, 'nip' | 'nuptk'> | null,
): UpdateEmployeeInput {
  return {
    nip: patchNullableText(values.nip, original?.nip),
    nuptk: patchNullableText(values.nuptk, original?.nuptk),
    employmentTypeId: values.employmentTypeId,
  }
}

export interface PositionChangeResult {
  employeeId: string
  positionId: string
  oldPositionLinkId: string | null
}

export function resolvePositionChange(
  employeeId: string | undefined,
  newPositionId: string,
  originalPositionId: string,
  originalPositionLinkId: string | null,
): PositionChangeResult | null {
  if (!employeeId || !newPositionId || newPositionId === originalPositionId) {
    return null
  }
  return {
    employeeId,
    positionId: newPositionId,
    oldPositionLinkId: originalPositionLinkId,
  }
}
