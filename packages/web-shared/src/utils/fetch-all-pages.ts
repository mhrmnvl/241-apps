import { PAGINATION } from '../constants/pagination'
import { warnIfTruncated } from './all-rows'

export async function fetchAllPages<T>(
  fetchPage: (
    page: number,
    limit: number,
  ) => Promise<{ data: T[]; meta: { total: number } }>,
  { maxPages = 50, concurrency = 3 } = {},
): Promise<T[]> {
  const first = await fetchPage(1, PAGINATION.FETCH_PAGE_SIZE)
  const total = first.meta.total
  const lastPage = Math.min(
    Math.ceil(total / PAGINATION.FETCH_PAGE_SIZE),
    maxPages,
  )
  const rows = [...first.data]

  for (let page = 2; page <= lastPage; page += concurrency) {
    const batch = await Promise.all(
      Array.from(
        { length: Math.min(concurrency, lastPage - page + 1) },
        (_, offset) => fetchPage(page + offset, PAGINATION.FETCH_PAGE_SIZE),
      ),
    )
    rows.push(...batch.flatMap((result) => result.data))
  }

  if (total > maxPages * PAGINATION.FETCH_PAGE_SIZE)
    warnIfTruncated(total, rows.length)
  return rows
}
