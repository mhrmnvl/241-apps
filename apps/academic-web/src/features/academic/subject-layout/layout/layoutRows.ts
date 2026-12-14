import type { components } from '@mts241alikhlash/academic-api'

export type LayoutEntry = components['schemas']['SubjectLayoutEntryDto']

export interface LayoutRow {
  subjectId: string
  name: string
  parentLabel: string
  sortOrder: number
}

export function buildLayoutRows(
  subjects: { id: string; name: string }[],
  entries: LayoutEntry[],
): LayoutRow[] {
  const placed = new Map(entries.map((entry) => [entry.subjectId, entry]))
  const rows: LayoutRow[] = subjects.map((subject) => {
    const entry = placed.get(subject.id)
    return {
      subjectId: subject.id,
      name: subject.name,
      parentLabel: entry?.parentLabel ?? '',
      sortOrder: entry?.sortOrder ?? Number.MAX_SAFE_INTEGER,
    }
  })
  return rows
    .sort(
      (a, b) => a.sortOrder - b.sortOrder || a.name.localeCompare(b.name, 'id'),
    )
    .map((row, index) => ({ ...row, sortOrder: index + 1 }))
}

export function moveRow(
  rows: LayoutRow[],
  index: number,
  direction: -1 | 1,
): LayoutRow[] {
  const target = index + direction
  if (target < 0 || target >= rows.length) return rows
  const next = [...rows]
  const current = next[index]
  const swapped = next[target]
  if (!current || !swapped) return rows
  next[index] = swapped
  next[target] = current
  return next.map((row, position) => ({ ...row, sortOrder: position + 1 }))
}

export function toLayoutPayload(rows: LayoutRow[]): LayoutEntry[] {
  return rows.map((row) => ({
    subjectId: row.subjectId,
    parentLabel: row.parentLabel.trim() === '' ? null : row.parentLabel.trim(),
    sortOrder: row.sortOrder,
  }))
}
