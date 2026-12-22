import { describe, expect, it } from 'vitest'
import { escapeHtml } from './escape-html'

describe('escapeHtml', () => {
  it('escapes every character that can open markup or leave an attribute', () => {
    expect(escapeHtml(`<b title="a">Jum'at & Sabtu</b>`)).toBe(
      '&lt;b title=&quot;a&quot;&gt;Jum&#39;at &amp; Sabtu&lt;/b&gt;',
    )
  })

  it('writes numbers and leaves missing values empty', () => {
    expect(escapeHtml(0)).toBe('0')
    expect(escapeHtml(null)).toBe('')
    expect(escapeHtml(undefined)).toBe('')
  })
})
