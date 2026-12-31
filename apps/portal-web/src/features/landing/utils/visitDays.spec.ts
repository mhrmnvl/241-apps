import { describe, expect, it } from 'vitest'
import { visitDays } from './visitDays'

describe('visitDays', () => {
  it('starts tomorrow and keeps only the days of the school', () => {
    expect(visitDays('2027-01-01', [1, 6], 3)).toEqual([
      '2027-01-02',
      '2027-01-04',
      '2027-01-09',
    ])
    expect(visitDays('2027-01-02', [7], 2)).toEqual([
      '2027-01-03',
      '2027-01-10',
    ])
    expect(visitDays('2027-01-02', [1, 2, 3, 4, 5, 6, 7], 10)).toHaveLength(10)
    expect(visitDays('2027-01-02', [], 10)).toEqual([])
  })
})
