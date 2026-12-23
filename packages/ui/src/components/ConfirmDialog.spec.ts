// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import { nextTick } from 'vue'
import ConfirmDialog from './ConfirmDialog.vue'

const button = (label: string) => {
  const found = [...document.querySelectorAll('button')].find(
    (item) => item.textContent?.trim() === label,
  )
  if (!found) throw new Error(`button ${label} missing`)
  return found
}

async function open(props: Record<string, unknown> = {}) {
  const wrapper = mount(ConfirmDialog, {
    props: {
      open: true,
      title: 'Hapus surat?',
      description: 'Surat dihapus permanen.',
      confirmLabel: 'Hapus',
      ...props,
    },
    attrs: { 'data-testid': 'confirm-delete' },
    attachTo: document.body,
  })
  await nextTick()
  return wrapper
}

describe('ConfirmDialog', () => {
  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('names the dialog by its title and describes the effect', async () => {
    const wrapper = await open()
    const dialog = document.querySelector('[role="alertdialog"]')!
    const label = document.getElementById(
      dialog.getAttribute('aria-labelledby')!,
    )
    expect(label?.textContent?.trim()).toBe('Hapus surat?')
    expect(dialog.textContent).toContain('Surat dihapus permanen.')
    wrapper.unmount()
  })

  it('emits confirm once per click and leaves closing to the caller', async () => {
    const wrapper = await open()
    button('Hapus').click()
    await nextTick()
    expect(wrapper.emitted('confirm')).toHaveLength(1)
    expect(wrapper.emitted('update:open')).toBeUndefined()
    wrapper.unmount()
  })

  it('closes on cancel', async () => {
    const wrapper = await open({ cancelLabel: 'Kembali' })
    button('Kembali').click()
    await nextTick()
    expect(wrapper.emitted('update:open')).toEqual([[false]])
    wrapper.unmount()
  })

  it('locks both buttons and Escape while busy', async () => {
    const wrapper = await open({ busy: true })
    expect(button('Hapus').disabled).toBe(true)
    expect(button('Batal').disabled).toBe(true)
    button('Hapus').click()
    document
      .querySelector('[role="alertdialog"]')!
      .dispatchEvent(
        new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }),
      )
    await nextTick()
    expect(wrapper.emitted('confirm')).toBeUndefined()
    expect(wrapper.emitted('update:open')).toBeUndefined()
    wrapper.unmount()
  })

  it('puts the test id on the confirm button', async () => {
    const wrapper = await open()
    expect(document.querySelector('[data-testid="confirm-delete"]')).toBe(
      button('Hapus'),
    )
    wrapper.unmount()
  })
})
