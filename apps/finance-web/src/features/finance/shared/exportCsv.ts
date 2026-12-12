import { downloadBlobFile } from './format'

export type CsvCellValue = string | number | null | undefined

function escapeCsvCell(value: CsvCellValue): string {
  if (value === null || value === undefined) return ''
  if (typeof value === 'number') {
    return Number.isFinite(value) ? String(value) : ''
  }
  const safe = /^[=+\-@\t\r]/.test(value) ? `'${value}` : value
  if (/[",\r\n]/.test(safe)) {
    return `"${safe.replace(/"/g, '""')}"`
  }
  return safe
}

export function buildCsvContent(
  headers: readonly string[],
  rows: readonly (readonly CsvCellValue[])[],
): string {
  const lines = [
    headers.map(escapeCsvCell).join(','),
    ...rows.map((row) => row.map(escapeCsvCell).join(',')),
  ]
  return `\uFEFF${lines.join('\r\n')}`
}

export function downloadCsvExcel(
  filename: string,
  headers: readonly string[],
  rows: readonly (readonly CsvCellValue[])[],
): void {
  const csv = buildCsvContent(headers, rows)
  const finalName = filename.endsWith('.csv') ? filename : `${filename}.csv`
  downloadBlobFile(
    new Blob([csv], { type: 'text/csv;charset=utf-8;' }),
    finalName,
  )
}
