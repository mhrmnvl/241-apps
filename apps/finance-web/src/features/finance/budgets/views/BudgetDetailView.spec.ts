// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { fundsApi } from '../../settings/api/fundsApi'
import { reportsApi } from '../../reports/api/reportsApi'
import { referencesApi } from '../../shared/api/referencesApi'
import { budgetsApi } from '../api/budgetsApi'
import BudgetDetailView from './BudgetDetailView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))
const pushMock = vi.hoisted(() => vi.fn())
const routeParams = vi.hoisted(() => ({ id: 'plan-1' }))

vi.mock('vue-router', () => ({
  useRoute: () => ({ params: routeParams }),
  useRouter: () => ({ push: pushMock }),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/budgetsApi', () => ({
  budgetsApi: {
    getById: vi.fn(),
    getRealization: vi.fn(),
    exportRealization: vi.fn(),
    update: vi.fn(),
    approve: vi.fn(),
    revise: vi.fn(),
  },
}))

vi.mock('../../settings/api/fundsApi', () => ({
  fundsApi: {
    listFunds: vi.fn(),
    listAllCategories: vi.fn(),
  },
}))

vi.mock('../../reports/api/reportsApi', () => ({
  reportsApi: {
    getLetterhead: vi.fn(),
  },
}))

vi.mock('../../shared/api/referencesApi', () => ({
  referencesApi: {
    listAcademicYears: vi.fn(),
  },
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const dialogStub = defineComponent({
  props: { open: Boolean },
  emits: ['update:open'],
  template: '<div v-if="open"><slot /></div>',
})

const stubs = {
  Dialog: dialogStub,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  AlertDialog: dialogStub,
  AlertDialogContent: passthrough,
  AlertDialogHeader: passthrough,
  AlertDialogTitle: passthrough,
  AlertDialogDescription: passthrough,
  AlertDialogFooter: passthrough,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const samplePlan = {
  id: 'plan-1',
  academicYearId: 'ay-1',
  name: 'RAPBM Tahun Ajaran 2026/2027',
  startDate: '2026-07-01T00:00:00.000Z',
  endDate: '2027-06-30T00:00:00.000Z',
  version: 1,
  status: 'APPROVED' as const,
  approvedBy: 'u-1',
  approvedAt: '2026-07-02T00:00:00.000Z',
  createdBy: 'u-1',
  createdAt: '2026-07-01T00:00:00.000Z',
  updatedAt: '2026-07-02T00:00:00.000Z',
  totalPlannedInflow: 1500000,
  totalPlannedOutflow: 300000,
  lines: [
    {
      id: 'line-in',
      budgetPlanId: 'plan-1',
      fundId: 'fund-ppdb',
      fundCode: 'PPDB',
      fundName: 'Dana PPDB',
      categoryId: 'cat-ppdb',
      categoryCode: 'PPDB_DAFTAR',
      categoryName: 'Pendaftaran PPDB',
      direction: 'INFLOW' as const,
      plannedAmount: 1500000,
      note: null,
      createdAt: '2026-07-01T00:00:00.000Z',
      updatedAt: '2026-07-01T00:00:00.000Z',
    },
    {
      id: 'line-out',
      budgetPlanId: 'plan-1',
      fundId: 'fund-spp',
      fundCode: 'SPP',
      fundName: 'SPP & Operasional',
      categoryId: 'cat-atk',
      categoryCode: 'ATK',
      categoryName: 'Pembelian ATK',
      direction: 'OUTFLOW' as const,
      plannedAmount: 300000,
      note: null,
      createdAt: '2026-07-01T00:00:00.000Z',
      updatedAt: '2026-07-01T00:00:00.000Z',
    },
  ],
}

const sampleRealization = {
  id: 'plan-1',
  academicYearId: 'ay-1',
  name: 'RAPBM Tahun Ajaran 2026/2027',
  startDate: '2026-07-01T00:00:00.000Z',
  endDate: '2027-06-30T00:00:00.000Z',
  version: 1,
  status: 'APPROVED' as const,
  lines: [
    {
      lineId: 'line-in',
      fundId: 'fund-ppdb',
      fundCode: 'PPDB',
      fundName: 'Dana PPDB',
      categoryId: 'cat-ppdb',
      categoryCode: 'PPDB_DAFTAR',
      categoryName: 'Pendaftaran PPDB',
      direction: 'INFLOW' as const,
      plannedAmount: 1500000,
      realizedAmount: 900000,
      remainingAmount: 600000,
      absorptionPercent: 60,
      isOverBudget: false,
      isBudgeted: true,
      note: null,
    },
    {
      lineId: 'line-out',
      fundId: 'fund-spp',
      fundCode: 'SPP',
      fundName: 'SPP & Operasional',
      categoryId: 'cat-atk',
      categoryCode: 'ATK',
      categoryName: 'Pembelian ATK',
      direction: 'OUTFLOW' as const,
      plannedAmount: 300000,
      realizedAmount: 420000,
      remainingAmount: -120000,
      absorptionPercent: 140,
      isOverBudget: true,
      isBudgeted: true,
      note: null,
    },
  ],
  unbudgetedLines: [
    {
      lineId: null,
      fundId: 'fund-spp',
      fundCode: 'SPP',
      fundName: 'SPP & Operasional',
      categoryId: 'cat-extra',
      categoryCode: 'EXTRA',
      categoryName: 'Kegiatan Mendadak',
      direction: 'OUTFLOW' as const,
      plannedAmount: 0,
      realizedAmount: 175000,
      remainingAmount: -175000,
      absorptionPercent: null,
      isOverBudget: false,
      isBudgeted: false,
      note: null,
    },
  ],
  totals: {
    plannedInflow: 1500000,
    realizedInflow: 900000,
    unbudgetedInflow: 0,
    totalInflowRealized: 900000,
    inflowRealizationPercent: 60,
    plannedOutflow: 300000,
    realizedOutflow: 420000,
    unbudgetedOutflow: 175000,
    totalOutflowRealized: 595000,
    outflowAbsorptionPercent: 140,
    overBudgetCategoriesCount: 1,
  },
}

function mountDetail() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(BudgetDetailView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
}

describe('BudgetDetailView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    routeParams.id = 'plan-1'
    held.codes = ['finance-budgets.read', 'finance-reports.export']
    vi.mocked(budgetsApi.getById).mockResolvedValue(samplePlan)
    vi.mocked(budgetsApi.getRealization).mockResolvedValue(sampleRealization)
    vi.mocked(fundsApi.listFunds).mockResolvedValue([])
    vi.mocked(fundsApi.listAllCategories).mockResolvedValue([])
    vi.mocked(referencesApi.listAcademicYears).mockResolvedValue([
      { id: 'ay-1', name: '2026/2027', isActive: true },
    ])
    vi.mocked(reportsApi.getLetterhead).mockRejectedValue(
      new Error('no letterhead'),
    )
  })

  it('displays grouped INFLOW (cash-basis) and OUTFLOW realization, over-budget badge, unbudgetedLines table, and gates Excel export on both permissions', async () => {
    vi.mocked(budgetsApi.exportRealization).mockResolvedValue(
      new Blob(['xlsx-bytes']),
    )
    URL.createObjectURL = vi.fn(() => 'blob:rapbm')
    URL.revokeObjectURL = vi.fn()

    const wrapper = mountDetail()
    await flushPromises()

    const inflowSection = wrapper.get('[data-testid="budget-inflow-section"]')
    expect(inflowSection.text()).toContain('berbasis kas')
    expect(inflowSection.text()).toContain('Pendaftaran PPDB')
    expect(inflowSection.text()).toContain('900.000')

    const outflowSection = wrapper.get('[data-testid="budget-outflow-section"]')
    expect(outflowSection.text()).toContain('Pembelian ATK')
    expect(outflowSection.text()).toContain('420.000')
    expect(outflowSection.text()).toContain('Melebihi Pagu')

    const unbudgetedSection = wrapper.get(
      '[data-testid="budget-unbudgeted-section"]',
    )
    expect(unbudgetedSection.text()).toContain('Kegiatan Mendadak')
    expect(unbudgetedSection.text()).toContain('175.000')

    const summaryCards = wrapper.get('[data-testid="budget-summary-cards"]')
    expect(summaryCards.text()).toContain('900.000')
    expect(summaryCards.text()).toContain('595.000')

    const printSheet = wrapper.get('[data-testid="budget-print-sheet"]')
    const printFooter = printSheet.get('tfoot')
    const footerRows = printFooter.findAll('tr')
    expect(footerRows).toHaveLength(6)

    const cellTexts = (rowIndex: number) =>
      footerRows[rowIndex].findAll('td').map((cell) => cell.text().trim())

    const inflowBudgeted = cellTexts(0)
    expect(inflowBudgeted[0]).toBe('Total Pemasukan Dianggarkan')
    expect(inflowBudgeted[1]).toContain('1.500.000')
    expect(inflowBudgeted[2]).toContain('900.000')
    expect(inflowBudgeted[3]).toContain('600.000')
    expect(inflowBudgeted[4]).toBe('60%')

    const inflowNonPagu = cellTexts(1)
    expect(inflowNonPagu[0]).toBe('Pemasukan Non-Pagu')
    expect(inflowNonPagu[1]).toBe('-')
    expect(inflowNonPagu[2]).toContain('0')
    expect(inflowNonPagu[3]).toBe('-')
    expect(inflowNonPagu[4]).toBe('-')

    const inflowTotal = cellTexts(2)
    expect(inflowTotal[0]).toBe('Total Realisasi Pemasukan')
    expect(inflowTotal[1]).toContain('1.500.000')
    expect(inflowTotal[2]).toContain('900.000')
    expect(inflowTotal[3]).toContain('600.000')
    expect(inflowTotal[4]).toBe('60%')

    const outflowBudgeted = cellTexts(3)
    expect(outflowBudgeted[0]).toBe('Total Pengeluaran Dianggarkan')
    expect(outflowBudgeted[1]).toContain('300.000')
    expect(outflowBudgeted[2]).toContain('420.000')
    expect(outflowBudgeted[3]).toContain('120.000')
    expect(outflowBudgeted[4]).toBe('140%')

    const outflowNonPagu = cellTexts(4)
    expect(outflowNonPagu[0]).toBe('Pengeluaran Non-Pagu')
    expect(outflowNonPagu[1]).toBe('-')
    expect(outflowNonPagu[2]).toContain('175.000')
    expect(outflowNonPagu[3]).toBe('-')
    expect(outflowNonPagu[4]).toBe('-')

    const outflowTotal = cellTexts(5)
    expect(outflowTotal[0]).toBe('Total Realisasi Pengeluaran')
    expect(outflowTotal[1]).toContain('300.000')
    expect(outflowTotal[2]).toContain('595.000')
    expect(outflowTotal[3]).toContain('295.000')
    expect(outflowTotal[4]).toBe('198,33%')

    await wrapper
      .get('[aria-label="Kembali ke Anggaran RAPBM"]')
      .trigger('click')
    expect(pushMock).toHaveBeenCalledWith('/budgets')

    expect(wrapper.find('[data-testid="budget-revise-button"]').exists()).toBe(
      false,
    )

    const exportBtn = wrapper.get(
      '[data-testid="export-budget-realization-button"]',
    )
    await exportBtn.trigger('click')
    await flushPromises()
    expect(budgetsApi.exportRealization).toHaveBeenCalledWith('plan-1')
    wrapper.unmount()

    held.codes = ['finance-budgets.read']
    const withoutExport = mountDetail()
    await flushPromises()
    expect(
      withoutExport
        .find('[data-testid="export-budget-realization-button"]')
        .exists(),
    ).toBe(false)
    withoutExport.unmount()
  })

  it('supports approve on DRAFT plan and revise on APPROVED plan when authorized', async () => {
    held.codes = [
      'finance-budgets.read',
      'finance-budgets.manage',
      'finance-budgets.approve',
    ]
    vi.mocked(budgetsApi.getById).mockResolvedValueOnce({
      ...samplePlan,
      status: 'DRAFT',
    })
    vi.mocked(budgetsApi.approve).mockResolvedValueOnce({
      ...samplePlan,
      status: 'APPROVED',
    })

    const draftWrapper = mountDetail()
    await flushPromises()
    await draftWrapper
      .get('[data-testid="budget-approve-button"]')
      .trigger('click')
    await flushPromises()
    await draftWrapper
      .get('[data-testid="confirm-approve-budget-button"]')
      .trigger('click')
    await flushPromises()
    expect(budgetsApi.approve).toHaveBeenCalledWith('plan-1')
    draftWrapper.unmount()

    vi.mocked(budgetsApi.getById).mockResolvedValueOnce(samplePlan)
    vi.mocked(budgetsApi.revise).mockResolvedValueOnce({
      ...samplePlan,
      id: 'plan-rev-2',
      version: 2,
      status: 'DRAFT',
    })

    const approvedWrapper = mountDetail()
    await flushPromises()
    await approvedWrapper
      .get('[data-testid="budget-revise-button"]')
      .trigger('click')
    await flushPromises()
    expect(budgetsApi.revise).toHaveBeenCalledWith('plan-1')
    expect(pushMock).toHaveBeenCalledWith('/budgets/plan-rev-2')
    approvedWrapper.unmount()
  })

  it('hides print sheet when realization query fails and keeps BackButton visible', async () => {
    vi.mocked(budgetsApi.getRealization).mockRejectedValueOnce(
      new Error('fail'),
    )
    const wrapper = mountDetail()
    await flushPromises()

    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(
      wrapper.find('[aria-label="Kembali ke Anggaran RAPBM"]').exists(),
    ).toBe(true)
    expect(wrapper.find('[data-testid="budget-print-sheet"]').exists()).toBe(
      false,
    )
    wrapper.unmount()
  })

  it('aligns non-zero unbudgetedInflow in print footer Col 5 (Realisasi) and totals across all 7 columns', async () => {
    vi.mocked(budgetsApi.getRealization).mockResolvedValueOnce({
      ...sampleRealization,
      totals: {
        ...sampleRealization.totals,
        unbudgetedInflow: 50000,
        totalInflowRealized: 950000,
      },
    })
    const wrapper = mountDetail()
    await flushPromises()

    const footerRows = wrapper
      .get('[data-testid="budget-print-sheet"] tfoot')
      .findAll('tr')
    expect(footerRows).toHaveLength(6)

    const inflowNonPaguCells = footerRows[1]
      .findAll('td')
      .map((cell) => cell.text().trim())
    expect(inflowNonPaguCells[1]).toBe('-')
    expect(inflowNonPaguCells[2]).toContain('50.000')
    expect(inflowNonPaguCells[3]).toBe('-')
    expect(inflowNonPaguCells[4]).toBe('-')

    const inflowTotalCells = footerRows[2]
      .findAll('td')
      .map((cell) => cell.text().trim())
    expect(inflowTotalCells[1]).toContain('1.500.000')
    expect(inflowTotalCells[2]).toContain('950.000')
    expect(inflowTotalCells[3]).toContain('550.000')
    expect(inflowTotalCells[4]).toBe('63,33%')
    wrapper.unmount()
  })
})
