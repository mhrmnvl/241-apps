import { describe, expect, it, vi } from 'vitest'
import { fetchAllPages } from './fetchAllPages'

vi.mock('@mts241alikhlash/web-shared/utils/all-rows', () => ({
  warnIfTruncated: vi.fn(),
}))

import { warnIfTruncated } from '@mts241alikhlash/web-shared/utils/all-rows'

describe('fetchAllPages', () => {
  it('clamps pageSize to 100 and concatenates every page up to total', async () => {
    const calls: { page: number; limit: number }[] = []
    const rows = await fetchAllPages(
      (page, limit) => {
        calls.push({ page, limit })
        const start = (page - 1) * limit
        const count = Math.min(limit, 250 - start)
        return Promise.resolve({
          data: Array.from({ length: count }, (_, i) => start + i),
          meta: { total: 250 },
        })
      },
      { pageSize: 500 },
    )

    expect(calls).toEqual([
      { page: 1, limit: 100 },
      { page: 2, limit: 100 },
      { page: 3, limit: 100 },
    ])
    expect(rows).toHaveLength(250)
    expect(rows[0]).toBe(0)
    expect(rows[249]).toBe(249)
  })

  it('calls warnIfTruncated when total exceeds maxPages * pageSize', async () => {
    vi.mocked(warnIfTruncated).mockClear()
    const rows = await fetchAllPages(
      (page, limit) =>
        Promise.resolve({
          data: Array.from({ length: limit }, (_, i) => `${page}-${i}`),
          meta: { total: 350 },
        }),
      { pageSize: 100, maxPages: 2 },
    )

    expect(rows).toHaveLength(200)
    expect(warnIfTruncated).toHaveBeenCalledWith(350, 200)
  })
})
