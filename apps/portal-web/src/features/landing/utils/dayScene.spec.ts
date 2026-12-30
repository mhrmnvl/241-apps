import { describe, expect, it } from 'vitest'
import { DAY_END, dayPosition, minuteAt } from './dayScene'

const starts = [300, 390, 420, 600]

describe('the place of a time on the day line', () => {
  it('puts each stop at the middle of its label', () => {
    expect(starts.map((start) => dayPosition(starts, start))).toEqual([
      0.125, 0.375, 0.625, 0.875,
    ])
    expect(dayPosition(starts, DAY_END)).toBe(1)
  })

  it('puts the minutes between two stops in proportion', () => {
    expect(dayPosition(starts, 345)).toBeCloseTo(0.25)
    expect(dayPosition(starts, 405)).toBeCloseTo(0.5)
  })

  it('reads the time back in steps of five minutes', () => {
    for (const minute of [300, 345, 390, 405, 600, 1000, DAY_END]) {
      expect(minuteAt(starts, dayPosition(starts, minute))).toBe(minute)
    }
    expect(minuteAt(starts, 0.26)).toBe(350)
  })

  it('stays on the day when the pointer leaves the line', () => {
    expect(minuteAt(starts, -0.4)).toBe(300)
    expect(minuteAt(starts, 0)).toBe(300)
    expect(minuteAt(starts, 1.5)).toBe(DAY_END)
  })
})
