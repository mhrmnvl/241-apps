// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import type { Component } from 'vue'
import { createMemoryHistory, createRouter } from 'vue-router'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { assetService } from '../services/assetService'
import type { InventoryAsset } from '../types'
import AssetLabelPrintView from './AssetLabelPrintView.vue'
import AssetListView from './AssetListView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))
const toastError = vi.hoisted(() => vi.fn())

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...codes: string[]) =>
      codes.some((code) => held.codes.includes(code)),
  }),
}))
vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: toastError },
}))
vi.mock('../services/assetService', () => ({
  assetService: { list: vi.fn(), getById: vi.fn(), remove: vi.fn() },
}))
vi.mock('../../reference-data/services/referenceDataService', () => ({
  referenceDataService: {
    listCategories: vi.fn().mockResolvedValue([]),
    listLocations: vi.fn().mockResolvedValue([]),
    listStatuses: vi.fn().mockResolvedValue([]),
    listConditions: vi.fn().mockResolvedValue([]),
    listFundingSources: vi.fn().mockResolvedValue([]),
  },
}))

const listed: InventoryAsset = {
  id: 'a-1',
  assetNumber: 'AST-1',
  name: 'Laptop Lab',
  categoryId: 'cat-1',
  purchaseDate: '2026-01-15',
  purchasePrice: 5000000,
  usefulLifeMonths: 0,
  version: 1,
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
  units: [],
  _count: { units: 12, available: 7 },
}

const detailed: InventoryAsset = {
  ...listed,
  units: [
    {
      id: 'u-1',
      assetId: 'a-1',
      unitNumber: 'AST-1-01',
      currentBookValue: 1000000,
      conditionId: 'cond-1',
      statusId: 'st-1',
      locationId: 'loc-1',
      version: 1,
      createdAt: '2026-01-01T00:00:00Z',
      updatedAt: '2026-01-01T00:00:00Z',
    },
  ],
}

async function open(view: Component, stubs = { teleport: true }) {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [{ path: '/', component: { template: '<div />' } }],
  })
  await router.push('/')
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(view, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  await flushPromises()
  return wrapper
}

describe('asset pages', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = ['inventory-assets.read']
    vi.mocked(assetService.list).mockResolvedValue({
      data: [listed],
      meta: { total: 1, page: 1, limit: 20 },
    })
  })

  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('shows unit totals without asking for every unit', async () => {
    const wrapper = await open(AssetListView)

    expect(assetService.list).toHaveBeenCalledWith(
      expect.objectContaining({ includeUnits: false }),
    )
    expect(wrapper.text()).toContain('7/12')
    wrapper.unmount()
  })

  it('offers the filters only to an account that may read reference data', async () => {
    const hidden = await open(AssetListView)
    expect(hidden.find('[data-slot="filter-button"]').exists()).toBe(false)
    hidden.unmount()

    held.codes.push('inventory-reference-data.read')
    const shown = await open(AssetListView, { teleport: false })
    await shown.get('[data-slot="filter-button"]').trigger('click')
    await flushPromises()
    for (const label of ['Kategori', 'Lokasi', 'Status', 'Kondisi']) {
      expect(document.body.textContent).toContain(label)
    }
    shown.unmount()
  })

  it('replaces the table with a retry when the list fails', async () => {
    vi.mocked(assetService.list).mockRejectedValueOnce(new Error('offline'))
    const wrapper = await open(AssetListView)
    expect(wrapper.find('table').exists()).toBe(false)

    await wrapper
      .findAll('button')
      .find((button) => button.text().includes('Coba'))
      ?.trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('Laptop Lab')
    wrapper.unmount()
  })

  it('loads the selected units when labels are printed', async () => {
    const print = vi.fn()
    vi.stubGlobal('print', print)
    vi.mocked(assetService.getById).mockResolvedValue(detailed)
    const wrapper = await open(AssetLabelPrintView)

    await wrapper.find('[aria-label="Pilih aset"]').trigger('click')
    expect(wrapper.text()).toContain('Cetak Label (12 unit)')
    expect(assetService.getById).not.toHaveBeenCalled()

    const button = wrapper
      .findAll('button')
      .find((item) => item.text().includes('Cetak Label ('))
    await button?.trigger('click')
    await flushPromises()
    expect(assetService.getById).toHaveBeenCalledWith('a-1')
    expect(wrapper.find('.unit-label-print').text()).toContain('AST-1-01')
    expect(print).toHaveBeenCalledTimes(1)

    vi.mocked(assetService.getById).mockRejectedValueOnce(new Error('offline'))
    await button?.trigger('click')
    await flushPromises()
    expect(toastError).toHaveBeenCalledTimes(1)
    expect(print).toHaveBeenCalledTimes(1)
    wrapper.unmount()
  })
})
