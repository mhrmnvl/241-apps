import { describe, expect, it } from 'vitest'
import {
  formatAgendaRangeWib,
  formatDateOnlyId,
  formatDateTimeWib,
  formatDateWib,
  toIsoFromLocalInput,
  toLocalDateTimeInput,
} from './format'

describe('format', () => {
  it('formats YYYY-MM-DD date-only values in UTC without timezone shift', () => {
    expect(formatDateOnlyId('2026-08-17')).toBe('17 Agustus 2026')
    expect(formatDateOnlyId('2026-01-01')).toBe('1 Januari 2026')
    expect(formatDateOnlyId('2026-12-31')).toBe('31 Desember 2026')
    expect(formatDateOnlyId('not-a-date')).toBe('-')
  })

  it('formats RFC3339 timestamps in Asia/Jakarta (WIB)', () => {
    expect(formatDateWib('2026-08-17T18:30:00.000Z')).toBe('18 Agustus 2026')
    expect(formatDateWib('invalid')).toBe('-')

    const dateTime = formatDateTimeWib('2026-08-17T01:30:00.000Z')
    expect(dateTime).toContain('17 Agustus 2026')
    expect(dateTime).toMatch(/08[.:]30/)
    expect(dateTime).toContain('WIB')
    expect(formatDateTimeWib('invalid')).toBe('-')
  })

  it('formats agenda start and end timestamps as a WIB range', () => {
    const range = formatAgendaRangeWib(
      '2026-08-17T01:00:00.000Z',
      '2026-08-17T05:30:00.000Z',
    )

    expect(range).toContain('17 Agustus 2026')
    expect(range).toContain(' – ')
    expect(range).toMatch(/08[.:]00/)
    expect(range).toMatch(/12[.:]30/)
    expect(range.endsWith('WIB')).toBe(true)
    expect(formatAgendaRangeWib('invalid', '2026-08-17T05:30:00.000Z')).toBe(
      '-',
    )
  })

  it('round-trips WIB local datetime inputs and ISO timestamps deterministically', () => {
    expect(toLocalDateTimeInput(null)).toBe('')
    expect(toLocalDateTimeInput(undefined)).toBe('')
    expect(toLocalDateTimeInput('')).toBe('')
    expect(toLocalDateTimeInput('invalid')).toBe('')

    const iso = '2026-08-17T01:30:00.000Z'
    const local = toLocalDateTimeInput(iso)
    expect(local).toBe('2026-08-17T08:30')
    expect(toIsoFromLocalInput(local)).toBe(iso)
    expect(toIsoFromLocalInput('')).toBe('')
  })
})
