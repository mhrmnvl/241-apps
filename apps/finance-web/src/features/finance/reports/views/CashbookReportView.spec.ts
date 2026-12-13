// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { accountsApi } from '../../settings/api/accountsApi'
import { fundsApi } from '../../settings/api/fundsApi'
import { reportsApi } from '../api/reportsApi'
import CashbookReportView from './CashbookReportView.vue'

const held = vi.hoisted(() => ({
  codes: ['finance-reports.read', 'finance-reports.export'],
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/reportsApi', () => ({
  reportsApi: {
    getCashbook: vi.fn(),
    exportReport: vi.fn(),
    getLetterhead: vi.fn(),
    listAcademicYears: vi.fn(),
    listSemesters: vi.fn(),
  },
}))

vi.mock('../../settings/api/accountsApi', () => ({
  accountsApi: {
    listCashAccounts: vi.fn(),
  },
}))

vi.mock('../../settings/api/fundsApi', () => ({
  fundsApi: {
    listFunds: vi.fn(),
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
  props: { modelValue: String },
  emits: ['update:modelValue'],
  template:
    '<select :value="modelValue ?? \'\'" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="" /><slot /></select>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})
const dateRangeStub = defineComponent({
  props: { modelValue: Object, id: String },
  emits: ['update:modelValue'],
  template:
    '<button type="button" data-testid="date-range-trigger" @click="$emit(\'update:modelValue\', { start: \'2026-12-01\', end: \'2026-12-15\' })">Range</button>',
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
  DateRangePicker: dateRangeStub,
}

const sampleEntries = [
  ...Array.from({ length: 10 }, (_, idx) => ({
    journalEntryId: `je-${idx + 1}`,
    entryNumber: `KM-202612-${String(idx + 1).padStart(4, '0')}`,
    entryDate: `2026-12-${String(idx + 1).padStart(2, '0')}`,
    sourceType: 'CASH_INFLOW' as const,
    status: 'POSTED' as const,
    description: `Penerimaan ke-${idx + 1}`,
    cashAccountId: 'ca-1',
    cashAccountCode: 'KAS_TUNAI',
    cashAccountName: 'Kas Tunai Bendahara',
    fundId: 'fund-spp',
    fundCode: 'SPP',
    fundName: 'SPP & Operasional',
    categoryId: 'cat-1',
    categoryCode: 'UANG_SPP',
    categoryName: 'Uang SPP',
    categoryDirection: 'INFLOW' as const,
    categoryScope: 'GENERAL' as const,
    debit: 100000,
    credit: 0,
    runningBalance: 1000000 + (idx + 1) * 100000,
    memo: null,
  })),
  {
    journalEntryId: 'je-transfer-1',
    entryNumber: 'MT-202612-0001',
    entryDate: '2026-12-11',
    sourceType: 'CASH_TRANSFER' as const,
    status: 'POSTED' as const,
    description: 'Mutasi keluar kas tunai',
    cashAccountId: 'ca-1',
    cashAccountCode: 'KAS_TUNAI',
    cashAccountName: 'Kas Tunai Bendahara',
    fundId: null,
    fundCode: null,
    fundName: null,
    categoryId: null,
    categoryCode: null,
    categoryName: null,
    categoryDirection: null,
    categoryScope: null,
    debit: 0,
    credit: 250000,
    runningBalance: 1750000,
    memo: null,
  },
  {
    journalEntryId: 'je-transfer-1',
    entryNumber: 'MT-202612-0001',
    entryDate: '2026-12-11',
    sourceType: 'CASH_TRANSFER' as const,
    status: 'POSTED' as const,
    description: 'Mutasi masuk bank',
    cashAccountId: 'ca-2',
    cashAccountCode: 'BANK_BSI',
    cashAccountName: 'Bank BSI Operasional',
    fundId: null,
    fundCode: null,
    fundName: null,
    categoryId: null,
    categoryCode: null,
    categoryName: null,
    categoryDirection: null,
    categoryScope: null,
    debit: 250000,
    credit: 0,
    runningBalance: 2000000,
    memo: null,
  },
]

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(CashbookReportView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
}

describe('CashbookReportView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    document.body.className = ''
    held.codes = ['finance-reports.read', 'finance-reports.export']
    vi.mocked(accountsApi.listCashAccounts).mockResolvedValue([
      {
        id: 'ca-1',
        code: 'KAS_TUNAI',
        name: 'Kas Tunai Bendahara',
        type: 'CASH',
        bankName: null,
        accountNumber: null,
        accountHolder: null,
        coaAccountId: 'coa-1101',
        isDefault: true,
        isActive: true,
        balance: 2200000,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
    ])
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
        cashBalance: 2200000,
      },
    ])
    vi.mocked(reportsApi.getLetterhead).mockResolvedValue({
      name: 'MTs Persis 241 Al-Ikhlash',
      address: 'Garut, Jawa Barat',
      npsn: '20277777',
      nsm: '121232050001',
    })
    vi.mocked(reportsApi.listAcademicYears).mockResolvedValue([
      { id: 'ay-1', name: '2026/2027', isActive: true },
    ])
    vi.mocked(reportsApi.listSemesters).mockResolvedValue([
      {
        id: 'sem-1',
        academicYearId: 'ay-1',
        academicYearName: '2026/2027',
        sequence: 1,
        typeId: 'type-1',
        typeName: 'Ganjil',
        startDate: '2026-07-13',
        endDate: '2026-12-19',
        isActive: true,
      },
    ])
    vi.mocked(reportsApi.getCashbook).mockResolvedValue({
      fromDate: '2026-12-01',
      toDate: '2026-12-31',
      cashAccountId: null,
      fundId: null,
      openingBalance: 1000000,
      totalDebit: 1200000,
      totalCredit: 0,
      endingBalance: 2200000,
      entries: sampleEntries,
    })
  })

  it('resets pagination to page 1 when filters change and renders running balance', async () => {
    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('1.000.000')
    expect(wrapper.text()).toContain('2.200.000')
    expect(wrapper.text()).toContain('KM-202612-0001')

    await wrapper
      .get('button[aria-label="Halaman berikutnya"]')
      .trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('2 / 2')

    const selects = wrapper.findAll('select')
    const cashSelect = selects[0]
    if (!cashSelect) throw new Error('Cash account select missing')
    await cashSelect.setValue('ca-1')
    await flushPromises()

    expect(wrapper.text()).toContain('1 / 2')
    expect(reportsApi.getCashbook).toHaveBeenLastCalledWith(
      expect.objectContaining({ cashAccountId: 'ca-1' }),
    )

    await wrapper
      .get('button[aria-label="Halaman berikutnya"]')
      .trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('2 / 2')

    await wrapper.get('[data-testid="date-range-trigger"]').trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('1 / 2')
    expect(reportsApi.getCashbook).toHaveBeenLastCalledWith(
      expect.objectContaining({
        fromDate: '2026-12-01',
        toDate: '2026-12-15',
      }),
    )

    wrapper.unmount()
  })

  it('triggers print with printing-report body class, exports Excel via reportsApi, and hides export without permission', async () => {
    const originalPrint = window.print
    const printSpy = vi.fn()
    window.print = printSpy
    vi.mocked(reportsApi.exportReport).mockResolvedValue(new Blob(['xlsx']))

    const wrapper = mountView()
    await flushPromises()

    await wrapper.get('[data-testid="print-report-button"]').trigger('click')
    expect(printSpy).toHaveBeenCalledTimes(1)
    expect(document.body.classList.contains('printing-report')).toBe(true)
    expect(wrapper.text()).toContain('MTs Persis 241 Al-Ikhlash')

    await wrapper.get('[data-testid="export-report-button"]').trigger('click')
    await flushPromises()
    expect(reportsApi.exportReport).toHaveBeenCalledWith(
      'cashbook',
      expect.objectContaining({
        fromDate: expect.any(String),
        toDate: expect.any(String),
      }),
    )

    wrapper.unmount()
    held.codes = ['finance-reports.read']
    const readOnlyWrapper = mountView()
    await flushPromises()
    expect(
      readOnlyWrapper.find('[data-testid="export-report-button"]').exists(),
    ).toBe(false)
    readOnlyWrapper.unmount()
    window.print = originalPrint
  })

  it('renders multi-leg entries without duplicate key warnings, applies semester preset, and handles failed export via toast without unhandled rejection', async () => {
    const warnSpy = vi
      .spyOn(console, 'warn')
      .mockImplementation(() => undefined)
    const unhandled = vi.fn()
    window.addEventListener('unhandledrejection', unhandled)
    vi.mocked(reportsApi.exportReport).mockRejectedValue(
      new Error('Export failed'),
    )

    const wrapper = mountView()
    await flushPromises()

    expect(warnSpy).not.toHaveBeenCalledWith(
      expect.stringContaining('Duplicate keys detected'),
    )

    await wrapper
      .get('button[aria-label="Halaman berikutnya"]')
      .trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('2 / 2')

    const presetSelect = wrapper.get(
      '[data-testid="semester-preset-field"] select',
    )
    await presetSelect.setValue('sem-1')
    await flushPromises()

    expect(wrapper.text()).toContain('1 / 2')
    expect(reportsApi.getCashbook).toHaveBeenLastCalledWith(
      expect.objectContaining({
        fromDate: '2026-07-13',
        toDate: '2026-12-19',
      }),
    )

    await wrapper.get('[data-testid="export-report-button"]').trigger('click')
    await flushPromises()
    expect(toast.error).toHaveBeenCalledTimes(1)
    expect(unhandled).not.toHaveBeenCalled()

    window.removeEventListener('unhandledrejection', unhandled)
    warnSpy.mockRestore()
    wrapper.unmount()
  })
})
