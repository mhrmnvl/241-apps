// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { billsApi } from '../../bills/api/billsApi'
import { feeConfigsApi } from '../../fee-configs/api/feeConfigsApi'
import { fundsApi } from '../../settings/api/fundsApi'
import { referencesApi } from '../../shared/api/referencesApi'
import { pageOf } from '@/test/pageOf'
import { reportsApi } from '../api/reportsApi'
import ArrearsReportView from './ArrearsReportView.vue'

const held = vi.hoisted(() => ({
  codes: ['finance-reports.read', 'finance-reports.export'],
}))
const routerPush = vi.hoisted(() => vi.fn())
const routeQuery = vi.hoisted<{ current: Record<string, string> }>(() => ({
  current: {},
}))

vi.mock('vue-router', () => ({
  useRoute: () => ({ query: routeQuery.current }),
  useRouter: () => ({ push: routerPush }),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: (code: string) => held.codes.includes(code) }),
}))

vi.mock('../api/reportsApi', () => ({
  reportsApi: {
    getArrears: vi.fn(),
    getStudentBills: vi.fn(),
    exportReport: vi.fn(),
    getLetterhead: vi.fn(),
    listAcademicYears: vi.fn(),
    listSemesters: vi.fn(),
  },
}))

vi.mock('../../settings/api/fundsApi', () => ({
  fundsApi: {
    listFunds: vi.fn(),
  },
}))

vi.mock('../../shared/api/referencesApi', () => ({
  referencesApi: {
    listAcademicYears: vi.fn(),
    searchStudents: vi.fn(),
  },
}))

vi.mock('../../bills/api/billsApi', () => ({
  billsApi: {
    list: vi.fn(),
  },
}))

vi.mock('../../fee-configs/api/feeConfigsApi', () => ({
  feeConfigsApi: {
    listFeeTypes: vi.fn(),
  },
}))

vi.mock('vue-sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn(), warning: vi.fn() },
}))

const passthrough = defineComponent({ template: '<div><slot /></div>' })
const dialogStub = defineComponent({
  props: { open: Boolean },
  emits: ['update:open'],
  template: '<div v-if="open"><slot /></div>',
})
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

const stubs = {
  Dialog: dialogStub,
  DialogContent: passthrough,
  DialogHeader: passthrough,
  DialogTitle: passthrough,
  DialogDescription: passthrough,
  DialogBody: passthrough,
  DialogFooter: passthrough,
  Select: selectStub,
  SelectTrigger: passthrough,
  SelectValue: passthrough,
  SelectContent: passthrough,
  SelectItem: selectItemStub,
  DatePicker: datePickerStub,
}

const sampleArrearsItems = Array.from({ length: 60 }, (_, idx) => ({
  payerUserId: `user-${idx + 1}`,
  payerKind: idx === 11 ? ('APPLICANT' as const) : ('STUDENT' as const),
  payerName: idx === 0 ? 'Ahmad Fauzan' : `Siswa Ke-${idx + 1}`,
  payerCode: `241${String(idx + 1).padStart(3, '0')}`,
  nis: idx === 11 ? null : `241${String(idx + 1).padStart(3, '0')}`,
  gradeName: idx === 11 ? null : 'VII-A',
  registrationNumber: idx === 11 ? 'PSB-001' : null,
  waveName: idx === 11 ? 'Gelombang 1' : null,
  studentStatus: idx === 11 ? null : ('ACTIVE' as const),
  openBillCount: 2,
  runningInstallmentRemaining: 500000,
  overdueAmount: idx === 0 ? 150000 : 0,
  totalRemaining: idx === 0 ? 650000 : 500000,
}))

function sampleBill(id = 'bill-1') {
  return {
    id,
    billNumber: 'INV-202611-0001',
    payerUserId: 'user-1',
    payerKind: 'STUDENT' as const,
    payerNameSnapshot: 'Ahmad Fauzan',
    payerCodeSnapshot: '241001',
    studentId: 'stu-1',
    admissionApplicationId: null,
    feePackageId: null,
    academicYearId: 'ay-1',
    semesterId: null,
    periodMonth: 11,
    periodYear: 2026,
    issueDate: '2026-11-01T00:00:00.000Z',
    dueDate: '2026-11-10T00:00:00.000Z',
    maxInstallmentSemesters: null,
    isOpeningBalance: false,
    totalAmount: 150000,
    paidAmount: 75000,
    waivedAmount: 0,
    writtenOffAmount: 0,
    remainingAmount: 75000,
    scheduleStatus: 'RUNNING' as const,
    status: 'PARTIAL' as const,
    voidReason: null,
    note: null,
    createdById: 'tu-1',
    issueJournalEntryId: null,
    createdAt: '2026-11-01T00:00:00.000Z',
    updatedAt: '2026-11-01T00:00:00.000Z',
    adjustments: [],
    items: [
      {
        id: 'item-1',
        billId: id,
        payerUserId: 'user-1',
        feeTypeId: 'ft-spp',
        fundId: 'fund-spp',
        categoryId: 'cat-1',
        receivableCoaId: 'coa-1',
        revenueCoaId: 'coa-2',
        description: 'SPP November 2026',
        periodMonth: 11,
        periodYear: 2026,
        amount: 150000,
        waivedAmount: 0,
        writtenOffAmount: 0,
        paidAmount: 75000,
        remainingAmount: 75000,
        isVoided: false,
        createdAt: '2026-11-01T00:00:00.000Z',
        updatedAt: '2026-11-01T00:00:00.000Z',
      },
    ],
  }
}

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(ArrearsReportView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
}

describe('ArrearsReportView', () => {
  const originalPrint = window.print

  beforeEach(() => {
    vi.clearAllMocks()
    routeQuery.current = {}
    document.body.className = ''
    held.codes = ['finance-reports.read', 'finance-reports.export']

    vi.mocked(fundsApi.listFunds).mockResolvedValue([
      {
        id: 'fund-spp',
        code: 'SPP',
        name: 'SPP & Operasional',
        restriction: 'UNRESTRICTED',
        kind: 'OPERATIONAL',
        description: null,
        isSystem: false,
        isActive: true,
        sortOrder: 1,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
        cashBalance: 1000000,
      },
    ])
    vi.mocked(reportsApi.getLetterhead).mockResolvedValue({
      name: 'MTs Persis 241 Al-Ikhlash',
      address: 'Garut',
      npsn: '20277777',
      nsm: '121232050001',
    })
    vi.mocked(reportsApi.listAcademicYears).mockResolvedValue([
      { id: 'ay-1', name: '2026/2027', isActive: true },
    ])
    vi.mocked(reportsApi.listSemesters).mockResolvedValue([])
    vi.mocked(referencesApi.listAcademicYears).mockResolvedValue([
      { id: 'ay-1', name: '2026/2027', isActive: true },
    ])
    vi.mocked(referencesApi.searchStudents).mockResolvedValue(
      pageOf([
        {
          id: 'stu-1',
          userId: 'user-1',
          nis: '241001',
          nisn: '001',
          status: 'ACTIVE',
          gradeId: 'grade-7',
          gradeName: 'VII-A',
          fullName: 'Ahmad Fauzan',
        },
      ]),
    )
    vi.mocked(feeConfigsApi.listFeeTypes).mockResolvedValue([])
    vi.mocked(billsApi.list).mockResolvedValue({
      data: [],
      meta: { total: 0, page: 1, limit: 100 },
    })
    vi.mocked(reportsApi.getArrears).mockResolvedValue({
      asOfDate: '2026-12-31',
      totals: {
        payerCount: 12,
        openBillCount: 24,
        runningInstallmentRemaining: 6000000,
        overdueAmount: 150000,
        totalRemaining: 6150000,
      },
      items: sampleArrearsItems,
    })
    vi.mocked(reportsApi.getStudentBills).mockResolvedValue({
      asOfDate: '2026-12-31',
      payerInfo: {
        userId: 'user-1',
        payerKind: 'STUDENT',
        name: 'Ahmad Fauzan',
        payerCode: '241001',
        studentId: 'stu-1',
        admissionApplicationId: null,
        nis: '241001',
        gradeName: 'VII-A',
        registrationNumber: null,
        waveName: null,
      },
      summary: {
        billCount: 2,
        totalBilled: 800000,
        totalPaid: 150000,
        totalWaived: 0,
        totalWrittenOff: 0,
        runningInstallmentRemaining: 500000,
        overdueAmount: 150000,
        totalRemaining: 650000,
      },
      bills: [
        {
          isOverdue: true,
          remainingAmount: 150000,
          bill: {
            ...sampleBill('bill-1'),
            paidAmount: 0,
            remainingAmount: 150000,
            scheduleStatus: 'RUNNING',
            status: 'OPEN',
            items: [],
          },
        },
      ],
      paymentsSummary: {
        postedCount: 1,
        voidedCount: 0,
        totalPostedAmount: 150000,
        payments: [],
      },
    })
  })

  afterEach(() => {
    window.print = originalPrint
  })

  it('renders totals, filters with pagination reset, opens student bills detail modal, prints, and exports Excel', async () => {
    const printSpy = vi.fn()
    window.print = printSpy
    vi.mocked(reportsApi.exportReport).mockResolvedValue(new Blob(['xlsx']))

    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('6.000.000')
    expect(wrapper.text()).toContain('150.000')
    expect(wrapper.text()).toContain('6.150.000')
    expect(wrapper.text()).toContain('Ahmad Fauzan')

    await wrapper
      .get('button[aria-label="Halaman berikutnya"]')
      .trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('2 / 2')

    await wrapper.get('[data-slot="filter-button"]').trigger('click')
    await wrapper
      .get('[data-testid="arrears-payer-kind-filter"]')
      .setValue('STUDENT')
    await wrapper
      .get('[data-testid="arrears-fund-filter"]')
      .setValue('fund-spp')
    await wrapper.get('[data-testid="arrears-year-filter"]').setValue('ay-1')
    await flushPromises()

    expect(wrapper.text()).toContain('1 / 2')
    expect(reportsApi.getArrears).toHaveBeenLastCalledWith(
      expect.objectContaining({
        payerKind: 'STUDENT',
        fundId: 'fund-spp',
        academicYearId: 'ay-1',
      }),
    )

    await wrapper
      .get('[data-testid="arrears-detail-button-user-1"]')
      .trigger('click')
    await flushPromises()
    expect(reportsApi.getStudentBills).toHaveBeenCalledWith(
      'user-1',
      expect.any(Object),
    )
    const detailDialog = wrapper.get('[data-testid="student-bills-dialog"]')
    expect(detailDialog.text()).toContain('INV-202611-0001')
    expect(detailDialog.text()).toContain('650.000')
    expect(
      detailDialog.find('[data-testid="student-monthly-matrix"]').exists(),
    ).toBe(true)
    expect(
      detailDialog
        .get('[data-testid="student-bills-wa-button"]')
        .attributes('href'),
    ).toContain('https://wa.me/')
    expect(
      wrapper
        .get('[data-testid="arrears-wa-button-user-1"]')
        .attributes('href'),
    ).toContain('https://wa.me/')

    await wrapper.get('[data-testid="print-report-button"]').trigger('click')
    expect(printSpy).toHaveBeenCalledTimes(1)
    expect(document.body.classList.contains('printing-report')).toBe(true)

    await wrapper.get('[data-testid="export-report-button"]').trigger('click')
    await flushPromises()
    expect(reportsApi.exportReport).toHaveBeenCalledWith(
      'arrears',
      expect.objectContaining({ payerKind: 'STUDENT' }),
    )

    wrapper.unmount()

    const unhandled = vi.fn()
    window.addEventListener('unhandledrejection', unhandled)
    vi.mocked(reportsApi.exportReport).mockRejectedValueOnce(new Error('fail'))
    held.codes = ['finance-reports.read', 'finance-reports.export']
    const errWrapper = mountView()
    await flushPromises()
    await errWrapper
      .get('[data-testid="export-report-button"]')
      .trigger('click')
    await flushPromises()
    expect(toast.error).toHaveBeenCalledTimes(1)
    expect(unhandled).not.toHaveBeenCalled()
    window.removeEventListener('unhandledrejection', unhandled)
    errWrapper.unmount()

    held.codes = ['finance-reports.read']
    const readOnly = mountView()
    await flushPromises()
    expect(readOnly.find('[data-testid="export-report-button"]').exists()).toBe(
      false,
    )
    readOnly.unmount()
  })

  it('hides stale summary totals and print table on refetch error, disables actions while fetching, and retries via Muat Ulang', async () => {
    held.codes = ['finance-reports.read', 'finance-reports.export']

    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.find('[data-testid="arrears-summary-strip"]').exists()).toBe(
      true,
    )
    expect(wrapper.find('[data-testid="arrears-print-table"]').exists()).toBe(
      true,
    )

    let rejectRefetch: ((err: Error) => void) | undefined
    const pendingRefetch = new Promise<never>((_resolve, reject) => {
      rejectRefetch = reject
    })
    vi.mocked(reportsApi.getArrears).mockReturnValueOnce(pendingRefetch)

    await wrapper.get('[data-slot="filter-button"]').trigger('click')
    await wrapper
      .get('[data-testid="arrears-payer-kind-filter"]')
      .setValue('APPLICANT')
    await flushPromises()

    expect(
      (
        wrapper.get('[data-testid="print-report-button"]')
          .element as HTMLButtonElement
      ).disabled,
    ).toBe(true)
    expect(
      (
        wrapper.get('[data-testid="export-report-button"]')
          .element as HTMLButtonElement
      ).disabled,
    ).toBe(true)

    rejectRefetch?.(new Error('refetch failed'))
    await flushPromises()

    expect(wrapper.find('[role="alert"]').exists()).toBe(true)
    expect(wrapper.find('[data-testid="arrears-summary-strip"]').exists()).toBe(
      false,
    )
    expect(wrapper.find('[data-testid="arrears-print-table"]').exists()).toBe(
      false,
    )

    await wrapper.get('[data-testid="arrears-retry"] button').trigger('click')
    await flushPromises()

    expect(
      wrapper.get('[data-testid="arrears-summary-strip"]').text(),
    ).toContain('6.150.000')
    expect(wrapper.find('[data-testid="arrears-print-table"]').exists()).toBe(
      true,
    )
    wrapper.unmount()
  })

  it('routes 1-click Bayar action to PaymentFormView and renders Rekap Progres tables via limit=100 paginated recap', async () => {
    held.codes = [
      'finance-reports.read',
      'finance-bills.read',
      'finance-payments.create',
      'finance-fee-configs.read',
    ]
    vi.mocked(feeConfigsApi.listFeeTypes).mockResolvedValue([
      {
        id: 'ft-spp',
        code: 'SPP',
        name: 'SPP Bulanan',
        fundId: 'fund-spp',
        categoryId: 'cat-1',
        receivableCoaId: 'coa-1',
        revenueCoaId: 'coa-2',
        billingCycle: 'MONTHLY',
        defaultAmount: 150000,
        isActive: true,
        createdAt: '2026-07-01T00:00:00.000Z',
        updatedAt: '2026-07-01T00:00:00.000Z',
      },
    ])
    vi.mocked(billsApi.list).mockResolvedValue({
      data: [sampleBill('bill-1')],
      meta: { total: 1, page: 1, limit: 100 },
    })

    const wrapper = mountView()
    await flushPromises()

    await wrapper
      .get('[data-testid="arrears-pay-button-user-1"]')
      .trigger('click')
    expect(routerPush).toHaveBeenCalledWith({
      name: 'finance-payments-new',
      query: { payerUserId: 'user-1', payerKind: 'STUDENT' },
    })

    const progressTab = wrapper
      .findAll('[role="tab"]')
      .find((tab) => tab.text().includes('Rekap Progres'))
    if (!progressTab) throw new Error('Progress tab missing')
    await progressTab.trigger('mousedown')
    await progressTab.trigger('click')
    await flushPromises()

    expect(billsApi.list).toHaveBeenCalledWith(
      expect.objectContaining({ page: 1, limit: 100 }),
    )
    expect(
      wrapper.get('[data-testid="grade-progress-table"]').text(),
    ).toContain('VII-A')
    expect(
      wrapper.get('[data-testid="grade-progress-table"]').text(),
    ).toContain('50%')
    expect(
      wrapper.get('[data-testid="feetype-progress-table"]').text(),
    ).toContain('SPP - SPP Bulanan')
    expect(
      wrapper.find('[data-testid="arrears-progress-truncated-alert"]').exists(),
    ).toBe(false)
    wrapper.unmount()
  })

  it('shows non-blocking Indonesian truncation notice in Rekap Progres when total bills exceed 5000', async () => {
    held.codes = ['finance-reports.read', 'finance-bills.read']
    vi.mocked(billsApi.list).mockImplementation((query) => {
      const page = query?.page ?? 1
      return Promise.resolve({
        data: Array.from({ length: 100 }, (_, i) =>
          sampleBill(`bill-${page}-${i}`),
        ),
        meta: { total: 5200, page, limit: 100 },
      })
    })

    const wrapper = mountView()
    await flushPromises()

    const progressTab = wrapper
      .findAll('[role="tab"]')
      .find((tab) => tab.text().includes('Rekap Progres'))
    if (!progressTab) throw new Error('Progress tab missing')
    await progressTab.trigger('mousedown')
    await progressTab.trigger('click')
    await flushPromises()

    const alert = await vi.waitFor(() =>
      wrapper.get('[data-testid="arrears-progress-truncated-alert"]'),
    )
    expect(alert.text()).toContain('5.000')
    expect(alert.text()).toContain('5.200')
    wrapper.unmount()
  })

  it('initializes studentStatus filter from route query ?studentStatus=GRADUATED and passes it to getArrears', async () => {
    routeQuery.current = { studentStatus: 'GRADUATED' }

    const wrapper = mountView()
    await flushPromises()

    expect(reportsApi.getArrears).toHaveBeenCalledWith(
      expect.objectContaining({ studentStatus: 'GRADUATED' }),
    )
    await wrapper.get('[data-slot="filter-button"]').trigger('click')
    const statusSelect = wrapper.get(
      '[data-testid="arrears-student-status-filter"]',
    )
    expect((statusSelect.element as HTMLSelectElement).value).toBe('GRADUATED')

    await statusSelect.setValue('ACTIVE')
    await flushPromises()
    expect(reportsApi.getArrears).toHaveBeenLastCalledWith(
      expect.objectContaining({ studentStatus: 'ACTIVE' }),
    )
    wrapper.unmount()
  })
})
