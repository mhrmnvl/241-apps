import { beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { fetchAllPages } from './fetch-all-pages'

vi.mock('vue-sonner', () => ({ toast: { warning: vi.fn() } }))

const rowsOf = (count: number) =>
  Array.from({ length: count }, (_, index) => index)

function pagesOf(count: number) {
  const rows = rowsOf(count)
  return vi.fn((page: number, limit: number) =>
    Promise.resolve({
      data: rows.slice((page - 1) * limit, page * limit),
      meta: { total: count },
    }),
  )
}

describe('fetchAllPages', () => {
  beforeEach(() => vi.mocked(toast.warning).mockClear())

  it.each([
    [0, 1],
    [1, 1],
    [100, 1],
    [101, 2],
    [250, 3],
  ])('returns %i rows once in order', async (count, requests) => {
    const fetchPage = pagesOf(count)
    expect(await fetchAllPages(fetchPage)).toEqual(rowsOf(count))
    expect(fetchPage).toHaveBeenCalledTimes(requests)
    expect(fetchPage).toHaveBeenNthCalledWith(1, 1, 100)
    expect(toast.warning).not.toHaveBeenCalled()
  })

  it('stops at 5,000 rows and says how many were loaded', async () => {
    const rows = await fetchAllPages(pagesOf(5300))
    expect(rows).toHaveLength(5000)
    expect(vi.mocked(toast.warning).mock.calls[0]?.[0]).toBe(
      'Daftar terlalu panjang: hanya 5.000 baris pertama yang dimuat.',
    )
  })

  it('names the smaller number when the caller allows fewer pages', async () => {
    const rows = await fetchAllPages(pagesOf(300), { maxPages: 2 })
    expect(rows).toHaveLength(200)
    expect(vi.mocked(toast.warning).mock.calls[0]?.[0]).toContain(
      'hanya 200 baris',
    )
  })

  it('never has more than three requests open', async () => {
    const source = pagesOf(1200)
    let open = 0
    let most = 0
    await fetchAllPages(async (page, limit) => {
      open += 1
      most = Math.max(most, open)
      await new Promise((resolve) => setTimeout(resolve, 1))
      open -= 1
      return source(page, limit)
    })
    expect(most).toBe(3)
  })

  it('rejects when one page fails', async () => {
    const source = pagesOf(250)
    await expect(
      fetchAllPages(async (page, limit) => {
        if (page === 3) throw new Error('gagal')
        return source(page, limit)
      }),
    ).rejects.toThrow('gagal')
  })

  it('ends when the list shrinks while its pages load', async () => {
    const source = pagesOf(250)
    const fetchPage = vi.fn(async (page: number, limit: number) =>
      page === 1
        ? source(page, limit)
        : { data: page === 2 ? [100, 101] : [], meta: { total: 102 } },
    )
    const rows = await fetchAllPages(fetchPage)
    expect(rows).toEqual(rowsOf(102))
    expect(fetchPage).toHaveBeenCalledTimes(3)
    expect(toast.warning).not.toHaveBeenCalled()
  })
})
