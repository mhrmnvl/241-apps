export interface CsvTokenRow {
  rowNumber: number
  cells: string[]
}

export function detectDelimiter(headerLine: string): ',' | ';' {
  let commas = 0
  let semicolons = 0
  let inQuotes = false
  for (const ch of headerLine) {
    if (ch === '"') inQuotes = !inQuotes
    else if (!inQuotes && ch === ',') commas += 1
    else if (!inQuotes && ch === ';') semicolons += 1
  }
  return semicolons > commas ? ';' : ','
}

export function tokenizeCsvWithRows(
  text: string,
  delimiter: ',' | ';',
): CsvTokenRow[] {
  const rows: CsvTokenRow[] = []
  let row: string[] = []
  let field = ''
  let inQuotes = false
  let currentLine = 1
  let rowStartLine = 1
  let i = 0

  while (i < text.length) {
    const ch = text[i]
    if (inQuotes) {
      if (ch === '"') {
        if (text[i + 1] === '"') {
          field += '"'
          i += 2
          continue
        }
        inQuotes = false
        i += 1
        continue
      }
      if (ch === '\n') currentLine += 1
      field += ch
      i += 1
      continue
    }

    if (ch === '"') {
      inQuotes = true
      i += 1
      continue
    }
    if (ch === delimiter) {
      row.push(field)
      field = ''
      i += 1
      continue
    }
    if (ch === '\n') {
      row.push(field)
      rows.push({ rowNumber: rowStartLine, cells: row })
      row = []
      field = ''
      currentLine += 1
      rowStartLine = currentLine
      i += 1
      continue
    }
    field += ch
    i += 1
  }

  if (field.length > 0 || row.length > 0) {
    row.push(field)
    rows.push({ rowNumber: rowStartLine, cells: row })
  }
  return rows
}
