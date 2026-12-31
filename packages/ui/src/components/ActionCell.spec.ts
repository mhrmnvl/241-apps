// @vitest-environment happy-dom
import { afterEach, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { TooltipProvider } from '@mts241alikhlash/ui/tooltip'
import { defineComponent, h } from 'vue'
import ActionCell from './ActionCell.vue'

const mounted: ReturnType<typeof mount>[] = []

function mountCell(props: Record<string, unknown> = {}) {
  const wrapper = mount(
    defineComponent({
      render: () => h(TooltipProvider, null, () => h(ActionCell, props)),
    }),
    { attachTo: document.body },
  )
  mounted.push(wrapper)
  return wrapper
}

async function openMenu(wrapper: ReturnType<typeof mountCell>) {
  const trigger = wrapper.get('button')
  await trigger.trigger('keydown', { key: 'Enter' })
  await flushPromises()
}

function menuItems() {
  return [...document.body.querySelectorAll('[role="menuitem"]')].map((item) =>
    item.textContent?.trim(),
  )
}

afterEach(() => {
  while (mounted.length) mounted.pop()?.unmount()
  document.body.innerHTML = ''
})

it('lists the extra items before edit and delete', async () => {
  const wrapper = mountCell({
    items: [
      { label: 'Terbitkan', onClick: vi.fn() },
      { label: 'Sematkan', onClick: vi.fn() },
    ],
  })

  await openMenu(wrapper)

  expect(menuItems()).toEqual(['Terbitkan', 'Sematkan', 'Ubah', 'Hapus'])
})

it('runs the click handler of the chosen item', async () => {
  const publish = vi.fn()
  const wrapper = mountCell({
    items: [{ label: 'Terbitkan', onClick: publish }],
    hideDelete: true,
  })
  await openMenu(wrapper)

  const item = [...document.body.querySelectorAll('[role="menuitem"]')].find(
    (node) => node.textContent?.includes('Terbitkan'),
  ) as HTMLElement
  item.click()

  expect(publish).toHaveBeenCalledTimes(1)
})

it('marks a destructive item in red', async () => {
  const wrapper = mountCell({
    items: [{ label: 'Cabut', destructive: true, onClick: vi.fn() }],
    hideEdit: true,
    hideDelete: true,
  })
  await openMenu(wrapper)

  const item = document.body.querySelector('[role="menuitem"]')!
  expect(item.className).toContain('text-destructive')
})

it('keeps working without any extra items', async () => {
  const wrapper = mountCell()

  await openMenu(wrapper)

  expect(menuItems()).toEqual(['Ubah', 'Hapus'])
})

it('locks background interaction while open and releases it cleanly after closing or deleting', async () => {
  const wrapper = mountCell({ hideEdit: true })

  await openMenu(wrapper)
  expect(document.body.style.pointerEvents).toBe('none')

  const deleteItem = [
    ...document.body.querySelectorAll('[role="menuitem"]'),
  ].find((node) => node.textContent?.includes('Hapus')) as HTMLElement
  deleteItem.click()
  await flushPromises()

  const cancelButton = [...document.body.querySelectorAll('button')].find(
    (node) => node.textContent?.trim() === 'Batal',
  ) as HTMLElement
  cancelButton.click()
  await flushPromises()

  expect(document.body.style.pointerEvents).toBe('')
})

function press(role: 'menuitem' | 'button', label: string) {
  const found = [
    ...document.body.querySelectorAll<HTMLElement>(
      role === 'button' ? '[role="alertdialog"] button' : '[role="menuitem"]',
    ),
  ].find((node) => node.textContent?.trim() === label)
  if (!found) throw new Error(`${role} ${label} missing`)
  found.click()
  return flushPromises()
}

it('keeps a refusal visible in the delete dialog until dismissed', async () => {
  const wrapper = mountCell({
    onDelete: ({ setError }: { setError?: (message: string) => void }) =>
      setError?.('Kelas masih memiliki siswa.'),
  })
  await openMenu(wrapper)
  await press('menuitem', 'Hapus')
  await press('button', 'Hapus')
  expect(document.querySelector('[role="alertdialog"]')?.textContent).toContain(
    'Kelas masih memiliki siswa.',
  )
  await press('button', 'Batal')
  await openMenu(wrapper)
  await press('menuitem', 'Hapus')
  expect(
    document.querySelector('[role="alertdialog"]')?.textContent,
  ).not.toContain('Kelas masih memiliki siswa.')
})

it('asks the question of an item before it runs', async () => {
  const approve = vi.fn()
  const wrapper = mountCell({
    items: [
      {
        label: 'Setujui',
        question: { title: 'Setujui pengeluaran?', description: 'Rp10.000' },
        onClick: approve,
      },
    ],
    hideEdit: true,
    hideDelete: true,
  })

  await openMenu(wrapper)
  await press('menuitem', 'Setujui')
  const dialog = document.body.querySelector('[role="alertdialog"]')
  expect(dialog?.textContent).toContain('Setujui pengeluaran?')
  expect(dialog?.textContent).toContain('Rp10.000')
  expect(approve).not.toHaveBeenCalled()

  await press('button', 'Batal')
  expect(document.body.querySelector('[role="alertdialog"]')).toBeNull()
  expect(approve).not.toHaveBeenCalled()

  await openMenu(wrapper)
  await press('menuitem', 'Setujui')
  await press('button', 'Setujui')
  expect(approve).toHaveBeenCalledTimes(1)
  expect(document.body.querySelector('[role="alertdialog"]')).toBeNull()
})
