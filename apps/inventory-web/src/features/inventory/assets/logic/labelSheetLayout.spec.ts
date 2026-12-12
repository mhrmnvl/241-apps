import { describe, expect, it } from 'vitest'
import {
  DEFAULT_PAPER_ID,
  labelSheetLayout,
  nameFontMm,
  paginateLabels,
  PAPER_SIZES,
  paperById,
} from './labelSheetLayout'

describe('labelSheetLayout', () => {
  it('defines all six paper sizes with A4 as default', () => {
    expect(DEFAULT_PAPER_ID).toBe('a4')
    expect(PAPER_SIZES.map((p) => p.id)).toEqual([
      'a4',
      'f4',
      'a3',
      'a5',
      'letter',
      'legal',
    ])
    expect(paperById('unknown').id).toBe('a4')
    expect(paperById(undefined).id).toBe('a4')
    expect(paperById('f4').heightMm).toBe(330)
  })

  it('computes exact grid dimensions for every paper size', () => {
    expect(labelSheetLayout('a4')).toMatchObject({
      cellWidthMm: 64,
      cellHeightMm: 22,
      columns: 3,
      rowsPerPage: 12,
      labelsPerPage: 36,
    })
    expect(labelSheetLayout('f4')).toMatchObject({
      columns: 3,
      rowsPerPage: 14,
      labelsPerPage: 42,
    })
    expect(labelSheetLayout('a5')).toMatchObject({
      columns: 2,
      rowsPerPage: 8,
      labelsPerPage: 16,
    })
    expect(labelSheetLayout('a3')).toMatchObject({
      columns: 4,
      rowsPerPage: 18,
      labelsPerPage: 72,
    })
    expect(labelSheetLayout('letter')).toMatchObject({
      columns: 3,
      rowsPerPage: 11,
      labelsPerPage: 33,
    })
    expect(labelSheetLayout('legal')).toMatchObject({
      columns: 3,
      rowsPerPage: 15,
      labelsPerPage: 45,
    })
  })

  it('scales nameFontMm smoothly and respects the minimum floor', () => {
    const shortSize = nameFontMm('Meja')
    const longSize = nameFontMm(
      'Proyektor LCD Resolusi Tinggi Ruang Laboratorium Komputer Utama',
    )
    expect(shortSize).toBeGreaterThan(longSize)
    expect(longSize).toBeGreaterThanOrEqual(1.8)
    expect(nameFontMm('   ')).toBeGreaterThan(1.8)
  })

  it('paginates label arrays into fixed-size pages', () => {
    expect(paginateLabels([1, 2, 3, 4, 5], 2)).toEqual([[1, 2], [3, 4], [5]])
    expect(paginateLabels([], 10)).toEqual([])
    expect(paginateLabels([1, 2], 0)).toEqual([[1, 2]])
  })
})
