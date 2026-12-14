import { describe, expect, it } from 'vitest'
import { buildLayoutRows, moveRow, toLayoutPayload } from './layoutRows'
import type { LayoutRow } from './layoutRows'

const subjects = [
  { id: 'tafsir', name: 'Tafsir' },
  { id: 'pkn', name: 'PKn' },
  { id: 'mtk', name: 'Matematika' },
]

const rowsOf = (...rows: Partial<LayoutRow>[]): LayoutRow[] =>
  rows.map((row) => ({
    subjectId: 'x',
    name: 'x',
    parentLabel: '',
    sortOrder: 1,
    ...row,
  }))

describe('buildLayoutRows', () => {
  it('follows the saved order, with unplaced subjects last', () => {
    const rows = buildLayoutRows(subjects, [
      {
        subjectId: 'pkn',
        parentLabel: null,
        sortOrder: 1,
      },
      {
        subjectId: 'tafsir',
        parentLabel: 'Al-Quran',
        sortOrder: 2,
      },
    ])

    expect(rows.map((row) => [row.name, row.sortOrder])).toEqual([
      ['PKn', 1],
      ['Tafsir', 2],
      ['Matematika', 3],
    ])
    expect(rows[1]).toMatchObject({ parentLabel: 'Al-Quran' })
  })
})

describe('moveRow', () => {
  it('swaps a row with its neighbour and renumbers', () => {
    const moved = moveRow(
      rowsOf({ name: 'A', sortOrder: 1 }, { name: 'B', sortOrder: 2 }),
      1,
      -1,
    )

    expect(moved.map((row) => [row.name, row.sortOrder])).toEqual([
      ['B', 1],
      ['A', 2],
    ])
  })

  it('stays put at either end', () => {
    const rows = rowsOf({ name: 'A' }, { name: 'B' })

    expect(moveRow(rows, 0, -1)).toBe(rows)
    expect(moveRow(rows, 1, 1)).toBe(rows)
  })
})

describe('toLayoutPayload', () => {
  it('trims the sub-group and turns an empty one into null', () => {
    expect(
      toLayoutPayload(
        rowsOf({ parentLabel: '  Al-Quran ' }, { parentLabel: '  ' }),
      ).map((entry) => entry.parentLabel),
    ).toEqual(['Al-Quran', null])
  })
})
