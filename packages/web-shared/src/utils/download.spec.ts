// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { csvContent, downloadBlob, downloadCsv } from './download'

describe('downloads', () => {
  const clicked: { href: string; name: string; attached: boolean }[] = []

  beforeEach(() => {
    vi.useFakeTimers()
    clicked.length = 0
    vi.spyOn(URL, 'createObjectURL').mockReturnValue('blob:file')
    vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => undefined)
    vi.spyOn(HTMLAnchorElement.prototype, 'click').mockImplementation(function (
      this: HTMLAnchorElement,
    ) {
      clicked.push({
        href: this.href,
        name: this.download,
        attached: this.isConnected,
      })
    })
  })

  afterEach(() => {
    vi.useRealTimers()
    vi.restoreAllMocks()
  })

  it('saves the file under its name and frees the object URL afterwards', () => {
    downloadBlob(new Blob(['x']), 'laporan.xlsx')

    expect(clicked).toEqual([
      { href: 'blob:file', name: 'laporan.xlsx', attached: true },
    ])
    expect(document.querySelector('a')).toBeNull()
    expect(URL.revokeObjectURL).not.toHaveBeenCalled()
    vi.runAllTimers()
    expect(URL.revokeObjectURL).toHaveBeenCalledWith('blob:file')
  })

  it('adds the csv extension once', () => {
    downloadCsv('rekap', ['A'], [])
    downloadCsv('rekap.csv', ['A'], [])
    expect(clicked.map((item) => item.name)).toEqual(['rekap.csv', 'rekap.csv'])
  })
})

describe('csvContent', () => {
  it('starts with a byte order mark and quotes only what needs it', () => {
    expect(
      csvContent(
        ['Nama', 'Nilai'],
        [
          ['Ali, "A"', 90],
          [null, -5],
        ],
      ),
    ).toBe('\uFEFFNama,Nilai\r\n"Ali, ""A""",90\r\n,-5')
  })

  it.each(['=1+1', '+62', '-1', '@x', '\tx'])(
    'keeps the text %s from running as a formula',
    (text) => {
      expect(csvContent(['A'], [[text]])).toBe(`\uFEFFA\r\n'${text}`)
    },
  )
})
