// @vitest-environment jsdom
import { readFileSync } from 'node:fs'
import path from 'node:path'
import { mount } from '@vue/test-utils'
import { describe, expect, it } from 'vitest'
import SafePortalHtml from './SafePortalHtml.vue'

describe('SafePortalHtml', () => {
  it('renders sanitized portal HTML with tables, relative media, and safe links while stripping scripts', () => {
    const wrapper = mount(SafePortalHtml, {
      props: {
        html: '<p>Halo</p><script>alert(1)</script><a href="/news/test">Baca</a><img src="/portal/public/media/1" alt="Foto"><table><tbody><tr><td colspan="2">Sel</td></tr></tbody></table>',
      },
    })

    expect(wrapper.html()).toContain('<p>Halo</p>')
    expect(wrapper.html()).not.toContain('<script')
    expect(wrapper.find('a').attributes('rel')).toBe('noopener noreferrer')
    expect(wrapper.find('img').attributes('src')).toBe('/portal/public/media/1')
    expect(wrapper.find('td').attributes('colspan')).toBe('2')
  })

  it('wraps v-html with block eslint-disable/enable vue/no-v-html directives', () => {
    const source = readFileSync(
      path.resolve(import.meta.dirname, 'SafePortalHtml.vue'),
      'utf8',
    )

    expect(source).not.toContain('eslint-disable-next-line')
    expect(source).toContain('<!-- eslint-disable vue/no-v-html')
    expect(source).toContain('<!-- eslint-enable vue/no-v-html -->')
  })
})
