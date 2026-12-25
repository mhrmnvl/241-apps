import { describe, expect, it } from 'vitest'
import { filterOptions } from './filterOptions'

describe('filterOptions', () => {
  it('offers everything first, then each label in its own order', () => {
    expect(
      filterOptions('Semua status', { OPEN: 'Terbuka', CLOSED: 'Ditutup' }),
    ).toEqual([
      { value: 'ALL', label: 'Semua status' },
      { value: 'OPEN', label: 'Terbuka' },
      { value: 'CLOSED', label: 'Ditutup' },
    ])
  })
})
