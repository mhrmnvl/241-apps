import { describe, expect, it } from 'vitest'
import { morningPlan } from './morningPlan'

const BELL = 7 * 60

describe('morningPlan', () => {
  it('counts back from the bell with ten minutes to spare', () => {
    expect(morningPlan(BELL, 20, 45, null)).toEqual({
      sleep: 21 * 60 + 45,
      wake: 5 * 60 + 45,
      leave: 6 * 60 + 30,
    })
  })

  it('wakes no later than Fajr', () => {
    expect(morningPlan(BELL, 20, 45, 250).wake).toBe(250)
    expect(morningPlan(BELL, 90, 90, 250).wake).toBe(230)
  })
})
