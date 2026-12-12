import { describe, expect, it } from 'vitest'
import { computeTotalPages, hasNextPage } from './pagination'

describe('pagination', () => {
  it('computes at least 1 total page for zero, exact multiples, and partial pages', () => {
    expect(computeTotalPages(0, 12)).toBe(1)
    expect(computeTotalPages(1, 12)).toBe(1)
    expect(computeTotalPages(12, 12)).toBe(1)
    expect(computeTotalPages(13, 12)).toBe(2)
    expect(computeTotalPages(24, 12)).toBe(2)
    expect(computeTotalPages(25, 12)).toBe(3)
    expect(computeTotalPages(10, 0)).toBe(1)
    expect(computeTotalPages(10, -5)).toBe(1)
  })

  it('determines whether a next page exists from total and limit', () => {
    expect(hasNextPage(1, 0, 12)).toBe(false)
    expect(hasNextPage(1, 12, 12)).toBe(false)
    expect(hasNextPage(1, 13, 12)).toBe(true)
    expect(hasNextPage(2, 13, 12)).toBe(false)
    expect(hasNextPage(2, 25, 12)).toBe(true)
    expect(hasNextPage(3, 25, 12)).toBe(false)
  })
})
