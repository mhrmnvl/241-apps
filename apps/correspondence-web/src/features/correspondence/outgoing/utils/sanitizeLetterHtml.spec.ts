// @vitest-environment jsdom
import DOMPurify from 'dompurify'
import { describe, expect, it } from 'vitest'
import {
  buildEmployeeTableHtml,
  escapeLetterText,
  sanitizeLetterHtml,
  substituteHtmlPlaceholders,
  substituteTextPlaceholders,
} from './sanitizeLetterHtml'

describe('sanitizeLetterHtml', () => {
  it('strips script tags, event handlers, data/aria attrs, and javascript URIs while preserving letter formatting and tables', () => {
    const dirty =
      '<p data-x="1" aria-label="secret">Halo <strong>Dunia</strong></p><script>alert(1)</script><img src="x" onerror="alert(1)"><a href="javascript:alert(1)">klik</a><p onclick="evil()">Aman</p><table><thead><tr><th colspan="2">No</th><th>Nama</th></tr></thead><tbody><tr><td>1</td><td>Budi</td></tr></tbody></table><ol><li>Satu</li></ol><h2>Judul</h2>'

    const clean = sanitizeLetterHtml(dirty)

    expect(clean).toContain('<p>Halo <strong>Dunia</strong></p>')
    expect(clean).toContain('<h2>Judul</h2>')
    expect(clean).toContain('<table>')
    expect(clean).toContain('<thead>')
    expect(clean).toContain('<tbody>')
    expect(clean).toContain('<tr>')
    expect(clean).toContain('<th colspan="2">No</th>')
    expect(clean).toContain('<td>Budi</td>')
    expect(clean).toContain('<ol><li>Satu</li></ol>')
    expect(clean).not.toContain('<script')
    expect(clean).not.toContain('onerror')
    expect(clean).not.toContain('onclick')
    expect(clean).not.toContain('javascript:')
    expect(clean).not.toContain('<img')
    expect(clean).not.toContain('data-x')
    expect(clean).not.toContain('aria-label')
  })

  it('strips iframe, object, embed, style tag, and inline style attributes', () => {
    const dirty =
      '<style>body{display:none}</style><div style="position:fixed" dir="rtl" lang="ar">Teks</div><iframe src="https://evil.example"></iframe><object data="x"></object><embed src="x">'

    const clean = sanitizeLetterHtml(dirty)

    expect(clean).toContain('<div dir="rtl" lang="ar">Teks</div>')
    expect(clean).not.toContain('<style')
    expect(clean).not.toContain('style=')
    expect(clean).not.toContain('<iframe')
    expect(clean).not.toContain('<object')
    expect(clean).not.toContain('<embed')
  })

  it('escapes plain text and builds employee table HTML matching backend structure without double-escaping table tags', () => {
    expect(escapeLetterText(`A & B <C> "D" 'E'`)).toBe(
      'A &amp; B &lt;C&gt; &quot;D&quot; &#39;E&#39;',
    )

    const tableHtml = buildEmployeeTableHtml([
      {
        name: 'Ustadz <Fulan>',
        position: 'Wakamad & Kurikulum',
        role: 'Ketua Panitia',
      },
      {
        name: "Siti A'isyah",
        position: 'Guru Mapel',
      },
    ])

    expect(tableHtml).toBe(
      '<table><thead><tr><th>No</th><th>Nama</th><th>Jabatan</th><th>Tugas</th></tr></thead><tbody><tr><td>1</td><td>Ustadz &lt;Fulan&gt;</td><td>Wakamad &amp; Kurikulum</td><td>Ketua Panitia</td></tr><tr><td>2</td><td>Siti A&#39;isyah</td><td>Guru Mapel</td><td>-</td></tr></tbody></table>',
    )
    expect(buildEmployeeTableHtml([])).toBe('')

    const substituted = substituteHtmlPlaceholders(
      '<p>Kepada {{nama_pegawai}}</p><p>{{tabel_pegawai}}</p>',
      { nama_pegawai: 'Ahmad & <Rekan>' },
      { tabel_pegawai: tableHtml },
    )

    expect(substituted).toContain('<p>Kepada Ahmad &amp; &lt;Rekan&gt;</p>')
    expect(substituted).toContain('<table><thead><tr><th>No</th>')
    expect(substituted).not.toContain('&lt;table&gt;')
    expect(substituted).not.toContain('<p><table>')
  })

  it('substitutes plain text placeholders without HTML-encoding decree text', () => {
    expect(
      substituteTextPlaceholders(
        'PANITIA {{nama_sekolah}} ({{tahun_ajaran}})',
        {
          nama_sekolah: 'MTs & MA 241',
          tahun_ajaran: '2026/2027',
        },
      ),
    ).toBe('PANITIA MTs & MA 241 (2026/2027)')
  })

  it('preserves $ sequences inside html placeholder replacements literally', () => {
    const htmlWithDollar =
      "<table><tbody><tr><td>Ustadz $&amp; $$ $1 $` $'</td></tr></tbody></table>"

    expect(
      substituteHtmlPlaceholders(
        '<p>{{tabel_pegawai}}</p><p>Rincian: {{inline_html}}</p>',
        {},
        {
          tabel_pegawai: htmlWithDollar,
          inline_html: '<span>Biaya $$100 $&amp;</span>',
        },
      ),
    ).toBe(`${htmlWithDollar}<p>Rincian: <span>Biaya $$100 $&amp;</span></p>`)
  })

  it('fails closed to escaped text when DOMPurify.isSupported is false', () => {
    const originalDescriptor = Object.getOwnPropertyDescriptor(
      DOMPurify,
      'isSupported',
    )
    Object.defineProperty(DOMPurify, 'isSupported', {
      configurable: true,
      value: false,
    })

    try {
      expect(sanitizeLetterHtml('<p>Halo</p><script>alert(1)</script>')).toBe(
        '&lt;p&gt;Halo&lt;/p&gt;&lt;script&gt;alert(1)&lt;/script&gt;',
      )
    } finally {
      if (originalDescriptor) {
        Object.defineProperty(DOMPurify, 'isSupported', originalDescriptor)
      }
    }
  })
})
