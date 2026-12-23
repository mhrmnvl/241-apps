// @vitest-environment happy-dom
import { mount } from '@vue/test-utils'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { Progress } from '@mts241alikhlash/ui/progress'
import type { ImportPreviewRow } from '../types'
import ImportPreviewDialog from './ImportPreviewDialog.vue'

const rows: ImportPreviewRow<{ name: string }>[] = [
  { row: 2, status: 'SUCCESS', data: { name: 'Baru' } },
  { row: 3, status: 'CONFLICT', existingId: 'a', data: { name: 'Lama' } },
  { row: 4, status: 'FAILED', error: 'Salah', data: { name: 'Gagal' } },
]

const passthrough = { template: '<div><slot /></div>' }

async function open(props: Record<string, unknown> = {}) {
  const wrapper = mount(ImportPreviewDialog, {
    props: { open: false, rows, columns: [], loading: false, ...props },
    global: {
      stubs: {
        Dialog: passthrough,
        DialogContent: passthrough,
        DialogTitle: passthrough,
        DialogDescription: passthrough,
        DropdownMenu: true,
        DataTable: true,
      },
    },
  })
  await wrapper.setProps({ open: true })
  return wrapper
}

function apply(wrapper: Awaited<ReturnType<typeof open>>) {
  return wrapper
    .findAll('button')
    .find((button) => button.text() === 'Proses Impor')!
    .trigger('click')
}

describe('ImportPreviewDialog', () => {
  afterEach(() => {
    vi.useRealTimers()
  })

  it('skips existing data unless the app or the user chooses to update it', async () => {
    const wrapper = await open()
    expect(wrapper.text()).toContain('1 akan diproses')
    expect(wrapper.text()).toContain('1 akan dilewati')
    expect(wrapper.text()).toContain('1 gagal')
    await apply(wrapper)
    expect(wrapper.emitted('resolve')).toEqual([
      [
        [
          { existingId: undefined, action: 'update', data: { name: 'Baru' } },
          { existingId: 'a', action: 'skip', data: { name: 'Lama' } },
        ],
      ],
    ])
  })

  it('starts with updates when the app asks for it', async () => {
    const wrapper = await open({ defaultAction: 'update' })
    expect(wrapper.text()).toContain('2 akan diproses')
    expect(wrapper.text()).toContain('0 akan dilewati')
  })

  it('shows the given progress, or an estimate that never reaches the end', async () => {
    vi.useFakeTimers()
    const exact = await open({ loading: true, progress: 40 })
    expect(exact.findComponent(Progress).props('modelValue')).toBe(40)

    const estimated = await open()
    await estimated.setProps({ loading: true })
    await vi.advanceTimersByTimeAsync(60_000)
    const value = Number(estimated.findComponent(Progress).props('modelValue'))
    expect(value).toBeGreaterThan(50)
    expect(value).toBeLessThanOrEqual(90)
    estimated.unmount()
    expect(vi.getTimerCount()).toBe(0)
  })
})
