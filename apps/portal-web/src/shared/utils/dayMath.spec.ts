import { describe, expect, it } from 'vitest'
import { daysUntil, laterDay, recentDays, streakLength } from './dayMath'

describe('streakLength', () => {
  it('counts back from today and allows today to be open', () => {
    const days = ['2026-12-25', '2026-12-26', '2026-12-27']
    expect(streakLength(days, '2026-12-27')).toBe(3)
    expect(streakLength(days, '2026-12-28')).toBe(3)
    expect(streakLength([...days, '2026-12-28'], '2026-12-28')).toBe(4)
  })

  it('starts again after a missed day', () => {
    expect(streakLength(['2026-12-25', '2026-12-26'], '2026-12-28')).toBe(0)
    expect(streakLength(['2026-12-25', '2026-12-28'], '2026-12-28')).toBe(1)
    expect(streakLength([], '2026-12-28')).toBe(0)
  })

  it('crosses the end of the year', () => {
    expect(streakLength(['2026-12-31', '2027-01-01'], '2027-01-01')).toBe(2)
  })
})

describe('recentDays', () => {
  it('lists the last days with today at the end', () => {
    expect(recentDays('2027-01-02', 4)).toEqual([
      '2026-12-30',
      '2026-12-31',
      '2027-01-01',
      '2027-01-02',
    ])
  })
})

describe('laterDay', () => {
  it('keeps the day of the month or takes the last one', () => {
    expect(laterDay('2026-12-28', 1)).toBe('2027-01-28')
    expect(laterDay('2026-12-28', 12)).toBe('2027-12-28')
    expect(laterDay('2027-01-31', 1)).toBe('2027-02-28')
    expect(laterDay('2027-08-31', 6)).toBe('2028-02-29')
  })
})

describe('daysUntil', () => {
  it('counts whole days, also over a new year, and goes below zero', () => {
    expect(daysUntil('2027-01-05', '2026-12-28')).toBe(8)
    expect(daysUntil('2026-12-28', '2026-12-28')).toBe(0)
    expect(daysUntil('2026-12-01', '2026-12-28')).toBe(-27)
  })
})
