import { describe, expect, it } from 'vitest'
import { PROVINCES } from '../data/provinces'
import { capitalQuestion } from './capitalQuiz'
import { strokePath } from './strokePath'
import { weeksToGoal } from './savingsPlan'

describe('weeksToGoal', () => {
  it('counts a started week as a whole one', () => {
    expect(weeksToGoal(350_000, 50_000, 25_000)).toBe(12)
    expect(weeksToGoal(100_001, 0, 50_000)).toBe(3)
  })

  it('needs no week when the goal is reached and has no answer without saving', () => {
    expect(weeksToGoal(100_000, 100_000, 5000)).toBe(0)
    expect(weeksToGoal(100_000, 150_000, 5000)).toBe(0)
    expect(weeksToGoal(100_000, 0, 0)).toBeNull()
    expect(weeksToGoal(100_000, 0, -5)).toBeNull()
  })
})

describe('capitalQuestion', () => {
  it('asks every province once before one comes back', () => {
    const asked = PROVINCES.map((_, turn) => capitalQuestion(turn).province)
    expect(new Set(asked).size).toBe(PROVINCES.length)
    expect(capitalQuestion(PROVINCES.length).province).toBe(asked[0])
  })

  it('offers three different cities with the right one among them', () => {
    for (let turn = 0; turn < PROVINCES.length; turn += 1) {
      const { choices, answer } = capitalQuestion(turn)
      expect(new Set(choices).size).toBe(3)
      expect(choices).toContain(answer)
    }
  })

  it('moves the right answer around', () => {
    const places = [0, 1, 2].map((turn) => {
      const { choices, answer } = capitalQuestion(turn)
      return choices.indexOf(answer)
    })
    expect(new Set(places).size).toBe(3)
  })
})

describe('strokePath', () => {
  it('draws a dot for a tap and a curve for a drag', () => {
    expect(strokePath([{ x: 5, y: 6 }])).toBe('M5 6L5 6')
    expect(
      strokePath([
        { x: 0, y: 0 },
        { x: 10, y: 0 },
        { x: 10, y: 20 },
      ]),
    ).toBe('M0 0Q10 0 10 10L10 20')
    expect(strokePath([])).toBe('')
  })
})
