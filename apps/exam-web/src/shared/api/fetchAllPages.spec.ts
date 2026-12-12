import { beforeEach, describe, expect, it, vi } from 'vitest'

const { warnIfTruncated } = vi.hoisted(() => ({
  warnIfTruncated: vi.fn(),
}))

vi.mock('@mts241alikhlash/web-shared/utils/all-rows', () => ({
  warnIfTruncated,
}))

import { fetchAllPages } from './fetchAllPages'

describe('fetchAllPages', () => {
  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('fetches once when total fits in a single page', async () => {
    const fetchPage = vi.fn().mockResolvedValue({
      data: [{ id: '1' }, { id: '2' }],
      meta: { total: 2 },
    })

    const rows = await fetchAllPages(fetchPage)

    expect(rows).toEqual([{ id: '1' }, { id: '2' }])
    expect(fetchPage).toHaveBeenCalledTimes(1)
    expect(fetchPage).toHaveBeenCalledWith(1, 100)
    expect(warnIfTruncated).not.toHaveBeenCalled()
  })

  it('fetches all pages for total = 250 with limit = 100 and preserves order', async () => {
    const page1 = Array.from({ length: 100 }, (_, i) => ({ id: `p1-${i}` }))
    const page2 = Array.from({ length: 100 }, (_, i) => ({ id: `p2-${i}` }))
    const page3 = Array.from({ length: 50 }, (_, i) => ({ id: `p3-${i}` }))
    const pages = new Map([
      [1, page1],
      [2, page2],
      [3, page3],
    ])
    const fetchPage = vi
      .fn()
      .mockImplementation((page: number, limit: number) => {
        const delay = page === 2 ? 20 : 5
        return new Promise((resolve) => {
          setTimeout(() => {
            resolve({
              data: pages.get(page) ?? [],
              meta: { total: 250, page, limit },
            })
          }, delay)
        })
      })

    const rows = await fetchAllPages(fetchPage)

    expect(fetchPage).toHaveBeenCalledTimes(3)
    expect(fetchPage).toHaveBeenNthCalledWith(1, 1, 100)
    expect(fetchPage).toHaveBeenCalledWith(2, 100)
    expect(fetchPage).toHaveBeenCalledWith(3, 100)
    expect(rows).toEqual([...page1, ...page2, ...page3])
    expect(warnIfTruncated).not.toHaveBeenCalled()
  })

  it('clamps pageSize above 100 down to 100', async () => {
    const fetchPage = vi.fn().mockResolvedValue({
      data: [{ id: '1' }],
      meta: { total: 1 },
    })

    await fetchAllPages(fetchPage, { pageSize: 500 })

    expect(fetchPage).toHaveBeenCalledWith(1, 100)
  })

  it('calls warnIfTruncated when total exceeds maxPages * pageSize', async () => {
    const page1 = Array.from({ length: 100 }, (_, i) => ({ id: `1-${i}` }))
    const page2 = Array.from({ length: 100 }, (_, i) => ({ id: `2-${i}` }))
    const fetchPage = vi.fn().mockImplementation((page: number) =>
      Promise.resolve({
        data: page === 1 ? page1 : page2,
        meta: { total: 250 },
      }),
    )

    const rows = await fetchAllPages(fetchPage, {
      pageSize: 100,
      maxPages: 2,
      concurrency: 2,
    })

    expect(fetchPage).toHaveBeenCalledTimes(2)
    expect(rows).toHaveLength(200)
    expect(warnIfTruncated).toHaveBeenCalledTimes(1)
    expect(warnIfTruncated).toHaveBeenCalledWith(250, 200)
  })
})
