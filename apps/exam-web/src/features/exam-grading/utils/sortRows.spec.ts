import { describe, expect, it } from 'vitest'
import { gradingProgress, progressRank, withSortValues } from './sortRows'

interface Row {
  name: string
  total: number
}

describe('gradingProgress', () => {
  it('tells apart done, partly done and not started', () => {
    expect(gradingProgress(0, 0)).toBeNull()
    expect(gradingProgress(30, 0)).toBe('DONE')
    expect(gradingProgress(30, 12)).toBe('PARTIAL')
    expect(gradingProgress(30, 30)).toBe('NONE')
  })

  it('ranks not started below partly done below done', () => {
    expect(progressRank(null)).toBe(0)
    expect(progressRank('NONE')).toBeLessThan(progressRank('PARTIAL'))
    expect(progressRank('PARTIAL')).toBeLessThan(progressRank('DONE'))
  })
})

describe('withSortValues', () => {
  it('gives a column its sort value and leaves the others alone', () => {
    const columns = withSortValues<Row>(
      [
        { id: 'total', header: 'Jumlah', meta: { align: 'center' as const } },
        { id: 'actions', header: 'Aksi' },
      ],
      { total: (row) => row.total },
    )
    const meta = columns[0].meta as {
      align: string
      sortValue: (row: Row) => number
    }

    expect(meta.align).toBe('center')
    expect(meta.sortValue({ name: 'a', total: 7 })).toBe(7)
    expect(columns[1].meta).toBeUndefined()
  })
})
