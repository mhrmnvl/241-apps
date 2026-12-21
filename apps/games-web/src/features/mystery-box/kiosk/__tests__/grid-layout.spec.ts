import { describe, expect, it } from 'vitest'
import { computeBoxGridLayout } from '../grid-layout'

describe('computeBoxGridLayout', () => {
  it('makes boxes large for small counts and smoothly shrinks for hundreds of boxes inside one viewport', () => {
    const small = computeBoxGridLayout(6, 1408, 700)
    const medium = computeBoxGridLayout(16, 1408, 700)
    const fifty = computeBoxGridLayout(50, 1408, 700)
    const hundred = computeBoxGridLayout(100, 1408, 700)
    const twoHundred = computeBoxGridLayout(200, 1408, 700)

    expect(small.cols * small.rows).toBeGreaterThanOrEqual(6)
    expect(medium.cols * medium.rows).toBeGreaterThanOrEqual(16)
    expect(fifty.cols * fifty.rows).toBeGreaterThanOrEqual(50)
    expect(hundred.cols * hundred.rows).toBeGreaterThanOrEqual(100)
    expect(twoHundred.cols * twoHundred.rows).toBeGreaterThanOrEqual(200)

    expect(small.cellSize).toBeGreaterThan(medium.cellSize)
    expect(medium.cellSize).toBeGreaterThan(fifty.cellSize)
    expect(fifty.cellSize).toBeGreaterThan(hundred.cellSize)
    expect(hundred.cellSize).toBeGreaterThan(twoHundred.cellSize)

    expect(small.fontPx).toBeGreaterThan(hundred.fontPx)
    expect(twoHundred.fontPx).toBeGreaterThanOrEqual(11)
    expect(twoHundred.cellSize).toBeGreaterThan(55)
  })

  it('guarantees zero vertical overflow inside container dimensions for 1 to 300 boxes', () => {
    for (const count of [1, 4, 14, 30, 100, 250, 300]) {
      const layout = computeBoxGridLayout(count, 1248, 540)
      const usedW =
        layout.cols * layout.cellSize + layout.gap * (layout.cols - 1)
      const usedH =
        layout.rows * layout.cellSize + layout.gap * (layout.rows - 1)
      expect(layout.cols * layout.rows).toBeGreaterThanOrEqual(count)
      expect(usedW).toBeLessThanOrEqual(1248.5)
      expect(usedH).toBeLessThanOrEqual(540.5)
    }
  })
})
