// @vitest-environment happy-dom
import { defineComponent } from 'vue'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { flushPromises, mount } from '@vue/test-utils'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { dashboardApi } from '../api/dashboardApi'
import { useDashboardStats } from './useDashboardStats'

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

async function mountStats() {
  let result!: ReturnType<typeof useDashboardStats>
  const Host = defineComponent({
    setup() {
      result = useDashboardStats()
      return () => null
    },
  })
  const wrapper = mount(Host, {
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
  await flushPromises()
  return { wrapper, result }
}

describe('useDashboardStats', () => {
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

  it('fetches only endpoints the user has permission to read', async () => {
    held.perms = ['users.read']
    const { result } = await mountStats()

    expect(dashboardApi.getUserSummary).toHaveBeenCalledTimes(1)
    expect(dashboardApi.getRoleCount).not.toHaveBeenCalled()
    expect(dashboardApi.getPermissionCount).not.toHaveBeenCalled()
    expect(dashboardApi.getAuditLogSummary).not.toHaveBeenCalled()
    expect(result.users.data.value).toBe(42)
    expect(result.hasAnyStat.value).toBe(true)
  })

  it('loads all four KPI metrics when user holds users.read, roles.read, and audit-logs.read', async () => {
    held.perms = ['users.read', 'roles.read', 'audit-logs.read']
    const { result } = await mountStats()

    expect(result.users.data.value).toBe(42)
    expect(result.roles.data.value).toBe(12)
    expect(result.permissions.data.value).toBe(498)
    expect(result.auditLogs.data.value).toBe(27)
  })

  it('reports hasAnyStat=false and skips all requests when user holds none of the dashboard permissions', async () => {
    held.perms = []
    const { result } = await mountStats()

    expect(result.hasAnyStat.value).toBe(false)
    expect(dashboardApi.getUserSummary).not.toHaveBeenCalled()
    expect(dashboardApi.getRoleCount).not.toHaveBeenCalled()
    expect(dashboardApi.getPermissionCount).not.toHaveBeenCalled()
    expect(dashboardApi.getAuditLogSummary).not.toHaveBeenCalled()
  })
})
