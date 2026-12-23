import { describe, expect, it } from 'vitest'
import { toIsoFromLocalInput, toLocalDateTimeInput } from './format'

describe('format', () => {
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
