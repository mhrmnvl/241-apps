// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it } from 'vitest'
import { nextTick } from 'vue'
import FormDialog from './FormDialog.vue'

async function open(props: Record<string, unknown> = {}) {
  const wrapper = mount(FormDialog, {
    props: {
      open: true,
      title: 'Tambah kategori',
      submitLabel: 'Simpan',
      submittingLabel: 'Menyimpan...',
      ...props,
    },
    attrs: { 'data-testid': 'category-dialog' },
    slots: { default: '<input id="name">' },
    attachTo: document.body,
  })
  await nextTick()
  return wrapper
}

const dialog = () => document.querySelector('[role="dialog"]')!
const submit = () =>
  dialog().querySelector<HTMLButtonElement>('button[type="submit"]')!
const escape = () =>
  dialog().dispatchEvent(
    new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }),
  )

describe('FormDialog', () => {
  afterEach(() => {
    document.body.innerHTML = ''
  })

  it('names the dialog by its title and keeps the test id', async () => {
    const wrapper = await open()
    const label = document.getElementById(
      dialog().getAttribute('aria-labelledby')!,
    )
    expect(label?.textContent?.trim()).toBe('Tambah kategori')
    expect(dialog().getAttribute('data-testid')).toBe('category-dialog')
    wrapper.unmount()
  })

  it('submits from the form, so Enter in a field works', async () => {
    const wrapper = await open({ submitTestId: 'save-category' })
    expect(submit().form).toBe(dialog().querySelector('#name')!.closest('form'))
    expect(submit().getAttribute('data-testid')).toBe('save-category')
    submit().form!.requestSubmit()
    await nextTick()
    expect(wrapper.emitted('submit')).toHaveLength(1)
    wrapper.unmount()
  })

  it('locks the form and cannot be closed while submitting', async () => {
    const wrapper = await open({ submitting: true })
    expect(submit().disabled).toBe(true)
    expect(submit().textContent?.trim()).toBe('Menyimpan...')
    submit().form!.requestSubmit()
    escape()
    for (const item of dialog().querySelectorAll('button')) item.click()
    await nextTick()
    expect(wrapper.emitted('submit')).toBeUndefined()
    expect(wrapper.emitted('update:open')).toBeUndefined()
    wrapper.unmount()
  })

  it('can still be closed when only submitting is not allowed', async () => {
    const wrapper = await open({ submitDisabled: true })
    expect(submit().disabled).toBe(true)
    submit().form!.requestSubmit()
    ;[...dialog().querySelectorAll('button')]
      .find((item) => item.textContent?.trim() === 'Batal')!
      .click()
    await nextTick()
    expect(wrapper.emitted('submit')).toBeUndefined()
    expect(wrapper.emitted('update:open')).toEqual([[false]])
    wrapper.unmount()
  })

  it('sets fields side by side on wide screens only when asked', async () => {
    const body = () => dialog().querySelector('#name')!.parentElement!
    const stacked = await open()
    expect(body().classList.contains('sm:grid-cols-2')).toBe(false)
    stacked.unmount()
    const wide = await open({ twoColumns: true, errorMessage: 'Gagal.' })
    expect(body().classList.contains('sm:grid-cols-2')).toBe(true)
    expect(
      dialog()
        .querySelector('[role="alert"]')!
        .classList.contains('sm:col-span-2'),
    ).toBe(true)
    wide.unmount()
  })

  it('announces a failure', async () => {
    const wrapper = await open({ errorMessage: 'Nama sudah dipakai.' })
    expect(dialog().querySelector('[role="alert"]')?.textContent).toContain(
      'Nama sudah dipakai.',
    )
    wrapper.unmount()
  })

  it('closes on cancel', async () => {
    const wrapper = await open()
    ;[...dialog().querySelectorAll('button')]
      .find((item) => item.textContent?.trim() === 'Batal')!
      .click()
    await nextTick()
    expect(wrapper.emitted('update:open')).toEqual([[false]])
    wrapper.unmount()
  })
})
