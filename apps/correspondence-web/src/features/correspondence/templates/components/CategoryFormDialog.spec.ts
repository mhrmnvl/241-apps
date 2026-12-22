// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import { nextTick } from 'vue'
import CategoryFormDialog from './CategoryFormDialog.vue'

it('keeps its fields side by side on wide screens', async () => {
  const wrapper = mount(CategoryFormDialog, {
    props: { open: true, editing: null },
    attachTo: document.body,
  })
  await nextTick()
  const code = document.querySelector('input[name="code"]')!
  expect(code.closest('[class*="sm:grid-cols-2"]')).not.toBeNull()
  wrapper.unmount()
})
