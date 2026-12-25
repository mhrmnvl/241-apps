// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { referencesApi } from '../../shared/api/referencesApi'
import { dashboardApi } from '../api/dashboardApi'
import DashboardView from './DashboardView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/dashboardApi', () => ({
  dashboardApi: {
    getDashboard: vi.fn(),
  },
}))

vi.mock('../../shared/api/referencesApi', () => ({
  referencesApi: {
    listAcademicYears: vi.fn(),
  },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const selectStub = defineComponent({
  props: { modelValue: String },
  emits: ['update:modelValue'],
  template:
    '<select :value="modelValue ?? \'\'" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="" /><slot /></select>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})
const datePickerStub = defineComponent({
  props: { modelValue: String, id: String },
  emits: ['update:modelValue'],
  template:
    '<input type="date" :id="id" :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})

const sampleDashboard = {
  totalCashBalance: 4100000,
  totalFundCashBalance: 4100000,
  pendingApprovalCount: 3,
  totalReceivables: 1750000,
  overdueReceivables: 350000,
  activeStudentReceivables: 1250000,
  alumniReceivables: 500000,
  alumniReceivableCount: 2,
  resolvedAcademicYearId: 'ay-1',
  totalSavingsLiability: 825000,
  activeBudgetAbsorptionPercent: null,
  overBudgetCategoriesCount: 0,
  dailyReceipts: {
    date: '2026-12-07',
    spp: 300000,
    ppdb: 900000,
    savings: 150000,
    other: 250000,
    total: 1600000,
  },
  activityRecapsByClass: [
    {
      payerGroup: 'CLASS' as const,
      classLabel: 'VII-A',
      gradeLevel: 7,
      feeTypeId: 'ft-spp',
      feeTypeCode: 'SPP_BULANAN',
      feeTypeName: 'SPP Bulanan',
      fundCode: 'SPP',
      billedAmount: 4500000,
      paidAmount: 3000000,
      remainingAmount: 1500000,
      progressPercent: 66.67,
      payerCount: 30,
    },
    {
      payerGroup: 'CLASS' as const,
      classLabel: 'VIII-B',
      gradeLevel: 8,
      feeTypeId: 'ft-ldks',
      feeTypeCode: 'LDKS',
      feeTypeName: 'LDKS',
      fundCode: 'KEGIATAN',
      billedAmount: 2500000,
      paidAmount: 2500000,
      remainingAmount: 0,
      progressPercent: 100,
      payerCount: 10,
    },
  ],
  cashAccounts: [
    {
      id: 'ca-1',
      code: 'KAS_TUNAI',
      name: 'Kas Tunai Bendahara',
      type: 'CASH' as const,
      isDefault: true,
      isActive: true,
      balance: 1500000,
    },
    {
      id: 'ca-2',
      code: 'BANK_BSI',
      name: 'Bank BSI Operasional',
      type: 'BANK' as const,
      isDefault: false,
      isActive: true,
      balance: 2600000,
    },
  ],
  funds: [
    {
      id: 'fund-1',
      code: 'SPP',
      name: 'SPP & Operasional',
      restriction: 'UNRESTRICTED' as const,
      kind: 'OPERATIONAL' as const,
      isActive: true,
      cashBalance: 3100000,
    },
    {
      id: 'fund-2',
      code: 'TABUNGAN',
      name: 'Tabungan Santri',
      restriction: 'RESTRICTED' as const,
      kind: 'SAVINGS' as const,
      isActive: true,
      cashBalance: 1000000,
    },
  ],
  monthlySeries: [
    {
      month: '2026-11',
      year: 2026,
      monthNumber: 11,
      inflow: 2000000,
      outflow: 900000,
      net: 1100000,
    },
    {
      month: '2026-12',
      year: 2026,
      monthNumber: 12,
      inflow: 3500000,
      outflow: 500000,
      net: 3000000,
    },
  ],
}

function renderDashboard() {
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
      stubs: {
        RouterLink: {
          props: ['to'],
          template:
            '<a :href="typeof to === \'string\' ? to : (to?.path ?? \'#\')" :data-to="JSON.stringify(to)"><slot /></a>',
        },
        Select: selectStub,
        SelectTrigger: passthrough,
        SelectValue: passthrough,
        SelectContent: passthrough,
        SelectItem: selectItemStub,
        DatePicker: datePickerStub,
      },
    },
  })
}

describe('Finance DashboardView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = ['finance-dashboards.read', 'finance-reports.read']
    vi.mocked(dashboardApi.getDashboard).mockResolvedValue(sampleDashboard)
    vi.mocked(referencesApi.listAcademicYears).mockResolvedValue([
      { id: 'ay-1', name: '2026/2027', isActive: true },
      { id: 'ay-2', name: '2027/2028', isActive: false },
    ])
  })

  it('renders total Kas & Bank, daily receipts breakdown, monthly SVG chart and table, and class x activity recap with filters', async () => {
    const wrapper = renderDashboard()
    await flushPromises()

    const text = wrapper.text()
    expect(text).toContain('4.100.000')
    expect(text).toContain('Kas Tunai Bendahara')
    expect(text).toContain('1.500.000')
    expect(text).toContain('Bank BSI Operasional')
    expect(text).toContain('2.600.000')
    expect(text).toContain('SPP & Operasional')
    expect(text).toContain('3.100.000')
    expect(text).toContain('Tabungan Santri')
    expect(text).toContain('1.000.000')
    expect(text).toContain('Desember 2026')
    expect(text).toContain('3.500.000')

    const dailyCard = wrapper.get(
      '[data-testid="dashboard-daily-receipts-card"]',
    )
    expect(dailyCard.text()).toContain('300.000')
    expect(dailyCard.text()).toContain('900.000')
    expect(dailyCard.text()).toContain('150.000')
    expect(dailyCard.text()).toContain('250.000')
    expect(dailyCard.text()).toContain('1.600.000')

    await dailyCard.get('input[type="date"]').setValue('2026-12-06')
    await flushPromises()
    expect(dashboardApi.getDashboard).toHaveBeenLastCalledWith(
      expect.objectContaining({ date: '2026-12-06' }),
    )

    const chart = wrapper.get('[data-testid="monthly-cashflow-chart"]')
    expect(chart.find('svg').exists()).toBe(true)
    expect(chart.findAll('svg rect').length).toBeGreaterThanOrEqual(4)
    expect(chart.text()).toContain('Nov 26')
    expect(chart.text()).toContain('Des 26')

    const recapCard = wrapper.get(
      '[data-testid="dashboard-activity-recap-card"]',
    )
    expect(recapCard.text()).toContain('VII-A')
    expect(recapCard.text()).toContain('SPP Bulanan')
    expect(recapCard.text()).toContain('VIII-B')
    expect(recapCard.text()).toContain('LDKS')

    await recapCard
      .get('[data-testid="activity-recap-class-filter"]')
      .setValue('VII-A')
    await flushPromises()
    expect(recapCard.get('tbody').text()).toContain('VII-A')
    expect(recapCard.get('tbody').text()).not.toContain('VIII-B')

    await recapCard
      .get('[data-testid="activity-recap-year-filter"]')
      .setValue('ALL')
    await flushPromises()
    expect(dashboardApi.getDashboard).toHaveBeenLastCalledWith(
      expect.objectContaining({ academicYearId: 'ALL' }),
    )

    wrapper.unmount()
  })

  it('renders separate Active Student/PSB receivables and Alumni receivables linking to /reports/arrears?studentStatus=GRADUATED', async () => {
    const wrapper = renderDashboard()
    await flushPromises()

    const activeCard = wrapper.get(
      '[data-testid="dashboard-active-receivables-card"]',
    )
    expect(activeCard.text()).toContain('Tunggakan Santri Aktif')
    expect(activeCard.text()).toContain('1.250.000')

    const alumniCard = wrapper.get(
      '[data-testid="dashboard-alumni-receivables-card"]',
    )
    expect(alumniCard.text()).toContain('Piutang Tunggakan Alumni')
    expect(alumniCard.text()).toContain('500.000')
    expect(alumniCard.text()).toContain('2 alumni')
    expect(alumniCard.html()).toContain('GRADUATED')

    const overdueCard = wrapper.get(
      '[data-testid="dashboard-overdue-receivables-card"]',
    )
    expect(overdueCard.text()).toContain('Piutang Jatuh Tempo')
    expect(overdueCard.text()).toContain('350.000')

    const savingsCard = wrapper.get(
      '[data-testid="dashboard-savings-liability-card"]',
    )
    expect(savingsCard.text()).toContain('Total Titipan Tabungan')
    expect(savingsCard.text()).toContain('825.000')
    wrapper.unmount()
  })

  it('shows the pending approvals alert card only when user holds finance-transactions.approve', async () => {
    held.codes = ['finance-dashboards.read']
    const withoutApprove = renderDashboard()
    await flushPromises()
    expect(
      withoutApprove.find('[data-testid="pending-approvals-alert"]').exists(),
    ).toBe(false)
    withoutApprove.unmount()

    held.codes = ['finance-dashboards.read', 'finance-transactions.approve']
    const withApprove = renderDashboard()
    await flushPromises()
    const alert = withApprove.find('[data-testid="pending-approvals-alert"]')
    expect(alert.exists()).toBe(true)
    expect(alert.text()).toContain('3')
    expect(alert.html()).toContain('/approvals')
    withApprove.unmount()
  })

  it('shows error state and retries loading when dashboard request fails', async () => {
    vi.mocked(dashboardApi.getDashboard).mockRejectedValueOnce(
      new Error('fail'),
    )
    const wrapper = renderDashboard()
    await flushPromises()

    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    vi.mocked(dashboardApi.getDashboard).mockResolvedValueOnce(sampleDashboard)
    await wrapper.get('[data-testid="dashboard-retry"] button').trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('Kas Tunai Bendahara')
    wrapper.unmount()
  })

  it('renders RAPBM budget absorption card with active metrics and null fallback state', async () => {
    vi.mocked(dashboardApi.getDashboard).mockResolvedValueOnce({
      ...sampleDashboard,
      activeBudgetAbsorptionPercent: 68.5,
      overBudgetCategoriesCount: 2,
    })

    const activeWrapper = renderDashboard()
    await flushPromises()
    const activeCard = activeWrapper.get(
      '[data-testid="dashboard-budget-card"]',
    )
    expect(activeCard.text()).toContain('68,5%')
    expect(activeCard.text()).toContain('2')
    activeWrapper.unmount()

    vi.mocked(dashboardApi.getDashboard).mockResolvedValueOnce({
      ...sampleDashboard,
      activeBudgetAbsorptionPercent: null,
      overBudgetCategoriesCount: 0,
    })

    const emptyWrapper = renderDashboard()
    await flushPromises()
    const emptyCard = emptyWrapper.get('[data-testid="dashboard-budget-card"]')
    expect(emptyCard.text()).toContain('Belum ada RAPBM aktif')
    emptyWrapper.unmount()
  })
})
