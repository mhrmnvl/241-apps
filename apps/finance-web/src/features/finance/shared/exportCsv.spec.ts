import { describe, expect, it } from 'vitest'
import { buildCsvContent } from './exportCsv'

describe('buildCsvContent', () => {
  it('prepends UTF-8 BOM, escapes commas/quotes/newlines, and formats empty cells', () => {
    const csv = buildCsvContent(
      ['Kode', 'Nama', 'Nominal'],
      [
        ['INV-1', 'Ahmad, "Zaki"\nKelas VII', 150000],
        ['INV-2', null, undefined],
      ],
    )

    expect(csv.startsWith('\uFEFF')).toBe(true)
    expect(csv.slice(1)).toBe(
      'Kode,Nama,Nominal\r\n' +
        'INV-1,"Ahmad, ""Zaki""\nKelas VII",150000\r\n' +
        'INV-2,,',
    )
  })

  it('neutralizes spreadsheet formula prefixes in string cells without altering negative numbers', () => {
    const csv = buildCsvContent(
      ['Keterangan', 'Nilai'],
      [
        ['=SUM(A1:A2)', -50000],
        ['+cmd', '@note'],
      ],
    )

    expect(csv.slice(1)).toBe(
      "Keterangan,Nilai\r\n'=SUM(A1:A2),-50000\r\n'+cmd,'@note",
    )
  })
})
