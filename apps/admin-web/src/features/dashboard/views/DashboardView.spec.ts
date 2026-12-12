// @vitest-environment happy-dom
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { dashboardApi } from '../api/dashboardApi'
import DashboardView from './DashboardView.vue'

const held = vi.hoisted(() => ({ perms: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (...codes: string[]) =>
      codes.some((code) => held.perms.includes(code)),
  }),
}))

vi.mock('../api/dashboardApi', () => ({
  dashboardApi: {
    getUserSummary: vi.fn(),
    getRoleCount: vi.fn(),
    getPermissionCount: vi.fn(),
    getAuditLogSummary: vi.fn(),
  },
}))

function mountDashboard() {
  return mount(DashboardView, {
    global: {
      plugins: [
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
}

describe('DashboardView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    vi.mocked(dashboardApi.getUserSummary).mockResolvedValue({
      total: 42,
      active: 40,
      inactive: 2,
    })
    vi.mocked(dashboardApi.getRoleCount).mockResolvedValue(12)
    vi.mocked(dashboardApi.getPermissionCount).mockResolvedValue(498)
    vi.mocked(dashboardApi.getAuditLogSummary).mockResolvedValue({
      total: 1000,
      since: 27,
    })
  })

  it('renders only permitted KPI cards with Indonesian labels', async () => {
    held.perms = ['users.read', 'audit-logs.read']
    const wrapper = mountDashboard()
    await flushPromises()

    expect(wrapper.text()).toContain('Dasbor')
    expect(wrapper.text()).toContain('Ringkasan platform')
    expect(wrapper.text()).toContain('Akun')
    expect(wrapper.text()).toContain('42')
    expect(wrapper.text()).toContain('Entri audit (24 jam)')
    expect(wrapper.text()).toContain('27')
    expect(wrapper.text()).not.toContain('Permission')
  })

  it('shows unavailable state and retries failed KPI query on click', async () => {
    held.perms = ['users.read']
    vi.mocked(dashboardApi.getUserSummary)
      .mockRejectedValueOnce(new Error('offline'))
      .mockResolvedValueOnce({ total: 99, active: 99, inactive: 0 })

    const wrapper = mountDashboard()
    await flushPromises()

    expect(wrapper.text()).toContain('Tidak tersedia')
    await wrapper.get('[data-testid="stat-retry-button"]').trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('99')
  })

  it('renders empty guidance when user has no dashboard stat permissions', async () => {
    held.perms = []
    const wrapper = mountDashboard()
    await flushPromises()

    expect(wrapper.text()).toContain('Gunakan menu navigasi')
  })
})
