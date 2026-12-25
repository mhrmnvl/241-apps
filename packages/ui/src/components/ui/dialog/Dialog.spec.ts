// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { afterEach, expect, it } from 'vitest'
import { defineComponent, nextTick, ref } from 'vue'
import { Dialog, DialogContent, DialogDescription, DialogTitle } from '.'

const Host = defineComponent({
  components: {
    DialogRoot: Dialog,
    DialogContent,
    DialogDescription,
    DialogTitle,
  },
  props: { busy: Boolean },
  setup: () => ({ open: ref(true) }),
  template: `
    <DialogRoot v-model:open="open" :busy="busy">
      <DialogContent>
        <DialogTitle>Terima transfer</DialogTitle>
        <DialogDescription>Kuitansi diterbitkan.</DialogDescription>
      </DialogContent>
    </DialogRoot>
  `,
})

const dialog = () => document.body.querySelector<HTMLElement>('[role="dialog"]')

async function closeEveryWay() {
  dialog()!.dispatchEvent(
    new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }),
  )
  dialog()?.querySelector<HTMLElement>('[data-slot="dialog-close"]')?.click()
  await nextTick()
}

afterEach(() => {
  document.body.innerHTML = ''
})

it('stays open while busy, by Escape and by the close button', async () => {
  const wrapper = mount(Host, {
    attachTo: document.body,
    props: { busy: true },
  })
  await nextTick()
  await closeEveryWay()
  expect(wrapper.vm.open).toBe(true)

  await wrapper.setProps({ busy: false })
  await closeEveryWay()
  expect(wrapper.vm.open).toBe(false)
  wrapper.unmount()
})
