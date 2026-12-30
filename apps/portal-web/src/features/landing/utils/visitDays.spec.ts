import { describe, expect, it } from 'vitest'
import { visitDays } from './visitDays'

describe('visitDays', () => {
  it('starts tomorrow and leaves out Sundays', () => {
    expect(visitDays('2027-01-01', 5)).toEqual([
      '2027-01-02',
      '2027-01-04',
      '2027-01-05',
      '2027-01-06',
      '2027-01-07',
    ])
    expect(visitDays('2027-01-02', 1)).toEqual(['2027-01-04'])
    expect(visitDays('2027-01-02', 8)).toHaveLength(8)
  })
})
