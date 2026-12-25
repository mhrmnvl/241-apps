// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { feeConfigsApi } from '../../fee-configs/api/feeConfigsApi'
import { fundsApi } from '../../settings/api/fundsApi'
import { referencesApi } from '../../shared/api/referencesApi'
import { pageOf } from '@/features/finance/shared/testing/pageOf'
import { billsApi } from '../api/billsApi'
import BillsView from './BillsView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))
const pushMock = vi.hoisted(() => vi.fn())

vi.mock('vue-router', () => ({
  useRouter: () => ({ push: pushMock }),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: (code: string) => held.codes.includes(code) }),
}))

vi.mock('../api/billsApi', () => ({
  billsApi: {
    list: vi.fn(),
    getById: vi.fn(),
    issue: vi.fn(),
    bulkSpp: vi.fn(),
    adjust: vi.fn(),
    void: vi.fn(),
  },
}))

vi.mock('../../fee-configs/api/feeConfigsApi', () => ({
  feeConfigsApi: {
    listFeeTypes: vi.fn(),
    listFeePackages: vi.fn(),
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
    listSemesters: vi.fn(),
    listGrades: vi.fn(),
    listClassrooms: vi.fn(),
    searchStudents: vi.fn(),
    searchApplicants: vi.fn(),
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
const selectStub = defineComponent({
  name: 'SelectStub',
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template:
    '<select :value="modelValue ?? \'\'" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="" /><slot /></select>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})
const comboboxStub = defineComponent({
  name: 'AppComboboxStub',
  props: {
    modelValue: String,
    options: Array,
    disabled: Boolean,
    placeholder: String,
    id: String,
  },
  emits: ['update:modelValue'],
  template:
    '<select :id="id" :value="modelValue ?? \'\'" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="">{{ placeholder }}</option><option v-for="opt in options" :key="opt.value" :value="opt.value">{{ opt.label }}</option></select>',
})
const dateInputStub = defineComponent({
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template:
    '<input type="date" :disabled="disabled" :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})
const numberInputStub = defineComponent({
  props: {
    modelValue: [Number, String],
    disabled: Boolean,
    prefix: String,
    thousands: Boolean,
    numeric: Boolean,
  },
  emits: ['update:modelValue'],
  template:
    '<input type="number" :disabled="disabled" :value="modelValue ?? 0" @input="$emit(\'update:modelValue\', Number($event.target.value))" />',
})
const checkboxStub = defineComponent({
  props: { modelValue: Boolean, disabled: Boolean, id: String },
  emits: ['update:modelValue'],
  template:
    '<input type="checkbox" :id="id" :checked="modelValue" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.checked)" />',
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
  AppCombobox: comboboxStub,
  DatePicker: dateInputStub,
  FormattedNumberInput: numberInputStub,
  Checkbox: checkboxStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const sampleBills = [
  {
    id: 'bill-1',
    billNumber: 'INV-202612-0001',
    payerUserId: 'user-stu-1',
    payerKind: 'STUDENT' as const,
    payerNameSnapshot: 'Ahmad Zaki',
    payerCodeSnapshot: '241001',
    admissionApplicationId: null,
    studentId: 'stu-1',
    academicYearId: 'ay-1',
    semesterId: 'sem-1',
    periodYear: 2026,
    periodMonth: 12,
    issueDate: '2026-12-01T00:00:00.000Z',
    dueDate: '2026-12-10T00:00:00.000Z',
    isOpeningBalance: false,
    feePackageId: null,
    totalAmount: 150000,
    waivedAmount: 0,
    writtenOffAmount: 0,
    paidAmount: 0,
    remainingAmount: 150000,
    scheduleStatus: 'RUNNING' as const,
    status: 'OPEN' as const,
    maxInstallmentSemesters: null,
    note: null,
    voidReason: null,
    issueJournalEntryId: 'je-1',
    createdById: 'u-1',
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    items: [],
    adjustments: [],
  },
]

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(BillsView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('BillsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = [
      'finance-bills.read',
      'finance-bills.create',
      'finance-fee-configs.read',
      'finance-reports.read',
    ]
    vi.mocked(billsApi.list).mockResolvedValue({
      data: sampleBills,
      meta: { total: 1, page: 1, limit: 10 },
    })
    vi.mocked(fundsApi.listFunds).mockResolvedValue([
      {
        id: 'fund-spp',
        code: 'SPP',
        name: 'Dana SPP',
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
    vi.mocked(feeConfigsApi.listFeeTypes).mockResolvedValue([
      {
        id: 'ft-spp',
        code: 'SPP_MTS',
        name: 'SPP Bulanan MTs',
        fundId: 'fund-spp',
        categoryId: 'cat-in',
        receivableCoaId: 'coa-1121',
        revenueCoaId: 'coa-4101',
        billingCycle: 'MONTHLY',
        defaultAmount: 150000,
        isActive: true,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
      {
        id: 'ft-ppdb',
        code: 'PENDAFTARAN',
        name: 'Biaya Pendaftaran',
        fundId: 'fund-spp',
        categoryId: 'cat-in',
        receivableCoaId: 'coa-1121',
        revenueCoaId: 'coa-4101',
        billingCycle: 'ONE_TIME',
        defaultAmount: 250000,
        isActive: true,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
    ])
    vi.mocked(feeConfigsApi.listFeePackages).mockResolvedValue([
      {
        id: 'pkg-ppdb',
        code: 'PAKET_PPDB',
        name: 'Paket Daftar Ulang PPDB',
        description: null,
        maxInstallmentSemesters: 4,
        isActive: true,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
        items: [
          {
            id: 'pki-1',
            feePackageId: 'pkg-ppdb',
            feeTypeId: 'ft-ppdb',
            amount: 250000,
            sortOrder: 0,
            createdAt: '2026-12-01T00:00:00.000Z',
            updatedAt: '2026-12-01T00:00:00.000Z',
          },
        ],
      },
    ])
    vi.mocked(referencesApi.listAcademicYears).mockResolvedValue([
      { id: 'ay-1', name: '2026/2027', isActive: true },
      { id: 'ay-2', name: '2027/2028', isActive: false },
    ])
    vi.mocked(referencesApi.listSemesters).mockResolvedValue([
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        academicYearName: '2026/2027',
        typeId: null,
        typeName: 'Ganjil',
        isActive: true,
        startDate: '2026-07-13',
        endDate: '2026-12-19',
        sequence: 1,
      },
      {
        id: 'sem-2',
        academicYearId: 'ay-2',
        academicYearName: '2027/2028',
        typeId: null,
        typeName: 'Genap',
        isActive: false,
        startDate: '2028-01-05',
        endDate: '2028-06-19',
        sequence: 2,
      },
    ])
    vi.mocked(referencesApi.listGrades).mockResolvedValue([
      { id: 'grade-7', level: 7, name: 'Kelas VII' },
    ])
    vi.mocked(referencesApi.listClassrooms).mockResolvedValue([
      {
        id: 'cls-7a',
        code: '7A',
        name: 'VII A',
        gradeId: 'grade-7',
        academicYearId: 'ay-1',
        capacity: 32,
        gradeLevel: 7,
        gradeName: 'Kelas VII',
      },
      {
        id: 'cls-8a',
        code: '8A',
        name: 'VIII A',
        gradeId: 'grade-7',
        academicYearId: 'ay-2',
        capacity: 32,
        gradeLevel: 8,
        gradeName: 'Kelas VIII',
      },
    ])
    vi.mocked(referencesApi.searchStudents).mockResolvedValue(
      pageOf([
        {
          id: 'stu-1',
          userId: 'user-stu-1',
          nis: '241001',
          nisn: '001',
          status: 'ACTIVE',
          gradeId: 'grade-7',
          gradeName: 'Kelas VII',
          fullName: 'Ahmad Zaki',
        },
      ]),
    )
    vi.mocked(referencesApi.searchApplicants).mockResolvedValue(
      pageOf([
        {
          id: 'app-1',
          userId: 'user-app-1',
          registrationNumber: 'PSB-2026-001',
          fullName: 'Bilal Hakim',
          status: 'ACCEPTED',
          waveId: 'w-1',
          waveName: 'Gelombang 1',
          targetGradeId: 'grade-7',
        },
      ]),
    )
  })

  it('lists bills, forwards filter params, resets page to 1 on filter change, and navigates to /bills/:id', async () => {
    const { wrapper } = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('INV-202612-0001')
    expect(wrapper.text()).toContain('Ahmad Zaki')
    expect(wrapper.find('[data-testid="bills-mobile-filter"]').exists()).toBe(
      true,
    )

    await wrapper
      .get('[data-testid="filter-overdue-select"]')
      .setValue('OVERDUE')
    await flushPromises()
    expect(billsApi.list).toHaveBeenLastCalledWith(
      expect.objectContaining({
        page: 1,
        overdueOnly: true,
      }),
    )

    await wrapper
      .get('[data-testid="filter-opening-balance-select"]')
      .setValue('OPENING')
    await flushPromises()
    expect(billsApi.list).toHaveBeenLastCalledWith(
      expect.objectContaining({
        page: 1,
        isOpeningBalance: true,
      }),
    )

    const detailButton = wrapper.get(
      '[data-testid="bill-detail-button-bill-1"]',
    )
    await detailButton.trigger('click')
    expect(pushMock).toHaveBeenCalledWith('/bills/bill-1')
    wrapper.unmount()
  })

  it('issues an individual/PPDB package/opening-balance bill with STUDENT vs APPLICANT lookup and invalidates ledger caches', async () => {
    vi.mocked(billsApi.issue).mockResolvedValue({
      ...sampleBills[0],
      id: 'bill-new',
      billNumber: 'INV-202612-0002',
    })

    const { wrapper, invalidateSpy } = mountView()
    await flushPromises()

    await wrapper.get('[data-testid="issue-bill-button"]').trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="issue-bill-dialog"]')
    await dialog.get('[data-testid="issue-payer-applicant"]').trigger('click')
    await flushPromises()

    const payerSelect = dialog.get('[data-testid="issue-payer-select"]')
    expect(payerSelect.text()).toContain('Bilal Hakim')
    expect(payerSelect.text()).not.toContain('Ahmad Zaki')
    await payerSelect.setValue('user-app-1')

    await dialog.get('[data-testid="issue-mode-fee-package"]').trigger('click')
    await flushPromises()
    await dialog
      .get('[data-testid="issue-fee-package-select"]')
      .setValue('pkg-ppdb')
    await dialog
      .get('[data-testid="issue-academic-year-select"]')
      .setValue('ay-1')
    await dialog
      .get('[data-testid="issue-opening-balance-checkbox"]')
      .setValue(true)
    await flushPromises()

    expect(dialog.get('[data-testid="opening-balance-note"]').text()).toContain(
      '3101',
    )

    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(billsApi.issue).toHaveBeenCalledWith(
      expect.objectContaining({
        payerKind: 'APPLICANT',
        payerUserId: 'user-app-1',
        feePackageId: 'pkg-ppdb',
        academicYearId: 'ay-1',
        isOpeningBalance: true,
      }),
    )
    for (const key of [
      ['finance', 'bills'],
      ['finance', 'dashboard'],
      ['finance', 'accounts'],
      ['finance', 'journals'],
    ]) {
      expect(invalidateSpy).toHaveBeenCalledWith({ queryKey: key })
    }
    wrapper.unmount()
  })

  it('runs Bulk SPP Wizard restricted to MONTHLY fee types and displays createdCount/skippedCount result', async () => {
    vi.mocked(billsApi.bulkSpp).mockResolvedValue({
      createdCount: 24,
      skippedCount: 3,
      bills: [],
    })

    const { wrapper } = mountView()
    await flushPromises()

    await wrapper.get('[data-testid="bulk-spp-button"]').trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="bulk-spp-dialog"]')
    const feeSelect = dialog.get('[data-testid="bulk-spp-fee-type-select"]')
    expect(feeSelect.text()).toContain('SPP Bulanan MTs')
    expect(feeSelect.text()).not.toContain('Biaya Pendaftaran')

    await feeSelect.setValue('ft-spp')
    await dialog
      .get('[data-testid="bulk-spp-academic-year-select"]')
      .setValue('ay-1')
    await dialog.get('[data-testid="bulk-target-grade"]').trigger('click')
    await flushPromises()
    await dialog
      .get('[data-testid="bulk-spp-grade-select"]')
      .setValue('grade-7')

    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(billsApi.bulkSpp).toHaveBeenCalledWith(
      expect.objectContaining({
        feeTypeId: 'ft-spp',
        academicYearId: 'ay-1',
        gradeId: 'grade-7',
      }),
    )
    const result = dialog.get('[data-testid="bulk-spp-result"]')
    expect(result.text()).toContain('24')
    expect(result.text()).toContain('3')
    wrapper.unmount()
  })

  it('hides write actions without finance-bills.create and blocks list query without finance-bills.read', async () => {
    held.codes = ['finance-bills.create']
    const { wrapper } = mountView()
    await flushPromises()

    expect(billsApi.list).not.toHaveBeenCalled()
    expect(wrapper.find('[data-testid="bills-no-read-alert"]').exists()).toBe(
      true,
    )
    expect(wrapper.find('[data-testid="issue-bill-button"]').exists()).toBe(
      true,
    )
    wrapper.unmount()

    held.codes = ['finance-bills.read']
    const readOnly = mountView()
    await flushPromises()
    expect(
      readOnly.wrapper.find('[data-testid="issue-bill-button"]').exists(),
    ).toBe(false)
    expect(
      readOnly.wrapper.find('[data-testid="bulk-spp-button"]').exists(),
    ).toBe(false)
    readOnly.wrapper.unmount()
  })

  it('clears stale periodMonth/periodYear across non-MONTHLY and FEE_PACKAGE switches and synchronously clears semester/classroom on academicYearId change', async () => {
    vi.mocked(billsApi.issue).mockResolvedValue({
      ...sampleBills[0],
      id: 'bill-one-time',
    })
    vi.mocked(billsApi.bulkSpp).mockResolvedValue({
      createdCount: 5,
      skippedCount: 0,
      bills: [],
    })

    const { wrapper } = mountView()
    await flushPromises()

    await wrapper.get('[data-testid="issue-bill-button"]').trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="issue-bill-dialog"]')
    await dialog
      .get('[data-testid="issue-payer-select"]')
      .setValue('user-stu-1')
    await dialog.get('[data-testid="issue-fee-type-select"]').setValue('ft-spp')
    await flushPromises()
    expect(
      (
        dialog.get('[data-testid="issue-period-month-select"]')
          .element as HTMLSelectElement
      ).value,
    ).not.toBe('NONE')

    await dialog
      .get('[data-testid="issue-fee-type-select"]')
      .setValue('ft-ppdb')
    await flushPromises()
    expect(
      (
        dialog.get('[data-testid="issue-period-month-select"]')
          .element as HTMLSelectElement
      ).value,
    ).toBe('NONE')

    await dialog.get('[data-testid="issue-semester-select"]').setValue('sem-1')
    await dialog
      .get('[data-testid="issue-academic-year-select"]')
      .setValue('ay-2')
    await flushPromises()
    expect(
      (
        dialog.get('[data-testid="issue-semester-select"]')
          .element as HTMLSelectElement
      ).value,
    ).toBe('NONE')

    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(billsApi.issue).toHaveBeenLastCalledWith(
      expect.objectContaining({
        feeTypeId: 'ft-ppdb',
        academicYearId: 'ay-2',
        semesterId: null,
        periodMonth: null,
        periodYear: null,
      }),
    )

    await wrapper.get('[data-testid="issue-bill-button"]').trigger('click')
    await flushPromises()
    const pkgDialog = wrapper.get('[data-testid="issue-bill-dialog"]')
    await pkgDialog
      .get('[data-testid="issue-payer-select"]')
      .setValue('user-stu-1')
    await pkgDialog
      .get('[data-testid="issue-fee-type-select"]')
      .setValue('ft-spp')
    await flushPromises()
    await pkgDialog
      .get('[data-testid="issue-mode-fee-package"]')
      .trigger('click')
    await flushPromises()
    expect(
      pkgDialog.find('[data-testid="issue-period-month-select"]').exists(),
    ).toBe(false)
    await pkgDialog
      .get('[data-testid="issue-fee-package-select"]')
      .setValue('pkg-ppdb')
    await pkgDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(billsApi.issue).toHaveBeenLastCalledWith(
      expect.objectContaining({
        feePackageId: 'pkg-ppdb',
        periodMonth: null,
        periodYear: null,
      }),
    )

    await wrapper.get('[data-testid="bulk-spp-button"]').trigger('click')
    await flushPromises()
    const bulkDialog = wrapper.get('[data-testid="bulk-spp-dialog"]')
    await bulkDialog
      .get('[data-testid="bulk-spp-semester-select"]')
      .setValue('sem-1')
    await bulkDialog
      .get('[data-testid="bulk-target-classroom"]')
      .trigger('click')
    await flushPromises()
    await bulkDialog
      .get('[data-testid="bulk-spp-classroom-select"]')
      .setValue('cls-7a')
    await bulkDialog
      .get('[data-testid="bulk-spp-academic-year-select"]')
      .setValue('ay-2')
    await flushPromises()
    expect(
      (
        bulkDialog.get('[data-testid="bulk-spp-semester-select"]')
          .element as HTMLSelectElement
      ).value,
    ).toBe('NONE')
    expect(
      (
        bulkDialog.get('[data-testid="bulk-spp-classroom-select"]')
          .element as HTMLSelectElement
      ).value,
    ).toBe('')
    wrapper.unmount()
  })
})
