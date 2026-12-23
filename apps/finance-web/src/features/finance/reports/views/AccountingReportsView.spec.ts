// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { accountsApi } from '../../settings/api/accountsApi'
import { fundsApi } from '../../settings/api/fundsApi'
import { reportsApi } from '../api/reportsApi'
import AccountingReportsView from './AccountingReportsView.vue'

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
    getGeneralLedger: vi.fn(),
    getTrialBalance: vi.fn(),
    getActivity: vi.fn(),
    getBalanceSheet: vi.fn(),
    getCashFlow: vi.fn(),
    exportReport: vi.fn(),
    getLetterhead: vi.fn(),
    listAcademicYears: vi.fn(),
    listSemesters: vi.fn(),
  },
}))

vi.mock('../../settings/api/accountsApi', () => ({
  accountsApi: {
    listAccounts: vi.fn(),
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
const tabsRootStub = defineComponent({
  provide() {
    return {
      selectTab: (val: string) => this.$emit('update:modelValue', val),
      activeTab: () => this.modelValue,
    }
  },
  props: { modelValue: String },
  emits: ['update:modelValue'],
  template: '<div data-testid="tabs-root"><slot /></div>',
})
const tabsListStub = defineComponent({
  template: '<div data-slot="tabs-list" role="tablist"><slot /></div>',
})
const tabsTriggerStub = defineComponent({
  inject: ['selectTab', 'activeTab'],
  props: { value: String },
  template:
    '<button type="button" role="tab" :data-state="activeTab() === value ? \'active\' : \'inactive\'" @click="selectTab(value)"><slot /></button>',
})
const tabsContentStub = defineComponent({
  inject: ['activeTab'],
  props: { value: String },
  template: '<div v-if="activeTab() === value"><slot /></div>',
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
const comboboxStub = defineComponent({
  props: {
    modelValue: String,
    options: Array,
    placeholder: String,
    id: String,
  },
  emits: ['update:modelValue'],
  template:
    '<select :id="id" :value="modelValue ?? \'\'" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="">{{ placeholder }}</option><option v-for="opt in options" :key="opt.value" :value="opt.value">{{ opt.label }}</option></select>',
})
const datePickerStub = defineComponent({
  props: { modelValue: String, id: String },
  emits: ['update:modelValue'],
  template:
    '<input type="date" :id="id" :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})
const dateRangeStub = defineComponent({
  props: { modelValue: Object, id: String },
  emits: ['update:modelValue'],
  template: '<div data-testid="date-range-stub" />',
})

const stubs = {
  Tabs: tabsRootStub,
  TabsList: tabsListStub,
  TabsTrigger: tabsTriggerStub,
  TabsContent: tabsContentStub,
  Select: selectStub,
  SelectTrigger: passthrough,
  SelectValue: passthrough,
  SelectContent: passthrough,
  SelectItem: selectItemStub,
  AppCombobox: comboboxStub,
  DatePicker: datePickerStub,
  DateRangePicker: dateRangeStub,
}

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(AccountingReportsView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
}

async function clickTabAt(
  wrapper: ReturnType<typeof mountView>,
  index: number,
) {
  const tab = wrapper.findAll('[role="tab"]')[index]
  if (!tab) throw new Error(`Tab at index ${index} not found`)
  await tab.trigger('click')
  await flushPromises()
}

describe('AccountingReportsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    document.body.className = ''
    held.codes = ['finance-reports.read', 'finance-reports.export']
    vi.mocked(accountsApi.listAccounts).mockResolvedValue([
      {
        id: 'coa-1101',
        code: '1101',
        name: 'Kas Tunai Bendahara',
        type: 'ASSET',
        normalBalance: 'DEBIT',
        restriction: null,
        parentId: null,
        isPosting: true,
        isSystem: true,
        isActive: true,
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
    vi.mocked(reportsApi.getGeneralLedger).mockResolvedValue({
      fromDate: '2026-12-01',
      toDate: '2026-12-31',
      accountId: null,
      fundId: null,
      accounts: [
        {
          accountId: 'coa-1101',
          accountCode: '1101',
          accountName: 'Kas Tunai Bendahara',
          accountType: 'ASSET',
          normalBalance: 'DEBIT',
          openingBalance: 1000000,
          totalDebit: 500000,
          totalCredit: 200000,
          endingBalance: 1300000,
          entries: [
            {
              journalEntryId: 'je-1',
              entryNumber: 'KM-202612-0001',
              entryDate: '2026-12-02',
              sourceType: 'CASH_INFLOW',
              status: 'POSTED',
              description: 'Penerimaan SPP',
              fundId: 'fund-spp',
              fundCode: 'SPP',
              fundName: 'SPP & Operasional',
              debit: 500000,
              credit: 0,
              runningBalance: 1500000,
              memo: null,
            },
          ],
        },
      ],
    })
    vi.mocked(reportsApi.getTrialBalance).mockResolvedValue({
      fromDate: '2026-12-01',
      asOfDate: '2026-12-31',
      fundId: null,
      totalOpeningDebit: 1000000,
      totalOpeningCredit: 1000000,
      totalPeriodDebit: 500000,
      totalPeriodCredit: 500000,
      totalDebit: 1500000,
      totalCredit: 1500000,
      isBalanced: true,
      rows: [
        {
          accountId: 'coa-1101',
          accountCode: '1101',
          accountName: 'Kas Tunai Bendahara',
          accountType: 'ASSET',
          normalBalance: 'DEBIT',
          openingDebit: 1000000,
          openingCredit: 0,
          periodDebit: 500000,
          periodCredit: 0,
          endingDebit: 1500000,
          endingCredit: 0,
        },
      ],
    })
    vi.mocked(reportsApi.getActivity).mockResolvedValue({
      fromDate: '2026-12-01',
      toDate: '2026-12-31',
      revenues: [
        {
          accountId: 'coa-4101',
          accountCode: '4101',
          accountName: 'Pendapatan SPP',
          unrestricted: 500000,
          restricted: 300000,
          total: 800000,
        },
      ],
      contraRevenues: [],
      expenses: [
        {
          accountId: 'coa-5106',
          accountCode: '5106',
          accountName: 'Beban Operasional',
          unrestricted: 200000,
          restricted: 0,
          total: 200000,
        },
      ],
      totalRevenue: { unrestricted: 500000, restricted: 300000, total: 800000 },
      totalContraRevenue: { unrestricted: 0, restricted: 0, total: 0 },
      netRevenue: { unrestricted: 500000, restricted: 300000, total: 800000 },
      totalExpense: { unrestricted: 200000, restricted: 0, total: 200000 },
      surplusDeficit: {
        unrestricted: 300000,
        restricted: 300000,
        total: 600000,
      },
      netAssetReclassification: {
        unrestricted: -100000,
        restricted: 100000,
        total: 0,
      },
      netAssetOtherChanges: {
        unrestricted: 25000,
        restricted: 0,
        total: 25000,
      },
      changeInNetAssets: {
        unrestricted: 225000,
        restricted: 400000,
        total: 625000,
      },
      beginningNetAssets: {
        unrestricted: 1000000,
        restricted: 500000,
        total: 1500000,
      },
      endingNetAssets: {
        unrestricted: 1225000,
        restricted: 900000,
        total: 2125000,
      },
    })
    vi.mocked(reportsApi.getBalanceSheet).mockResolvedValue({
      asOfDate: '2026-12-31',
      assetItems: [
        {
          accountId: 'coa-1101',
          accountCode: '1101',
          accountName: 'Kas Tunai Bendahara',
          unrestricted: 1225000,
          restricted: 900000,
          total: 2125000,
        },
      ],
      liabilityItems: [],
      netAssetItems: [
        {
          accountId: 'coa-3101',
          accountCode: '3101',
          accountName: 'Aset Neto Tanpa Pembatasan',
          unrestricted: 1225000,
          restricted: 0,
          total: 1225000,
        },
      ],
      accumulatedSurplus: {
        unrestricted: 0,
        restricted: 900000,
        total: 900000,
      },
      totals: {
        assets: { unrestricted: 1225000, restricted: 900000, total: 2125000 },
        liabilities: { unrestricted: 0, restricted: 0, total: 0 },
        netAssets: {
          unrestricted: 1225000,
          restricted: 900000,
          total: 2125000,
        },
        liabilitiesAndNetAssets: {
          unrestricted: 1225000,
          restricted: 900000,
          total: 2125000,
        },
      },
      isBalanced: true,
    })
    vi.mocked(reportsApi.getCashFlow).mockResolvedValue({
      fromDate: '2026-12-01',
      toDate: '2026-12-31',
      fundId: null,
      openingCash: 1000000,
      operatingItems: [
        {
          code: '4101',
          sourceType: 'BILL_PAYMENT',
          categoryName: 'Pendapatan SPP',
          amount: 500000,
        },
      ],
      adjustmentItems: [
        {
          code: '1201',
          sourceType: 'BILL_ISSUE',
          categoryName: 'Kenaikan Piutang SPP',
          amount: -50000,
        },
      ],
      investingItems: [],
      financingItems: [],
      netOperating: 500000,
      netAdjustments: -50000,
      netInvesting: 0,
      netFinancing: 0,
      netCashChange: 450000,
      endingCash: 1450000,
      isReconciled: true,
    })
    vi.mocked(reportsApi.exportReport).mockResolvedValue(new Blob(['xlsx']))
  })

  it('renders all 5 accounting tabs, displays ISAK 35 columns and balance checks, and exports each report', async () => {
    const originalPrint = window.print
    const printSpy = vi.fn()
    window.print = printSpy
    const wrapper = mountView()
    await flushPromises()

    const tabs = wrapper.findAll('[role="tab"]')
    expect(tabs.map((t) => t.text())).toEqual([
      'Buku Besar',
      'Neraca Saldo',
      'Laporan Aktivitas',
      'Neraca',
      'Arus Kas',
    ])

    expect(wrapper.text()).toContain('1101 - Kas Tunai Bendahara')
    expect(wrapper.text()).toContain('KM-202612-0001')

    await wrapper.get('[data-testid="export-report-button"]').trigger('click')
    await flushPromises()
    expect(reportsApi.exportReport).toHaveBeenLastCalledWith(
      'general-ledger',
      expect.any(Object),
    )

    await clickTabAt(wrapper, 1)
    expect(wrapper.text()).toContain('1.500.000')
    expect(wrapper.text()).toContain('Seimbang')
    await wrapper.get('[data-testid="export-report-button"]').trigger('click')
    await flushPromises()
    expect(reportsApi.exportReport).toHaveBeenLastCalledWith(
      'trial-balance',
      expect.any(Object),
    )

    await clickTabAt(wrapper, 2)
    expect(wrapper.text()).toContain('Tanpa Pembatasan')
    expect(wrapper.text()).toContain('Dengan Pembatasan')
    expect(wrapper.text()).toContain('Total')
    expect(wrapper.text()).toContain('25.000')
    expect(wrapper.text()).toContain('Pendapatan SPP')
    await wrapper.get('[data-testid="export-report-button"]').trigger('click')
    await flushPromises()
    expect(reportsApi.exportReport).toHaveBeenLastCalledWith(
      'activity',
      expect.any(Object),
    )

    await clickTabAt(wrapper, 3)
    expect(wrapper.text()).toContain('Aset')
    expect(wrapper.text()).toContain('Liabilitas')
    expect(wrapper.text()).toContain('Aset Neto')
    expect(
      wrapper.get('[data-testid="balance-sheet-status-badge"]').text(),
    ).toContain('Seimbang')
    await wrapper.get('[data-testid="export-report-button"]').trigger('click')
    await flushPromises()
    expect(reportsApi.exportReport).toHaveBeenLastCalledWith(
      'balance-sheet',
      expect.objectContaining({ asOfDate: expect.any(String) }),
    )

    await clickTabAt(wrapper, 4)
    expect(wrapper.text()).toContain('Aktivitas Operasi')
    expect(wrapper.text()).toContain('1.450.000')
    expect(wrapper.text()).toContain('Terekonsiliasi')
    await wrapper.get('[data-testid="export-report-button"]').trigger('click')
    await flushPromises()
    expect(reportsApi.exportReport).toHaveBeenLastCalledWith(
      'cash-flow',
      expect.any(Object),
    )

    await wrapper.get('[data-testid="print-report-button"]').trigger('click')
    expect(printSpy).toHaveBeenCalledTimes(1)
    expect(document.body.classList.contains('printing-report')).toBe(true)

    wrapper.unmount()
    window.print = originalPrint
  })

  it('applies semester preset to dateRange and asOfDate, and handles failed export via toast without unhandled rejection', async () => {
    const unhandled = vi.fn()
    window.addEventListener('unhandledrejection', unhandled)
    vi.mocked(reportsApi.exportReport).mockRejectedValue(
      new Error('Export failed'),
    )

    const wrapper = mountView()
    await flushPromises()

    await wrapper
      .get('[data-testid="semester-preset-field"] select')
      .setValue('sem-1')
    await flushPromises()
    expect(reportsApi.getGeneralLedger).toHaveBeenLastCalledWith(
      expect.objectContaining({
        fromDate: '2026-07-13',
        toDate: '2026-12-19',
      }),
    )

    await clickTabAt(wrapper, 3)
    await wrapper
      .get('[data-testid="semester-preset-field"] select')
      .setValue('sem-1')
    await flushPromises()
    expect(reportsApi.getBalanceSheet).toHaveBeenLastCalledWith({
      asOfDate: '2026-12-19',
    })

    await wrapper.get('[data-testid="export-report-button"]').trigger('click')
    await flushPromises()
    expect(toast.error).toHaveBeenCalledTimes(1)
    expect(unhandled).not.toHaveBeenCalled()

    window.removeEventListener('unhandledrejection', unhandled)
    wrapper.unmount()
  })
})
