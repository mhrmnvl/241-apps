import { describe, expect, it } from 'vitest'
import { entryAcademicYear } from './entryYear'

describe('entryAcademicYear', () => {
  it.each([
    [6, '2026-12-28', '2027/2028'],
    [6, '2027-06-30', '2027/2028'],
    [6, '2027-07-01', '2028/2029'],
    [1, '2026-12-28', '2032/2033'],
  ])('sends grade %i on %s to %s', (grade, today, year) => {
    expect(entryAcademicYear(grade, today)).toBe(year)
  })
})
