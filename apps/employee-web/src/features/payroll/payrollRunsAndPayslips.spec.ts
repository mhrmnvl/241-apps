// @vitest-environment happy-dom
import { describe, expect, it, vi } from 'vitest'
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { createMemoryHistory, createRouter } from 'vue-router'
import { toast } from 'vue-sonner'
import RunWorkflowActions from './run/components/RunWorkflowActions.vue'
import PayrollRunDetailView from './run/views/PayrollRunDetailView.vue'
import PayrollRunListView from './run/views/PayrollRunListView.vue'
import PayslipCard from './payslip/components/PayslipCard.vue'
import MyPayslipView from './payslip/views/MyPayslipView.vue'
import type {
  PayrollRun,
  PayslipSummary,
  RecalculatedPayrollRun,
} from './run/types'
import type { PayslipDetail } from './payslip/types'

const heldPermissions = new Set<string>()
let currentUserId = 'maker-1'
const listRunsMock = vi.fn()
const createRunMock = vi.fn()
const getRunMock = vi.fn()
const listRunPayslipsMock = vi.fn()
const recalculateRunMock = vi.fn()
const submitRunMock = vi.fn()
const approveRunMock = vi.fn()
const myPayslipMock = vi.fn()

vi.mock('vue-sonner', () => ({
  toast: {
    success: vi.fn(),
    error: vi.fn(),
    warning: vi.fn(),
  },
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({
    can: (perm: string) => heldPermissions.has(perm),
  }),
  useAuthStore: () => ({
    user: { id: currentUserId, name: 'User' },
  }),
}))

vi.mock('./run/api/payrollRunApi', () => ({
  payrollRunApi: {
    list: (...args: unknown[]) => listRunsMock(...args),
    create: (...args: unknown[]) => createRunMock(...args),
    get: (...args: unknown[]) => getRunMock(...args),
    listPayslips: (...args: unknown[]) => listRunPayslipsMock(...args),
    recalculate: (...args: unknown[]) => recalculateRunMock(...args),
    submit: (...args: unknown[]) => submitRunMock(...args),
    approve: (...args: unknown[]) => approveRunMock(...args),
  },
}))

vi.mock('./payslip/api/payslipApi', () => ({
  payslipApi: {
    mine: (...args: unknown[]) => myPayslipMock(...args),
    getById: vi.fn(),
  },
}))

const draftRun: PayrollRun = {
  id: 'run-1',
  year: 2026,
  month: 3,
  kind: 'ORIGINAL',
  sequence: 1,
  status: 'DRAFT',
  roundingRule: 'ROUND_100',
  note: null,
  createdAt: '2026-03-31T00:00:00Z',
  createdBy: { id: 'maker-1', displayName: 'Bendahara A' },
  submittedAt: null,
  submittedBy: null,
  approvedAt: null,
  approvedBy: null,
  totals: {
    employeeCount: 1,
    gross: 3_500_000,
    deductions: 100_000,
    net: 3_400_000,
  },
}

const samplePayslipSummary: PayslipSummary = {
  id: 'ps-1',
  employee: {
    userId: 'u-1',
    displayName: 'Budi Santoso',
    username: '198001',
  },
  gross: 3_500_000,
  deductions: 100_000,
  net: 3_400_000,
}

const samplePayslipDetail: PayslipDetail = {
  id: 'ps-1',
  employee: {
    userId: 'u-1',
    displayName: 'Budi Santoso',
    username: '198001',
  },
  run: {
    id: 'run-1',
    year: 2026,
    month: 3,
    kind: 'ORIGINAL',
    status: 'APPROVED',
  },
  attendance: {
    presentDays: 20,
    absentDays: 0,
    lateCount: 1,
    lateMinutes: 10,
    earlyLeaveCount: 0,
    leaveDays: 1,
    officialDutyDays: 2,
  },
  lines: [
    {
      componentCode: 'GAPOK',
      componentName: 'Gaji Pokok',
      componentType: 'BASE',
      driver: null,
      driverCount: null,
      rate: null,
      amount: 3_000_000,
    },
    {
      componentCode: 'UANG_MAKAN',
      componentName: 'Uang Makan',
      componentType: 'ATTENDANCE_DRIVEN',
      driver: 'PRESENT_DAYS',
      driverCount: 20,
      rate: 25_000,
      amount: 500_000,
    },
    {
      componentCode: 'BPJS',
      componentName: 'Potongan BPJS',
      componentType: 'DEDUCTION',
      driver: null,
      driverCount: null,
      rate: null,
      amount: 100_000,
    },
  ],
  gross: 3_500_000,
  deductions: 100_000,
  net: 3_400_000,
}

describe('Payroll run workflow and detail', () => {
  it('enforces maker-checker on RunWorkflowActions approve button and shows APPROVED lock banner', () => {
    heldPermissions.clear()
    heldPermissions.add('payroll-runs.approve')
    const submittedRun: PayrollRun = { ...draftRun, status: 'SUBMITTED' }

    currentUserId = 'maker-1'
    const selfWrapper = mount(RunWorkflowActions, {
      props: { run: submittedRun, isWorking: false },
    })
    const selfApproveBtn = selfWrapper
      .findAll('button')
      .find((b) => b.text().includes('Setujui'))
    expect(selfApproveBtn?.attributes('disabled')).toBeDefined()
    expect(selfWrapper.text()).toContain('Pembuat run tidak dapat menyetujui')

    currentUserId = 'checker-2'
    const checkerWrapper = mount(RunWorkflowActions, {
      props: { run: submittedRun, isWorking: false },
    })
    const checkerApproveBtn = checkerWrapper
      .findAll('button')
      .find((b) => b.text().includes('Setujui'))
    expect(checkerApproveBtn?.attributes('disabled')).toBeUndefined()

    const approvedWrapper = mount(RunWorkflowActions, {
      props: {
        run: {
          ...draftRun,
          status: 'APPROVED',
          approvedBy: { id: 'checker-2', displayName: 'Kepala Madrasah' },
        },
        isWorking: false,
      },
    })
    expect(approvedWrapper.text()).toContain('Final – disetujui')
    expect(approvedWrapper.text()).toContain('Kepala Madrasah')
  })

  it('preserves previousDraft comparison in PayrollRunDetailView after recalculate refetch', async () => {
    heldPermissions.clear()
    heldPermissions.add('payroll-runs.read')
    heldPermissions.add('payroll-runs.update')
    getRunMock.mockResolvedValue(draftRun)
    listRunPayslipsMock.mockResolvedValue([samplePayslipSummary])
    const recalculated: RecalculatedPayrollRun = {
      ...draftRun,
      totals: { ...draftRun.totals, net: 3_450_000 },
      previousDraft: {
        net: 3_400_000,
        changedPayslips: [
          {
            userId: 'u-1',
            displayName: 'Budi Santoso',
            previousNet: 3_400_000,
            currentNet: 3_450_000,
          },
        ],
      },
    }
    recalculateRunMock.mockResolvedValue(recalculated)

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/salary/runs', component: { template: '<div/>' } },
        {
          path: '/salary/runs/:id',
          name: 'PayrollRunDetail',
          component: PayrollRunDetailView,
        },
        {
          path: '/salary/payslips/:id',
          name: 'PayslipDetail',
          component: { template: '<div/>' },
        },
      ],
    })
    await router.push('/salary/runs/run-1')
    await router.isReady()

    const wrapper = mount(PayrollRunDetailView, {
      global: {
        plugins: [router, [VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    })
    await flushPromises()

    const recalcBtn = wrapper
      .findAll('button')
      .find((b) => b.text().includes('Hitung ulang'))
    expect(recalcBtn).toBeDefined()
    await recalcBtn?.trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('Perubahan dari draf sebelumnya')
    expect(wrapper.text()).toContain('Budi Santoso')
  })

  it('shows unconfigured employees toast on 422 create payroll run error', async () => {
    heldPermissions.clear()
    heldPermissions.add('payroll-runs.read')
    heldPermissions.add('payroll-runs.create')
    listRunsMock.mockResolvedValue([])
    createRunMock.mockRejectedValue({
      response: {
        status: 422,
        data: {
          code: 'UNCONFIGURED_EMPLOYEES',
          data: { employees: ['Budi Santoso', 'Siti Aminah'] },
        },
      },
    })
    vi.mocked(toast.error).mockClear()

    const router = createRouter({
      history: createMemoryHistory(),
      routes: [
        { path: '/salary/runs', component: PayrollRunListView },
        {
          path: '/salary/runs/:id',
          name: 'PayrollRunDetail',
          component: { template: '<div/>' },
        },
      ],
    })
    await router.push('/salary/runs')
    await router.isReady()

    const wrapper = mount(PayrollRunListView, {
      global: {
        plugins: [router, [VueQueryPlugin, { queryClient: new QueryClient() }]],
      },
    })
    await flushPromises()

    const dialog = wrapper.findComponent({ name: 'CreatePayrollRunDialog' })
    dialog.vm.$emit('submit', { year: 2026, month: 3, kind: 'ORIGINAL' })
    await flushPromises()

    expect(toast.error).toHaveBeenCalledWith(
      'Belum punya komponen gaji: Budi Santoso, Siti Aminah. Tetapkan dulu, jangan dibayar nol.',
    )
  })
})

describe('Payslip views', () => {
  it('renders PayslipCard attendance metrics and integer Rupiah lines', () => {
    const wrapper = mount(PayslipCard, {
      props: { payslip: samplePayslipDetail },
    })
    expect(wrapper.text()).toContain('Slip Gaji Maret 2026')
    expect(wrapper.text()).toContain('Disetujui')
    expect(wrapper.text()).toContain('20 ×')
    expect(wrapper.text()).toContain('3.500.000')
    expect(wrapper.text()).toContain('3.400.000')
  })

  it('renders silent empty state on HTTP 404 in MyPayslipView without error toast', async () => {
    vi.mocked(toast.error).mockClear()
    myPayslipMock.mockRejectedValue({
      response: { status: 404, data: { message: 'Not found' } },
    })

    const wrapper = mount(MyPayslipView, {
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

    expect(wrapper.text()).toContain('Slip Gaji Belum Terbit')
    expect(toast.error).not.toHaveBeenCalled()
  })
})
