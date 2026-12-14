export function computeTotalPages(total: number, limit: number): number {
  const safeTotal = Number.isFinite(total) ? Math.max(0, total) : 0
  const safeLimit = Number.isFinite(limit) && limit > 0 ? limit : 1
  return Math.max(1, Math.ceil(safeTotal / safeLimit))
}
