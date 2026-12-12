export function computeTotalPages(total: number, limit: number): number {
  return limit > 0 ? Math.max(1, Math.ceil(total / limit)) : 1
}

export function hasNextPage(
  page: number,
  total: number,
  limit: number,
): boolean {
  return page < computeTotalPages(total, limit)
}
