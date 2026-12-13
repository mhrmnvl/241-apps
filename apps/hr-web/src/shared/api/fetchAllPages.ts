import { warnIfTruncated } from '@mts241alikhlash/web-shared/utils/all-rows'

const PAGE_LIMIT = 100
const DEFAULT_MAX_PAGES = 10

export interface PagedSlice<T> {
  data: T[]
  meta: {
    total: number
  }
}

export async function fetchAllPages<T>(
  fetchPage: (page: number, limit: number) => Promise<PagedSlice<T>>,
  maxPages = DEFAULT_MAX_PAGES,
): Promise<T[]> {
  const rows: T[] = []
  let total = 0

  for (let page = 1; page <= maxPages; page += 1) {
    const slice = await fetchPage(page, PAGE_LIMIT)
    total = slice.meta.total
    rows.push(...slice.data)
    if (slice.data.length < PAGE_LIMIT || rows.length >= total) {
      break
    }
  }

  warnIfTruncated(total, rows.length)
  return rows
}
