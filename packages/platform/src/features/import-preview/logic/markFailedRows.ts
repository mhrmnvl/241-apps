import type { Refusal } from '@mts241alikhlash/web-shared/utils/error-sentences'
import type { ImportPreviewRow, ImportResolveDecision } from '../types'

export function markFailedRows<TData extends object>(
  rows: ImportPreviewRow<TData>[],
  decisions: ImportResolveDecision<TData>[],
  errors: { index: number; error: Refusal }[],
): ImportPreviewRow<TData>[] {
  const refusalByData = new Map<TData, Refusal>()
  for (const { index, error } of errors) {
    const data = decisions[index]?.data
    if (data !== undefined) refusalByData.set(data, error)
  }
  if (refusalByData.size === 0) return rows

  return rows.map((row) => {
    const refusal = row.data ? refusalByData.get(row.data) : undefined
    return refusal === undefined
      ? row
      : { ...row, status: 'FAILED' as const, issues: [refusal] }
  })
}
