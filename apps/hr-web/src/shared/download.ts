const FORMULA_PREFIX = /^[=+\-@\t\r]/

function escapeCsvCell(value: string | number | null | undefined): string {
  if (value === null || value === undefined) return ''
  let text = String(value)
  if (FORMULA_PREFIX.test(text)) {
    text = `'${text}`
  }
  if (/[",\r\n]/.test(text)) {
    return `"${text.replace(/"/g, '""')}"`
  }
  return text
}

export function serializeCsv(
  rows: readonly Record<string, string | number | null | undefined>[],
): string {
  const first = rows[0]
  if (!first) return '\uFEFF'
  const headers = Object.keys(first)
  const headerLine = headers.map((h) => escapeCsvCell(h)).join(',')
  const dataLines = rows.map((row) =>
    headers.map((h) => escapeCsvCell(row[h])).join(','),
  )
  return `\uFEFF${[headerLine, ...dataLines].join('\n')}`
}

export function downloadBlob(blob: Blob, filename: string): void {
  const url = window.URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.setAttribute('download', filename)
  document.body.appendChild(link)
  link.click()
  link.remove()
  window.URL.revokeObjectURL(url)
}

export function downloadCsv(
  rows: readonly Record<string, string | number | null | undefined>[],
  filename: string,
): void {
  const csv = serializeCsv(rows)
  const blob = new Blob([csv], { type: 'text/csv;charset=utf-8' })
  downloadBlob(blob, filename)
}
