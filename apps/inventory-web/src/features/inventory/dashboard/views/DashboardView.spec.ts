// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { createMemoryHistory, createRouter } from 'vue-router'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { dashboardApi } from '../api/dashboardApi'
import type {
  AssetDashboardSummary,
  LoanDashboardSummary,
  PendingApproval,
} from '../types'
import DashboardView from './DashboardView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...permissions: string[]) =>
      permissions.some((code) => held.codes.includes(code)),
  }),
}))

vi.mock('../api/dashboardApi', () => ({
  dashboardApi: {
    getAssetSummary: vi.fn(),
    getLoanSummary: vi.fn(),
    getPendingApprovals: vi.fn(),
  },
}))

const sampleAssets: AssetDashboardSummary = {
  total: 12,
  byStatus: [
    { name: 'Tersedia', total: 9 },
    { name: 'Dipinjam', total: 3 },
  ],
  byCondition: [
    { name: 'Baik', total: 10 },
    { name: 'Rusak Ringan', total: 2 },
  ],
}

const sampleLoans: LoanDashboardSummary = {
  active: 3,
  overdue: 1,
}

const sampleApprovals: PendingApproval[] = [
  {
    id: 'apr-1',
    referenceId: 'loan-1',
    workflowId: 'wf-1',
    statusId: 'st-1',
    currentStepSequence: 1,
    logs: [],
    createdAt: '2026-04-01T00:00:00Z',
    updatedAt: '2026-04-01T00:00:00Z',
  },
  {
    id: 'apr-2',
    referenceId: 'loan-2',
    workflowId: 'wf-1',
    statusId: 'st-1',
    currentStepSequence: 1,
    logs: [],
    createdAt: '2026-04-02T00:00:00Z',
    updatedAt: '2026-04-02T00:00:00Z',
  },
]

const DummyView = { template: '<div />' }

async function renderDashboard() {
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/dashboard', name: 'dashboard', component: DummyView },
      { path: '/approvals', name: 'inventory-approvals', component: DummyView },
    ],
  })
  await router.push('/dashboard')
  await router.isReady()

  const wrapper = mount(DashboardView, {
    global: {
      plugins: [
        router,
        [
          VueQueryPlugin,
          {
            queryClient: new QueryClient({
              defaultOptions: { queries: { retry: false } },
            }),
          },
        ],
      ],
    },
  })
  return { wrapper, router }
}

describe('Inventory DashboardView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = [
      'inventory-assets.read',
      'inventory-loans.read',
      'inventory-approvals.read',
    ]
    vi.mocked(dashboardApi.getAssetSummary).mockResolvedValue(sampleAssets)
    vi.mocked(dashboardApi.getLoanSummary).mockResolvedValue(sampleLoans)
    vi.mocked(dashboardApi.getPendingApprovals).mockResolvedValue(
      sampleApprovals,
    )
  })

  afterEach(() => {
    vi.restoreAllMocks()
  })

  it('renders all three summary cards when all dashboard permissions are held', async () => {
    const { wrapper } = await renderDashboard()
    await flushPromises()

    const text = wrapper.text()
    expect(text).toContain('Ringkasan Aset')
    expect(text).toContain('12 unit')
    expect(text).toContain('Tersedia')
    expect(text).toContain('Rusak Ringan')

    expect(text).toContain('Peminjaman')
    expect(text).toContain('Sedang dipinjam')
    expect(text).toContain('Terlambat')
    expect(wrapper.find('dl').exists()).toBe(true)

    expect(text).toContain('Persetujuan Menunggu Saya')
    expect(text).toContain('2')
    const link = wrapper.find('a[href="/approvals"]')
    expect(link.exists()).toBe(true)
    expect(link.text()).toContain('Buka daftar persetujuan')

    wrapper.unmount()
  })

  it('renders cards selectively by permission and skips disabled queries', async () => {
    held.codes = ['inventory-assets.read']
    const { wrapper } = await renderDashboard()
    await flushPromises()

    expect(wrapper.text()).toContain('Ringkasan Aset')
    expect(wrapper.text()).not.toContain('Peminjaman')
    expect(wrapper.text()).not.toContain('Persetujuan Menunggu Saya')
    expect(dashboardApi.getAssetSummary).toHaveBeenCalledTimes(1)
    expect(dashboardApi.getLoanSummary).not.toHaveBeenCalled()
    expect(dashboardApi.getPendingApprovals).not.toHaveBeenCalled()

    wrapper.unmount()
  })

  it('shows empty fallback copy when user has no dashboard permissions', async () => {
    held.codes = []
    const { wrapper } = await renderDashboard()
    await flushPromises()

    expect(wrapper.text()).toContain('Belum ada ringkasan untuk akun ini.')
    expect(dashboardApi.getAssetSummary).not.toHaveBeenCalled()
    expect(dashboardApi.getLoanSummary).not.toHaveBeenCalled()
    expect(dashboardApi.getPendingApprovals).not.toHaveBeenCalled()

    wrapper.unmount()
  })

  it('shows loading skeletons while queries are pending', async () => {
    vi.mocked(dashboardApi.getAssetSummary).mockReturnValue(
      new Promise(() => undefined),
    )
    vi.mocked(dashboardApi.getLoanSummary).mockReturnValue(
      new Promise(() => undefined),
    )
    vi.mocked(dashboardApi.getPendingApprovals).mockReturnValue(
      new Promise(() => undefined),
    )

    const { wrapper } = await renderDashboard()

    expect(wrapper.findAll('[data-testid="card-loading"]')).toHaveLength(3)
    wrapper.unmount()
  })

  it('shows card error state when an endpoint rejects', async () => {
    held.codes = ['inventory-loans.read']
    vi.mocked(dashboardApi.getLoanSummary).mockRejectedValueOnce(
      new Error('network error'),
    )

    const { wrapper } = await renderDashboard()
    await flushPromises()

    const errorNode = wrapper.find('[data-testid="card-error"]')
    expect(errorNode.exists()).toBe(true)
    expect(errorNode.text()).toContain('Gagal memuat data.')
    wrapper.unmount()
  })

  it('shows empty asset copy when asset total is zero', async () => {
    held.codes = ['inventory-assets.read']
    vi.mocked(dashboardApi.getAssetSummary).mockResolvedValueOnce({
      total: 0,
      byStatus: [],
      byCondition: [],
    })

    const { wrapper } = await renderDashboard()
    await flushPromises()

    const emptyNode = wrapper.find('[data-testid="card-empty"]')
    expect(emptyNode.exists()).toBe(true)
    expect(emptyNode.text()).toContain('Belum ada unit aset.')
    wrapper.unmount()
  })
})
