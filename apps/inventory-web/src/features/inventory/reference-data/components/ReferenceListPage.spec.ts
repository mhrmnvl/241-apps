// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import StatusFormDialog from './StatusFormDialog.vue'
import { referenceDataService } from '../services/referenceDataService'
import type { InventoryStatus } from '../types'
import StatusListView from '../views/StatusListView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...codes: string[]) =>
      codes.some((code) => held.codes.includes(code)),
  }),
}))
vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))
vi.mock('../services/referenceDataService', () => ({
  referenceDataService: {
    listStatuses: vi.fn(),
    createStatus: vi.fn(),
    updateStatus: vi.fn(),
    deleteStatus: vi.fn(),
  },
}))

const system: InventoryStatus = {
  id: 'st-1',
  code: 'LOANED',
  name: 'Dipinjam',
  allowTransactions: false,
  systemKey: 'LOANED',
  createdAt: '2026-01-01T00:00:00Z',
}
const custom: InventoryStatus = {
  ...system,
  id: 'st-2',
  code: 'REPAIR',
  name: 'Diperbaiki',
  systemKey: null,
}

async function open() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: { template: '<div />' } }],
  })
  await router.push('/')
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(StatusListView, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
      stubs: { StatusFormDialog: true, ActionCell: true },
    },
  })
  await flushPromises()
  return wrapper
}

describe('reference data page', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = []
    vi.mocked(referenceDataService.listStatuses).mockResolvedValue([
      system,
      custom,
    ])
  })

  it('shows no actions to an account that may only read', async () => {
    const wrapper = await open()
    expect(wrapper.text()).toContain('Dipinjam')
    expect(wrapper.text()).not.toContain('Tambah Status')
    expect(wrapper.findAllComponents(ActionCell)).toHaveLength(0)
    wrapper.unmount()
  })

  it('protects a system status and closes the form only after a save', async () => {
    held.codes = [
      'inventory-reference-data.create',
      'inventory-reference-data.update',
      'inventory-reference-data.delete',
    ]
    const wrapper = await open()
    const cells = wrapper.findAllComponents(ActionCell)
    const hidden = new Set(cells.map((cell) => cell.props('hideDelete')))
    expect(hidden).toEqual(new Set([true, false]))

    await wrapper
      .findAll('button')
      .find((button) => button.text().includes('Tambah Status'))
      ?.trigger('click')
    const dialog = wrapper.findComponent(StatusFormDialog)
    expect(dialog.props('open')).toBe(true)

    const payload = {
      code: 'LOST',
      name: 'Hilang',
      allowTransactions: false,
    }
    vi.mocked(referenceDataService.createStatus).mockRejectedValueOnce(
      new Error('offline'),
    )
    dialog.vm.$emit('create', payload)
    await flushPromises()
    expect(dialog.props('open')).toBe(true)

    vi.mocked(referenceDataService.createStatus).mockResolvedValueOnce(custom)
    dialog.vm.$emit('create', payload)
    await flushPromises()
    expect(referenceDataService.createStatus).toHaveBeenLastCalledWith(payload)
    expect(dialog.props('open')).toBe(false)
    wrapper.unmount()
  })
})
