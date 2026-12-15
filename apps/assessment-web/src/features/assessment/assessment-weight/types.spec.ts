import { describe, expect, it } from 'vitest'
import {
  emptyPartWeights,
  emptySumatifShares,
  sharesTotal,
  toPartWeights,
  toSumatifShares,
  toWeightRows,
} from './types'
import { assessmentWeightSchema } from './schemas/assessmentWeightSchema'

describe('assessment-weight helpers and schema', () => {
  it('round-trips part weights and optional sumatif shares', () => {
    const parts = { SUMATIF: 60, FINAL: 40 }
    const shares = { DAILY: 50, ASSIGNMENT: 25, PRACTICAL: 25, MIDTERM: 0 }
    const rows = toWeightRows(parts, shares)

    expect(toPartWeights(rows)).toEqual(parts)
    expect(toSumatifShares(rows)).toEqual(shares)
    expect(sharesTotal(emptySumatifShares())).toBe(0)
    expect(emptyPartWeights()).toEqual({ SUMATIF: 0, FINAL: 0 })
  })

  it('requires SUMATIF + FINAL to equal 100%', () => {
    expect(
      assessmentWeightSchema.safeParse({ SUMATIF: 60, FINAL: 40 }).success,
    ).toBe(true)
    expect(
      assessmentWeightSchema.safeParse({ SUMATIF: 50, FINAL: 40 }).success,
    ).toBe(false)
  })
})
