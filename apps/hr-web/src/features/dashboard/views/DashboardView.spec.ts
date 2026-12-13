// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import { mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createRouter, createMemoryHistory } from 'vue-router'
import DashboardView from './DashboardView.vue'

const heldPermissions = new Set<string>()

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => heldPermissions.has(perm),
  }),
}))

vi.mock('../api/dashboardApi', () => ({
  dashboardApi: {
    attendanceToday: vi.fn().mockResolvedValue({
      present: 18,
      late: 2,
      onLeave: 1,
      notScanned: 3,
      date: '2026-04-10',
    }),
    pendingLeaves: vi.fn().mockResolvedValue({ total: 4 }),
    mine: vi.fn().mockResolvedValue({
      today: {
        status: 'PRESENT',
        clockIn: '2026-04-10T00:05:00.000Z',
        clockOut: null,
      },
      leaveBalance: [{ leaveTypeName: 'Cuti Tahunan', remainingDays: 10 }],
    }),
    employeeSummary: vi.fn().mockResolvedValue({
      activeTotal: 24,
      byEmploymentType: [{ name: 'GTY', total: 14 }],
      byPositionCategory: [{ name: 'Akademik', total: 20 }],
    }),
    latestPayslipPeriod: vi.fn().mockResolvedValue({ year: 2026, month: 3 }),
  },
}))

async function renderDashboard(perms: string[]) {
  heldPermissions.clear()
  perms.forEach((p) => heldPermissions.add(p))
  const router = createRouter({
    history: createMemoryHistory(),
    routes: [
      { path: '/', component: DashboardView },
      {
        path: '/attendance/leave-approvals',
        component: { template: '<div/>' },
      },
      { path: '/payroll/my-payslip', component: { template: '<div/>' } },
    ],
  })
  await router.push('/')
  await router.isReady()
  return mount(DashboardView, {
    global: {
      plugins: [router, [VueQueryPlugin, { queryClient: new QueryClient() }]],
    },
  })
}

describe('DashboardView', () => {
  it('shows empty notice when user has no dashboard permissions', async () => {
    const wrapper = await renderDashboard([])
    expect(wrapper.text()).toContain('Belum ada ringkasan untuk akun ini.')
    expect(wrapper.find('[data-testid="management-section"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="mine-section"]').exists()).toBe(false)
  })

  it('shows only self-service section for employee self-service permissions', async () => {
    const wrapper = await renderDashboard([
      'presence-records.read-own',
      'leave-requests.read-own',
      'payroll-payslips.read-own',
    ])
    expect(wrapper.find('[data-testid="management-section"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="mine-section"]').exists()).toBe(true)
  })

  it('shows management section when management permissions are held', async () => {
    const wrapper = await renderDashboard([
      'presence-records.read',
      'employees.read',
      'leave-requests.read',
    ])
    expect(wrapper.find('[data-testid="management-section"]').exists()).toBe(
      true,
    )
    expect(wrapper.find('[data-testid="mine-section"]').exists()).toBe(false)
  })
})
