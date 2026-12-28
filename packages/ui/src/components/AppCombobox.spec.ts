// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import AppCombobox from './AppCombobox.vue'

it('gives its name and id to the button a person uses', () => {
  const wrapper = mount(AppCombobox, {
    props: { options: [] },
    attrs: { 'aria-label': 'Provinsi', id: 'province' },
  })
  const field = wrapper.get('[role="combobox"]')
  expect(field.attributes('aria-label')).toBe('Provinsi')
  expect(field.attributes('id')).toBe('province')
})
