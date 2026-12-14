import { warnIfTruncated } from '@mts241alikhlash/web-shared/utils/all-rows'

export interface FetchAllPagesOptions {
  pageSize?: number
  maxPages?: number
  concurrency?: number
  context?: string
}

export async function fetchAllPages<T>(
  fetchPage: (
    page: number,
    limit: number,
  ) => Promise<{ data: T[]; meta: { total: number } }>,
  options?: FetchAllPagesOptions,
): Promise<T[]> {
  const pageSize = Math.min(
    Math.max(Math.trunc(options?.pageSize ?? 100), 1),
    100,
  )
  const maxPages = Math.max(Math.trunc(options?.maxPages ?? 50), 1)
  const concurrency = Math.max(Math.trunc(options?.concurrency ?? 3), 1)

  const first = await fetchPage(1, pageSize)
  const total = first.meta?.total ?? first.data.length
  const totalPages = Math.ceil(total / pageSize)
  if (totalPages <= 1) return first.data

  const targetPages = Math.min(totalPages, maxPages)
  const pages: T[][] = [first.data]

  for (let start = 2; start <= targetPages; start += concurrency) {
    const batch: number[] = []
    for (let p = start; p < start + concurrency && p <= targetPages; p += 1) {
      batch.push(p)
    }
    const results = await Promise.all(
      batch.map((page) => fetchPage(page, pageSize)),
    )
    for (const result of results) {
      pages.push(result.data)
    }
  }

  const rows = pages.flat()
  if (total > maxPages * pageSize) {
    warnIfTruncated(total, rows.length)
  }
  return rows
}
