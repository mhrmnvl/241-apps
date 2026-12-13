// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { fundsApi } from '../../settings/api/fundsApi'
import { reportsApi } from '../api/reportsApi'
import FundCashbookReportView from './FundCashbookReportView.vue'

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
    getFundCashbook: vi.fn(),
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
    '<button type="button" data-testid="date-range-trigger" @click="$emit(\'update:modelValue\', { start: \'2026-12-01\', end: \'2026-12-20\' })">Range</button>',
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

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(FundCashbookReportView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
}

describe('FundCashbookReportView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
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
        cashBalance: 1900000,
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
    vi.mocked(reportsApi.getFundCashbook).mockResolvedValue({
      fromDate: '2026-12-01',
      toDate: '2026-12-31',
      fund: {
        id: 'fund-spp',
        code: 'SPP',
        name: 'SPP & Operasional',
        restriction: 'UNRESTRICTED',
        kind: 'OPERATIONAL',
      },
      openingBalance: 2000000,
      totalDebit: 500000,
      totalCredit: 600000,
      endingBalance: 1900000,
      categoryBreakdown: [
        {
          categoryId: 'cat-1',
          categoryCode: 'UANG_SPP',
          categoryName: 'Uang SPP',
          direction: 'INFLOW',
          scope: 'GENERAL',
          debit: 500000,
          credit: 0,
          net: 500000,
        },
        {
          categoryId: 'cat-2',
          categoryCode: 'TRANSPORT_PERJALANAN',
          categoryName: 'Transport Perjalanan',
          direction: 'OUTFLOW',
          scope: 'EXTERNAL',
          debit: 0,
          credit: 600000,
          net: -600000,
        },
      ],
      entries: [
        ...Array.from({ length: 10 }, (_, idx) => ({
          journalEntryId: `je-${idx + 1}`,
          entryNumber: `KM-202612-${String(idx + 1).padStart(4, '0')}`,
          entryDate: '2026-12-02',
          sourceType: 'CASH_INFLOW' as const,
          status: 'POSTED' as const,
          description: `Mutasi Pos ke-${idx + 1}`,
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
          debit: 500000,
          credit: 0,
          runningBalance: 2500000,
          memo: null,
        })),
        {
          journalEntryId: 'je-ft-1',
          entryNumber: 'MT-202612-0002',
          entryDate: '2026-12-03',
          sourceType: 'FUND_TRANSFER' as const,
          status: 'POSTED' as const,
          description: 'Transfer antar pos keluar',
          cashAccountId: 'ca-1',
          cashAccountCode: 'KAS_TUNAI',
          cashAccountName: 'Kas Tunai Bendahara',
          fundId: 'fund-spp',
          fundCode: 'SPP',
          fundName: 'SPP & Operasional',
          categoryId: null,
          categoryCode: null,
          categoryName: null,
          categoryDirection: null,
          categoryScope: null,
          debit: 0,
          credit: 100000,
          runningBalance: 2400000,
          memo: null,
        },
        {
          journalEntryId: 'je-ft-1',
          entryNumber: 'MT-202612-0002',
          entryDate: '2026-12-03',
          sourceType: 'FUND_TRANSFER' as const,
          status: 'POSTED' as const,
          description: 'Transfer antar pos masuk',
          cashAccountId: 'ca-2',
          cashAccountCode: 'BANK_BSI',
          cashAccountName: 'Bank BSI Operasional',
          fundId: 'fund-spp',
          fundCode: 'SPP',
          fundName: 'SPP & Operasional',
          categoryId: null,
          categoryCode: null,
          categoryName: null,
          categoryDirection: null,
          categoryScope: null,
          debit: 100000,
          credit: 0,
          runningBalance: 2500000,
          memo: null,
        },
      ],
    })
  })

  it('loads funds, displays Saldo Awal Pos, categoryBreakdown, entries, and Saldo Akhir Pos', async () => {
    const wrapper = mountView()
    await flushPromises()

    expect(fundsApi.listFunds).toHaveBeenCalledTimes(1)
    expect(wrapper.text()).toContain('Saldo Awal Pos')
    expect(wrapper.text()).toContain('2.000.000')
    expect(wrapper.text()).toContain('Uang SPP')
    expect(wrapper.text()).toContain('Transport Perjalanan')
    expect(wrapper.text()).toContain('Saldo Akhir Pos')
    expect(wrapper.text()).toContain('1.900.000')
    expect(wrapper.text()).toContain('Mutasi Pos ke-1')

    await wrapper
      .get('button[aria-label="Halaman berikutnya"]')
      .trigger('click')
    await flushPromises()
    expect(wrapper.text()).toContain('2 / 2')

    const select = wrapper.find('select')
    await select.setValue('fund-spp')
    await flushPromises()
    expect(wrapper.text()).toContain('1 / 2')
    expect(reportsApi.getFundCashbook).toHaveBeenLastCalledWith(
      expect.objectContaining({ fundId: 'fund-spp' }),
    )

    wrapper.unmount()
  })

  it('exports Excel fund-cashbook and prints with printing-report body class', async () => {
    const originalPrint = window.print
    const printSpy = vi.fn()
    window.print = printSpy
    vi.mocked(reportsApi.exportReport).mockResolvedValue(new Blob(['xlsx']))

    const wrapper = mountView()
    await flushPromises()

    await wrapper.get('[data-testid="export-report-button"]').trigger('click')
    await flushPromises()
    expect(reportsApi.exportReport).toHaveBeenCalledWith(
      'fund-cashbook',
      expect.objectContaining({
        fromDate: expect.any(String),
        toDate: expect.any(String),
      }),
    )

    await wrapper.get('[data-testid="print-report-button"]').trigger('click')
    expect(printSpy).toHaveBeenCalledTimes(1)
    expect(document.body.classList.contains('printing-report')).toBe(true)

    wrapper.unmount()
    window.print = originalPrint
  })

  it('adds no-print on empty categoryBreakdown card, applies semester preset, avoids duplicate key warnings, and handles failed export via toast', async () => {
    const warnSpy = vi
      .spyOn(console, 'warn')
      .mockImplementation(() => undefined)
    const unhandled = vi.fn()
    window.addEventListener('unhandledrejection', unhandled)
    vi.mocked(reportsApi.exportReport).mockRejectedValue(
      new Error('Export failed'),
    )
    vi.mocked(reportsApi.getFundCashbook).mockResolvedValue({
      fromDate: '2026-12-01',
      toDate: '2026-12-31',
      fund: null,
      openingBalance: 0,
      totalDebit: 0,
      totalCredit: 0,
      endingBalance: 0,
      categoryBreakdown: [],
      entries: Array.from({ length: 2 }, () => ({
        journalEntryId: 'je-ft-empty',
        entryNumber: 'MT-202612-0003',
        entryDate: '2026-12-04',
        sourceType: 'FUND_TRANSFER' as const,
        status: 'POSTED' as const,
        description: 'Mutasi pos tanpa kategori',
        cashAccountId: 'ca-1',
        cashAccountCode: 'KAS_TUNAI',
        cashAccountName: 'Kas Tunai Bendahara',
        fundId: 'fund-spp',
        fundCode: 'SPP',
        fundName: 'SPP & Operasional',
        categoryId: null,
        categoryCode: null,
        categoryName: null,
        categoryDirection: null,
        categoryScope: null,
        debit: 100000,
        credit: 0,
        runningBalance: 100000,
        memo: null,
      })),
    })

    const wrapper = mountView()
    await flushPromises()

    expect(warnSpy).not.toHaveBeenCalledWith(
      expect.stringContaining('Duplicate keys detected'),
    )
    expect(
      wrapper.get('[data-testid="fund-category-breakdown-card"]').classes(),
    ).toContain('no-print')

    await wrapper
      .get('[data-testid="semester-preset-field"] select')
      .setValue('sem-1')
    await flushPromises()
    expect(reportsApi.getFundCashbook).toHaveBeenLastCalledWith(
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
