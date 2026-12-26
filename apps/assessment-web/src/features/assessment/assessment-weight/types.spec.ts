import { describe, expect, it } from 'vitest'
import {
  emptyPartWeights,
  emptySummativeShares,
  sharesTotal,
  toPartWeights,
  toSummativeShares,
  toWeightRows,
} from './types'
import { assessmentWeightSchema } from './schemas/assessmentWeightSchema'

describe('assessment-weight helpers and schema', () => {
  it('round-trips part weights and optional summative shares', () => {
    const parts = { SUMMATIVE: 60, FINAL: 40 }
    const shares = { DAILY: 50, ASSIGNMENT: 25, PRACTICAL: 25, MIDTERM: 0 }
    const rows = toWeightRows(parts, shares)

    expect(toPartWeights(rows)).toEqual(parts)
    expect(toSummativeShares(rows)).toEqual(shares)
    expect(sharesTotal(emptySummativeShares())).toBe(0)
    expect(emptyPartWeights()).toEqual({ SUMMATIVE: 0, FINAL: 0 })
  })

  it('requires SUMATIF + FINAL to equal 100%', () => {
    expect(
      assessmentWeightSchema.safeParse({ SUMMATIVE: 60, FINAL: 40 }).success,
    ).toBe(true)
    expect(
      assessmentWeightSchema.safeParse({ SUMMATIVE: 50, FINAL: 40 }).success,
    ).toBe(false)
  })
})
