// @vitest-environment happy-dom
import { afterEach, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import ConfirmButton from './ConfirmButton.vue'

const dialog = () => document.body.querySelector('[role="alertdialog"]')

async function answer(label: string) {
  const found = [
    ...document.body.querySelectorAll<HTMLElement>(
      '[role="alertdialog"] button',
    ),
  ].find((item) => item.textContent?.trim() === label)
  if (!found) throw new Error(`answer ${label} missing`)
  found.click()
  await flushPromises()
}

function mountButton(attrs: Record<string, unknown> = {}) {
  const confirm = vi.fn()
  const wrapper = mount(ConfirmButton, {
    props: {
      title: 'Tutup Desember 2026?',
      description: 'Bulan ini terkunci.',
      confirmLabel: 'Tutup Periode',
      onConfirm: confirm,
    },
    attrs,
    slots: { default: 'Tutup Periode' },
    attachTo: document.body,
  })
  return { wrapper, confirm }
}

afterEach(() => {
  document.body.innerHTML = ''
})

it('runs only after the answer, and once', async () => {
  const { wrapper, confirm } = mountButton()

  await wrapper.get('button').trigger('click')
  expect(dialog()?.textContent).toContain('Tutup Desember 2026?')
  expect(dialog()?.textContent).toContain('Bulan ini terkunci.')
  expect(confirm).not.toHaveBeenCalled()

  await answer('Batal')
  expect(dialog()).toBeNull()
  expect(confirm).not.toHaveBeenCalled()

  await wrapper.get('button').trigger('click')
  await answer('Tutup Periode')
  expect(confirm).toHaveBeenCalledTimes(1)
  expect(dialog()).toBeNull()
  wrapper.unmount()
})

it('passes the looks and the lock on to the button', async () => {
  const { wrapper } = mountButton({ disabled: true, 'data-testid': 'close' })
  const button = wrapper.get('button')

  expect(button.attributes('data-testid')).toBe('close')
  expect(button.attributes('disabled')).toBeDefined()
  await button.trigger('click')
  expect(dialog()).toBeNull()
  wrapper.unmount()
})
