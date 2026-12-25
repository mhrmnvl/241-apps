// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { expect, it, vi } from 'vitest'
import IssueCredentialDialog from './IssueCredentialDialog.vue'

vi.mock('@/features/lookup/composables/useLookups', () => ({
  useEmployeeLookup: () => ({
    data: { value: [] },
    isPending: { value: false },
  }),
  useStudentLookup: () => ({
    data: { value: [] },
    isPending: { value: false },
  }),
}))

it('stays open while the card is issued, because its code is shown once', async () => {
  const wrapper = mount(IssueCredentialDialog, {
    attachTo: document.body,
    props: { open: true, isSaving: true, lastIssued: null },
  })
  await flushPromises()
  const dialog = document.body.querySelector<HTMLElement>('[role="dialog"]')!
  const escape = () =>
    dialog.dispatchEvent(
      new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }),
    )

  escape()
  await flushPromises()
  expect(wrapper.emitted('update:open')).toBeUndefined()

  await wrapper.setProps({ isSaving: false })
  escape()
  await flushPromises()
  expect(wrapper.emitted('update:open')).toEqual([[false]])
  wrapper.unmount()
})
