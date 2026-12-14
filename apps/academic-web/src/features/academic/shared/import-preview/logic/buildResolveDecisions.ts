import type { ImportPreviewRow, ImportResolveDecision } from '../types'

export function buildResolveDecisions<TData extends object>(
  rows: ImportPreviewRow<TData>[],
  actions: Record<number, 'update' | 'skip'>,
): ImportResolveDecision<TData>[] {
  const decisions: ImportResolveDecision<TData>[] = []
  for (const row of rows) {
    if ((row.status !== 'CONFLICT' && row.status !== 'SUCCESS') || !row.data) {
      continue
    }
    decisions.push({
      existingId: row.existingId ?? undefined,
      action:
        row.status === 'SUCCESS' ? 'update' : (actions[row.row] ?? 'skip'),
      data: row.data,
    })
  }
  return decisions
}
