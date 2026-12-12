import { describe, expect, it } from 'vitest'
import { ServiceRequestError } from '@mts241alikhlash/web-shared/utils/service-client'
import {
  blankToNull,
  blankToUndefined,
  clampPageLimit,
  extractInventoryError,
  formatInventoryDate,
  formatInventoryDateTime,
  formatRupiah,
} from './format'

const INVENTORY_ERROR_CODES = [
  'APPROVAL_NOT_PENDING',
  'CATEGORY_CYCLE',
  'INVALID_REFERENCE',
  'INVALID_RETURN_ITEMS',
  'INVALID_UNIT_STATUS',
  'INVALID_WORKFLOW_STEPS',
  'LOAN_ALREADY_RETURNED',
  'LOAN_NOT_RETURNABLE',
  'NO_NEXT_APPROVER',
  'PROTECTED_SYSTEM_STATUS',
  'RESOURCE_IN_USE',
  'UNIT_NOT_FOUND',
  'UNIT_NOT_LENDABLE',
  'UNIT_STATUS_LOCKED',
] as const

describe('inventory shared formatters and error translator', () => {
  it('formats rupiah in IDR without decimals and returns dash for empty values', () => {
    const formatted = formatRupiah(1500000)
    expect(formatted).toMatch(/Rp\s*1\.500\.000/)
    expect(formatted).not.toContain(',')
    expect(formatRupiah(0)).toMatch(/Rp\s*0/)
    expect(formatRupiah(null)).toBe('-')
    expect(formatRupiah(undefined)).toBe('-')
    expect(formatRupiah(Number.NaN)).toBe('-')
  })

  it('formats civil dates in UTC without off-by-one shift', () => {
    const formatted = formatInventoryDate('2026-04-01')
    expect(formatted).toContain('01')
    expect(formatted).toContain('Apr')
    expect(formatted).toContain('2026')
    expect(formatInventoryDate('2026-04-01T00:00:00Z')).toBe(formatted)
    expect(formatInventoryDate(null)).toBe('-')
    expect(formatInventoryDate(undefined)).toBe('-')
    expect(formatInventoryDate('invalid')).toBe('-')
  })

  it('formats timestamps in Asia/Jakarta with WIB suffix', () => {
    const formatted = formatInventoryDateTime('2026-04-01T07:30:00Z')
    expect(formatted.endsWith(' WIB')).toBe(true)
    expect(formatted).toContain('2026')
    expect(formatted).toContain('14')
    expect(formatted).toContain('30')
    expect(formatInventoryDateTime(null)).toBe('-')
    expect(formatInventoryDateTime('not-a-date')).toBe('-')
  })

  it('normalizes blank strings with blankToNull and blankToUndefined', () => {
    expect(blankToNull('  ')).toBeNull()
    expect(blankToNull('')).toBeNull()
    expect(blankToNull(null)).toBeNull()
    expect(blankToNull(undefined)).toBeNull()
    expect(blankToNull('abc')).toBe('abc')
    expect(blankToNull('  abc  ')).toBe('abc')

    expect(blankToUndefined(' ')).toBeUndefined()
    expect(blankToUndefined('')).toBeUndefined()
    expect(blankToUndefined(null)).toBeUndefined()
    expect(blankToUndefined(undefined)).toBeUndefined()
    expect(blankToUndefined('abc')).toBe('abc')
    expect(blankToUndefined('  abc  ')).toBe('abc')
  })

  it('clamps page limit strictly within 1..=100', () => {
    expect(clampPageLimit(500)).toBe(100)
    expect(clampPageLimit(100)).toBe(100)
    expect(clampPageLimit(25)).toBe(25)
    expect(clampPageLimit(0)).toBe(1)
    expect(clampPageLimit(-10)).toBe(1)
    expect(clampPageLimit(Number.NaN)).toBe(1)
    expect(clampPageLimit(10.9)).toBe(10)
  })

  it('maps all 14 backend inventory error codes to Indonesian copy', () => {
    for (const code of INVENTORY_ERROR_CODES) {
      const error = new ServiceRequestError(400, { code, message: 'raw' })
      const translated = extractInventoryError(error, 'fallback')
      expect(translated, `missing translation for ${code}`).not.toBe('fallback')
      expect(translated, `returned raw message for ${code}`).not.toBe('raw')
      expect(translated.length).toBeGreaterThan(10)
    }
  })

  it('handles 401/403/404 status boilerplate, custom 4xx messages, and fallbacks', () => {
    const forbidden = new ServiceRequestError(403, { message: 'Forbidden' })
    expect(extractInventoryError(forbidden, 'fallback')).toContain('izin')

    const unauthorized = new ServiceRequestError(401, {
      message: 'Unauthorized',
    })
    expect(extractInventoryError(unauthorized, 'fallback')).toContain(
      'login kembali',
    )

    const notFound = new ServiceRequestError(404, { message: 'Not found' })
    expect(extractInventoryError(notFound, 'fallback')).toContain(
      'tidak ditemukan',
    )

    const custom = new ServiceRequestError(400, {
      message: 'Jumlah unit harus minimal 1',
    })
    expect(extractInventoryError(custom, 'fallback')).toBe(
      'Jumlah unit harus minimal 1',
    )

    const joined = new ServiceRequestError(422, {
      message: ['Nama wajib diisi', 'Kategori wajib dipilih'],
    })
    expect(extractInventoryError(joined, 'fallback')).toBe(
      'Nama wajib diisi, Kategori wajib dipilih',
    )

    expect(extractInventoryError(new Error('unknown'), 'fallback')).toBe(
      'fallback',
    )
  })
})
