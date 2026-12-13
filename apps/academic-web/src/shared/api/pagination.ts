export const MAX_PAGE_LIMIT = 100

export async function fetchAllPages<T>(
  fetchPage: (
    page: number,
    limit: number,
  ) => Promise<{ data: T[]; meta: { total: number } }>,
  maxPages = 50,
): Promise<T[]> {
  const items: T[] = []
  for (let page = 1; page <= maxPages; page += 1) {
    const result = await fetchPage(page, MAX_PAGE_LIMIT)
    items.push(...result.data)
    if (
      result.data.length < MAX_PAGE_LIMIT ||
      items.length >= result.meta.total
    ) {
      break
    }
  }
  return items
}
