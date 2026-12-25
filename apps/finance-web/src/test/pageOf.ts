export function pageOf<T>(rows: T[], page = 1, limit = 100) {
  const start = (page - 1) * limit
  return {
    data: rows.slice(start, start + limit),
    meta: { total: rows.length, page, limit },
  }
}
