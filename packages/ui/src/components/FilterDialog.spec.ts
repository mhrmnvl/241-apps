// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import { nextTick } from 'vue'
import FilterDialog from './FilterDialog.vue'

describe('FilterDialog', () => {
  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('shows the fields, resets them and closes', async () => {
    const wrapper = mount(FilterDialog, {
      props: { open: true, title: 'Filter surat', description: 'Pilih.' },
      slots: { default: '<input id="status">' },
      attachTo: document.body,
    })
    await nextTick()

    const dialog = document.querySelector('[role="dialog"]')!
    const label = document.getElementById(
      dialog.getAttribute('aria-labelledby')!,
    )
    expect(label?.textContent?.trim()).toBe('Filter surat')
    expect(dialog.querySelector('#status')).not.toBeNull()

    const press = async (text: string) => {
      ;[...dialog.querySelectorAll('button')]
        .find((item) => item.textContent?.trim() === text)!
        .click()
      await nextTick()
    }
    await press('Atur Ulang')
    expect(wrapper.emitted('reset')).toHaveLength(1)
    expect(wrapper.emitted('update:open')).toBeUndefined()
    await press('Tutup')
    expect(wrapper.emitted('update:open')).toEqual([[false]])
    wrapper.unmount()
  })
})
