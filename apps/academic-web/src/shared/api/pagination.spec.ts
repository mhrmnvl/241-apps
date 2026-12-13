import { describe, expect, it, vi } from 'vitest'
import { MAX_PAGE_LIMIT, fetchAllPages } from './pagination'

describe('pagination helpers', () => {
  it('exposes MAX_PAGE_LIMIT as 100', () => {
    expect(MAX_PAGE_LIMIT).toBe(100)
  })

  it('requests limit 100 and returns single page when total fits within one page', async () => {
    const fetchPage = vi.fn().mockResolvedValue({
      data: [{ id: '1' }, { id: '2' }],
      meta: { total: 2 },
    })

    const result = await fetchAllPages<{ id: string }>(fetchPage)

    expect(fetchPage).toHaveBeenCalledTimes(1)
    expect(fetchPage).toHaveBeenCalledWith(1, 100)
    expect(result).toEqual([{ id: '1' }, { id: '2' }])
  })

  it('fetches subsequent pages when total exceeds 100', async () => {
    const page1 = Array.from({ length: 100 }, (_, index) => ({
      id: `item-${index + 1}`,
    }))
    const page2 = Array.from({ length: 25 }, (_, index) => ({
      id: `item-${index + 101}`,
    }))
    const fetchPage = vi
      .fn()
      .mockResolvedValueOnce({ data: page1, meta: { total: 125 } })
      .mockResolvedValueOnce({ data: page2, meta: { total: 125 } })

    const result = await fetchAllPages<{ id: string }>(fetchPage)

    expect(fetchPage).toHaveBeenCalledTimes(2)
    expect(fetchPage).toHaveBeenNthCalledWith(1, 1, 100)
    expect(fetchPage).toHaveBeenNthCalledWith(2, 2, 100)
    expect(result).toHaveLength(125)
    expect(result[0]?.id).toBe('item-1')
    expect(result[124]?.id).toBe('item-125')
  })

  it('stops on a short page even when meta total reports more records', async () => {
    const fetchPage = vi.fn().mockResolvedValueOnce({
      data: [{ id: '1' }, { id: '2' }],
      meta: { total: 250 },
    })

    const result = await fetchAllPages<{ id: string }>(fetchPage)

    expect(fetchPage).toHaveBeenCalledTimes(1)
    expect(result).toEqual([{ id: '1' }, { id: '2' }])
  })

  it('stops immediately on an empty page', async () => {
    const fetchPage = vi.fn().mockResolvedValueOnce({
      data: [],
      meta: { total: 50 },
    })

    const result = await fetchAllPages<{ id: string }>(fetchPage)

    expect(fetchPage).toHaveBeenCalledTimes(1)
    expect(result).toEqual([])
  })

  it('respects the maxPages safety limit', async () => {
    const fullPage = Array.from({ length: 100 }, (_, index) => ({
      id: `row-${index}`,
    }))
    const fetchPage = vi.fn().mockResolvedValue({
      data: fullPage,
      meta: { total: 1000 },
    })

    const result = await fetchAllPages(fetchPage, 2)

    expect(fetchPage).toHaveBeenCalledTimes(2)
    expect(fetchPage).toHaveBeenNthCalledWith(1, 1, 100)
    expect(fetchPage).toHaveBeenNthCalledWith(2, 2, 100)
    expect(result).toHaveLength(200)
  })
})
