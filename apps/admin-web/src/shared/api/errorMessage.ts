import { createErrorReader } from '@mts241alikhlash/web-shared/utils/error-reader'
import type { components as PortalComponents } from '@mts241alikhlash/portal-api'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'

export type FileUsageReference =
  PortalComponents['schemas']['FileUsageReference']

const ADMIN_ERROR_CODES: Record<string, string> = {
  USER_USERNAME_EXISTS: 'Username sudah digunakan oleh akun lain.',
  ROLE_CODE_EXISTS: 'Kode role sudah digunakan.',
  ROLE_ALREADY_ASSIGNED: 'Pengguna sudah memiliki role tersebut.',
  PERMISSION_CODE_EXISTS: 'Kode permission sudah terdaftar.',
  PERMISSION_ALREADY_ASSIGNED: 'Role sudah memiliki permission tersebut.',
  SCHOOL_UNIT_EXISTS: 'Profil sekolah sudah terdaftar.',
  SCHOOL_UNIT_NPSN_EXISTS: 'NPSN sudah terdaftar.',
  SCHOOL_UNIT_ADDRESS_EXISTS: 'Alamat utama sekolah sudah terdaftar.',
  SCHOOL_UNIT_TYPE_EXISTS: 'Kode tipe sekolah sudah terdaftar.',
  RELIGION_EXISTS: 'Nama agama sudah terdaftar.',
  RELIGION_IN_USE:
    'Agama masih digunakan pada data profil dan tidak dapat dihapus.',
  BLOOD_TYPE_EXISTS: 'Golongan darah sudah terdaftar.',
  BLOOD_TYPE_IN_USE:
    'Golongan darah masih digunakan pada data profil dan tidak dapat dihapus.',
  FILE_IN_USE:
    'Berkas masih digunakan oleh konten aktif dan tidak dapat dihapus.',
  EMPTY_FILE: 'Berkas unggahan tidak boleh kosong.',
  FILE_TOO_LARGE: 'Ukuran berkas melebihi batas maksimal 5 MB.',
  INVALID_FILE_TYPE: 'Tipe berkas tidak diizinkan atau tidak valid.',
  INVALID_MULTIPART: 'Data unggahan berkas tidak valid.',
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null
}

function isFileUsageReference(value: unknown): value is FileUsageReference {
  return (
    isRecord(value) &&
    typeof value.label === 'string' &&
    typeof value.isPublic === 'boolean'
  )
}

function hasReferences(body: object): body is { references?: unknown } {
  return 'references' in body
}

export function extractFileInUseReferences(
  error: unknown,
): FileUsageReference[] {
  if (!(error instanceof ServiceRequestError)) return []
  const body = error.response.data
  if (!hasReferences(body) || !Array.isArray(body.references)) return []
  return body.references.filter(isFileUsageReference)
}

export function isSchoolUnitNotSetUpError(error: unknown): boolean {
  if (!(error instanceof ServiceRequestError)) return false
  if (error.response.status !== 404) return false
  const raw = error.response.data.message
  const text = Array.isArray(raw) ? raw.join(' ') : (raw ?? '')
  return /school unit has not been set up yet/i.test(text)
}

const readAdminError = createErrorReader(ADMIN_ERROR_CODES)

export function extractAdminError(error: unknown, fallback: string): string {
  const labels = extractFileInUseReferences(error).map((item) => item.label)
  return labels.length > 0
    ? `Berkas masih digunakan oleh: ${labels.join(', ')}.`
    : readAdminError(error, fallback)
}
