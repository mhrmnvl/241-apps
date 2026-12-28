// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import ActiveBadge from './ActiveBadge.vue'

it.each([
  { isActive: true, text: 'Aktif', variant: 'success' },
  { isActive: false, text: 'Nonaktif', variant: 'secondary' },
])('says $text in the colour $variant', ({ isActive, text, variant }) => {
  const badge = mount(ActiveBadge, { props: { isActive } })
  expect(badge.text()).toBe(text)
  expect(badge.attributes('data-variant')).toBe(variant)
})
