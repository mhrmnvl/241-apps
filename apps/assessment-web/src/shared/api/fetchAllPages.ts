import { warnIfTruncated } from '@mts241alikhlash/web-shared/utils/all-rows'

export interface FetchAllPagesOptions {
  pageSize?: number
  maxPages?: number
  concurrency?: number
}

const MAX_RUST_PAGE_SIZE = 100
const DEFAULT_MAX_PAGES = 50
const DEFAULT_CONCURRENCY = 4

export async function fetchAllPages<T>(
  fetchPage: (
    page: number,
    limit: number,
  ) => Promise<{ data: T[]; meta: { total: number } }>,
  options?: FetchAllPagesOptions,
): Promise<T[]> {
  const pageSize = Math.min(
    Math.max(1, options?.pageSize ?? MAX_RUST_PAGE_SIZE),
    MAX_RUST_PAGE_SIZE,
  )
  const maxPages = Math.max(1, options?.maxPages ?? DEFAULT_MAX_PAGES)
  const concurrency = Math.max(1, options?.concurrency ?? DEFAULT_CONCURRENCY)

  const first = await fetchPage(1, pageSize)
  const total = first.meta.total
  const pages: T[][] = [first.data]

  if (first.data.length === 0 || first.data.length >= total) {
    return first.data
  }

  const totalPages = Math.min(Math.ceil(total / pageSize), maxPages)
  const remaining: number[] = []
  for (let page = 2; page <= totalPages; page += 1) {
    remaining.push(page)
  }

  for (let index = 0; index < remaining.length; index += concurrency) {
    const batch = remaining.slice(index, index + concurrency)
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
