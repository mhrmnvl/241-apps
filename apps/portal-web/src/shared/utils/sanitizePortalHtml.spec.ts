// @vitest-environment jsdom
import DOMPurify from 'dompurify'
import { describe, expect, it } from 'vitest'
import { sanitizePortalHtml } from './sanitizePortalHtml'

describe('sanitizePortalHtml', () => {
  it('preserves allowed editorial tags, tables with colspan/rowspan, and single-slash media/internal URLs', () => {
    const input =
      '<h2>Judul</h2><h3>Sub</h3><h4>Bagian</h4><p>Teks <strong>tebal</strong> <b>b</b> <em>miring</em> <i>i</i> <u>u</u> <s>s</s><br></p><hr><ul><li>Satu</li></ul><ol><li>Dua</li></ol><blockquote>Kutipan</blockquote><figure><img src="/portal/public/media/123e4567-e89b-12d3-a456-426614174000" alt="Kegiatan" title="Foto" width="800" height="450"><figcaption>Keterangan</figcaption></figure><a href="/news/juara-1" title="Berita" target="_blank">Baca</a><a href="https://example.org/doc">Eksternal</a><a href="mailto:info@mts241alikhlash.sch.id">Email</a><table><thead><tr><th colspan="2">Jadwal</th><th rowspan="2">Ruang</th></tr></thead><tbody><tr><td colspan="2">Matematika</td><td rowspan="1">7A</td></tr></tbody></table>'

    const clean = sanitizePortalHtml(input)

    expect(clean).toContain('<h2>Judul</h2>')
    expect(clean).toContain('<h3>Sub</h3>')
    expect(clean).toContain('<h4>Bagian</h4>')
    expect(clean).toContain('<figure>')
    expect(clean).toContain(
      'src="/portal/public/media/123e4567-e89b-12d3-a456-426614174000"',
    )
    expect(clean).toContain('alt="Kegiatan"')
    expect(clean).toContain('<figcaption>Keterangan</figcaption>')
    expect(clean).toContain('<table>')
    expect(clean).toContain('<thead>')
    expect(clean).toContain('<tbody>')
    expect(clean).toContain('<th colspan="2">Jadwal</th>')
    expect(clean).toContain('<th rowspan="2">Ruang</th>')
    expect(clean).toContain('<td colspan="2">Matematika</td>')
    expect(clean).toContain('<td rowspan="1">7A</td>')
    expect(clean).toContain('href="/news/juara-1"')
    expect(clean).toContain('href="https://example.org/doc"')
    expect(clean).toContain('href="mailto:info@mts241alikhlash.sch.id"')
  })

  it('enforces rel="noopener noreferrer" on every anchor element', () => {
    const input =
      '<a href="https://example.org">Biasa</a><a href="/news/a" rel="nofollow">Internal</a><a href="https://example.org/x" target="_blank">Tab Baru</a>'

    const clean = sanitizePortalHtml(input)
    const doc = new DOMParser().parseFromString(clean, 'text/html')
    const anchors = Array.from(doc.querySelectorAll('a'))

    expect(anchors).toHaveLength(3)
    for (const anchor of anchors) {
      expect(anchor.getAttribute('rel')).toBe('noopener noreferrer')
    }
  })

  it('strips scripts, iframes, forms, styles, event handlers, data/aria attrs, and disallowed per-tag attrs', () => {
    const dirty =
      '<script>alert(1)</script><style>body{display:none}</style><iframe src="https://evil.example"></iframe><object data="x"></object><embed src="x"><form><input value="x"><textarea>t</textarea><option>o</option></form><noscript>n</noscript><p style="color:red" class="x" onclick="evil()" data-k="1" aria-label="a" colspan="2">Aman</p><img src="/portal/public/media/1" onerror="evil()" href="https://evil.example"><a href="https://example.org" src="/x">Link</a>'

    const clean = sanitizePortalHtml(dirty)

    expect(clean).toContain('<p>Aman</p>')
    expect(clean).not.toContain('<script')
    expect(clean).not.toContain('alert(1)')
    expect(clean).not.toContain('<style')
    expect(clean).not.toContain('<iframe')
    expect(clean).not.toContain('<object')
    expect(clean).not.toContain('<embed')
    expect(clean).not.toContain('<form')
    expect(clean).not.toContain('<input')
    expect(clean).not.toContain('<textarea')
    expect(clean).not.toContain('<option')
    expect(clean).not.toContain('<noscript')
    expect(clean).not.toContain('onclick')
    expect(clean).not.toContain('onerror')
    expect(clean).not.toContain('style=')
    expect(clean).not.toContain('data-k')
    expect(clean).not.toContain('aria-label')

    const doc = new DOMParser().parseFromString(clean, 'text/html')
    expect(doc.querySelector('p')?.getAttribute('colspan')).toBeNull()
    expect(doc.querySelector('img')?.getAttribute('href')).toBeNull()
    expect(doc.querySelector('a')?.getAttribute('src')).toBeNull()
  })

  it('rejects javascript:, data:, vbscript:, protocol-relative //, backslashes, and control characters in URLs', () => {
    const dirty = [
      '<a href="javascript:alert(1)">js</a>',
      '<a href="data:text/html,<script>alert(1)</script>">data</a>',
      '<a href="vbscript:msgbox(1)">vbs</a>',
      '<a href="//evil.com/phish">proto-rel</a>',
      '<a href="/\\evil.com">backslash</a>',
      '<a href="/portal/\u0007bell">ctrl</a>',
      '<a href="/portal/\tbad">tab</a>',
      '<a href="relative/path">bare-rel</a>',
      '<img src="//evil.com/x.png" alt="bad">',
      '<img src="data:image/svg+xml,<svg/>" alt="svg">',
      '<img src="/bad\\path.png" alt="bs">',
    ].join('')

    const clean = sanitizePortalHtml(dirty)
    const doc = new DOMParser().parseFromString(clean, 'text/html')

    for (const anchor of Array.from(doc.querySelectorAll('a'))) {
      expect(anchor.getAttribute('href')).toBeNull()
    }
    for (const img of Array.from(doc.querySelectorAll('img'))) {
      expect(img.getAttribute('src')).toBeNull()
    }
  })

  it('fails closed to HTML-escaped text when DOMPurify.isSupported is false', () => {
    const originalDescriptor = Object.getOwnPropertyDescriptor(
      DOMPurify,
      'isSupported',
    )
    Object.defineProperty(DOMPurify, 'isSupported', {
      configurable: true,
      value: false,
    })

    try {
      expect(sanitizePortalHtml('<p>Halo</p><script>alert(1)</script>')).toBe(
        '&lt;p&gt;Halo&lt;/p&gt;&lt;script&gt;alert(1)&lt;/script&gt;',
      )
    } finally {
      if (originalDescriptor) {
        Object.defineProperty(DOMPurify, 'isSupported', originalDescriptor)
      }
    }
  })

  it('returns empty string for empty input', () => {
    expect(sanitizePortalHtml('')).toBe('')
  })
})
