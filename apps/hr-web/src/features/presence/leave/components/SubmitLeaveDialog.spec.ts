// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { expect, it } from 'vitest'
import { nextTick } from 'vue'
import SubmitLeaveDialog from './SubmitLeaveDialog.vue'

it('lets an employee without access to the leave types close the dialog', async () => {
  const wrapper = mount(SubmitLeaveDialog, {
    props: {
      open: true,
      employeeTypes: [],
      typesForbidden: true,
      isSaving: false,
    },
    attachTo: document.body,
  })
  await nextTick()
  const button = (label: string) =>
    [...document.querySelectorAll<HTMLButtonElement>('button')].find(
      (item) => item.textContent?.trim() === label,
    )!
  expect(button('Kirim').disabled).toBe(true)
  button('Batal').click()
  await nextTick()
  expect(wrapper.emitted('update:open')).toEqual([[false]])
  wrapper.unmount()
})
