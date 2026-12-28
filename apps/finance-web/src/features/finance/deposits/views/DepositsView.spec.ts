// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { ConfirmDialog } from '@mts241alikhlash/ui'
import { depositsApi } from '../api/depositsApi'
import DepositsView from './DepositsView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: (code: string) => held.codes.includes(code) }),
}))

vi.mock('../api/depositsApi', () => ({
  depositsApi: {
    listUnremitted: vi.fn(),
    list: vi.fn(),
    getById: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    submit: vi.fn(),
    receive: vi.fn(),
    reject: vi.fn(),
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
  template: '<div><slot /></div>',
})
const tabsListStub = defineComponent({
  template: '<div role="tablist"><slot /></div>',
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
  props: { modelValue: String, disabled: Boolean, id: String },
  emits: ['update:modelValue'],
  template:
    '<input type="date" :id="id" :value="modelValue" :disabled="disabled" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})
const dateRangePickerStub = defineComponent({
  props: {
    modelValue: {
      type: Object,
      default: () => ({ start: '', end: '' }),
    },
  },
  emits: ['update:modelValue'],
  template:
    '<button type="button" @click="$emit(\'update:modelValue\', { start: \'2026-12-01\', end: \'2026-12-07\' })">{{ modelValue.start || "Semua Tanggal" }}</button>',
})

const stubs = {
  Tabs: tabsRootStub,
  TabsList: tabsListStub,
  TabsTrigger: tabsTriggerStub,
  TabsContent: tabsContentStub,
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
  DateRangePicker: dateRangePickerStub,
}

const sampleUnremitted = [
  {
    sourceType: 'BILL_PAYMENT' as const,
    sourceId: 'pay-cash-1',
    documentNumber: 'KWT-202612-0001',
    transactionDate: '2026-12-07',
    description: 'Pembayaran Tagihan',
    counterpartyName: 'Ahmad Zaki',
    counterpartyCode: '241001',
    cashAccountId: 'ca-1',
    cashAccountName: 'Kas Tunai Loket',
    amount: 150000,
    actorId: 'tu-1',
    note: 'SPP Desember',
    createdAt: '2026-12-07T01:00:00.000Z',
  },
  {
    sourceType: 'SAVINGS_DEPOSIT' as const,
    sourceId: 'sav-cash-1',
    documentNumber: 'TAB-202612-0001',
    transactionDate: '2026-12-07',
    description: 'Setoran Tabungan Siswa',
    counterpartyName: 'Siti Aisyah',
    counterpartyCode: '241002',
    cashAccountId: 'ca-1',
    cashAccountName: 'Kas Tunai Loket',
    amount: 50000,
    actorId: 'tu-1',
    note: null,
    createdAt: '2026-12-07T02:00:00.000Z',
  },
  {
    sourceType: 'CASH_INFLOW' as const,
    sourceId: 'cash-in-1',
    documentNumber: 'BKM-202612-0001',
    transactionDate: '2026-12-07',
    description: 'Infaq Jumat Tunai',
    counterpartyName: 'Hamba Allah',
    counterpartyCode: '',
    cashAccountId: 'ca-1',
    cashAccountName: 'Kas Tunai Loket',
    amount: 100000,
    actorId: 'tu-1',
    note: 'Infaq Jumat Tunai',
    createdAt: '2026-12-07T02:30:00.000Z',
  },
]

const sampleDeposits = [
  {
    id: 'dep-draft-1',
    depositNumber: 'STR-202612-0001',
    depositDate: '2026-12-07',
    submittedById: 'tu-1',
    submittedAt: null,
    receivedById: null,
    receivedAt: null,
    totalAmount: 200000,
    status: 'DRAFT' as const,
    note: 'Setoran pagi',
    rejectionReason: null,
    createdAt: '2026-12-07T03:00:00.000Z',
    updatedAt: '2026-12-07T03:00:00.000Z',
    items: [
      {
        id: 'di-1',
        sourceType: 'BILL_PAYMENT' as const,
        sourceId: 'pay-cash-1',
        documentNumber: 'KWT-202612-0001',
        transactionDate: '2026-12-07',
        description: 'Pembayaran Tagihan',
        counterpartyName: 'Ahmad Zaki',
        counterpartyCode: '241001',
        sourceStatus: 'POSTED',
        amount: 150000,
        isActive: true,
      },
      {
        id: 'di-2',
        sourceType: 'SAVINGS_DEPOSIT' as const,
        sourceId: 'sav-cash-1',
        documentNumber: 'TAB-202612-0001',
        transactionDate: '2026-12-07',
        description: 'Setoran Tabungan Siswa',
        counterpartyName: 'Siti Aisyah',
        counterpartyCode: '241002',
        sourceStatus: 'POSTED',
        amount: 50000,
        isActive: true,
      },
    ],
  },
  {
    id: 'dep-sub-1',
    depositNumber: 'STR-202612-0002',
    depositDate: '2026-12-07',
    submittedById: 'tu-1',
    submittedAt: '2026-12-07T04:00:00.000Z',
    receivedById: null,
    receivedAt: null,
    totalAmount: 300000,
    status: 'SUBMITTED' as const,
    note: 'Setoran gabungan',
    rejectionReason: null,
    createdAt: '2026-12-07T04:00:00.000Z',
    updatedAt: '2026-12-07T04:00:00.000Z',
    items: [
      {
        id: 'di-3',
        sourceType: 'BILL_PAYMENT' as const,
        sourceId: 'pay-cash-1',
        documentNumber: 'KWT-202612-0001',
        transactionDate: '2026-12-07',
        description: 'Pembayaran Tagihan',
        counterpartyName: 'Ahmad Zaki',
        counterpartyCode: '241001',
        sourceStatus: 'POSTED',
        amount: 150000,
        isActive: true,
      },
      {
        id: 'di-4',
        sourceType: 'SAVINGS_DEPOSIT' as const,
        sourceId: 'sav-cash-1',
        documentNumber: 'TAB-202612-0001',
        transactionDate: '2026-12-07',
        description: 'Setoran Tabungan Siswa',
        counterpartyName: 'Siti Aisyah',
        counterpartyCode: '241002',
        sourceStatus: 'POSTED',
        amount: 50000,
        isActive: true,
      },
      {
        id: 'di-5',
        sourceType: 'CASH_INFLOW' as const,
        sourceId: 'cash-in-1',
        documentNumber: 'BKM-202612-0001',
        transactionDate: '2026-12-07',
        description: 'Infaq Jumat Tunai',
        counterpartyName: 'Hamba Allah',
        counterpartyCode: '',
        sourceStatus: 'APPROVED',
        amount: 100000,
        isActive: true,
      },
    ],
  },
]

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(DepositsView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
}

describe('DepositsView', () => {
  const originalPrint = window.print

  beforeEach(() => {
    vi.clearAllMocks()
    document.body.className = ''
    held.codes = [
      'finance-payments.read',
      'finance-payments.create',
      'finance-transactions.approve',
    ]
    vi.mocked(depositsApi.listUnremitted).mockResolvedValue(sampleUnremitted)
    vi.mocked(depositsApi.list).mockResolvedValue({
      data: sampleDeposits,
      meta: { total: 2, page: 1, limit: 20 },
    })
    vi.mocked(depositsApi.getById).mockResolvedValue({
      school: {
        name: 'MTs Persis 241 Al-Ikhlash',
        address: 'Jl. Raya Garut No. 241',
        phone: '0262-123456',
        email: null,
        nsm: '121232050001',
        npsn: '20277777',
      },
      deposit: sampleDeposits[1],
    })
    vi.mocked(depositsApi.create).mockResolvedValue(sampleDeposits[0])
    vi.mocked(depositsApi.submit).mockResolvedValue({
      ...sampleDeposits[0],
      status: 'SUBMITTED',
    })
    vi.mocked(depositsApi.receive).mockResolvedValue({
      ...sampleDeposits[1],
      status: 'RECEIVED',
    })
    vi.mocked(depositsApi.reject).mockResolvedValue({
      ...sampleDeposits[1],
      status: 'REJECTED',
      rejectionReason: 'Selisih uang fisik',
    })
  })

  afterEach(() => {
    document.body.className = ''
    window.print = originalPrint
  })

  it('filters multi-source receipts, creates combined draft, prints slip with per-source subtotals, receives, and rejects', async () => {
    const printSpy = vi.fn()
    window.print = printSpy

    const wrapper = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('KWT-202612-0001')
    expect(wrapper.text()).toContain('TAB-202612-0001')
    expect(wrapper.text()).toContain('BKM-202612-0001')

    await wrapper
      .get('[data-testid="unremitted-source-filter"] select')
      .setValue('SAVINGS_DEPOSIT')
    await flushPromises()
    expect(depositsApi.listUnremitted).toHaveBeenLastCalledWith(
      expect.objectContaining({ sourceType: 'SAVINGS_DEPOSIT' }),
    )

    await wrapper.get('[data-testid="unremitted-date-range"]').trigger('click')
    await flushPromises()
    expect(depositsApi.listUnremitted).toHaveBeenLastCalledWith(
      expect.objectContaining({
        sourceType: 'SAVINGS_DEPOSIT',
        fromDate: '2026-12-01',
        toDate: '2026-12-07',
      }),
    )

    await wrapper
      .get('[data-testid="unremitted-source-filter"] select')
      .setValue('ALL')
    await flushPromises()

    await wrapper
      .get('[data-testid="unremitted-checkbox-BILL_PAYMENT:pay-cash-1"]')
      .setValue(true)
    await wrapper
      .get('[data-testid="unremitted-checkbox-SAVINGS_DEPOSIT:sav-cash-1"]')
      .setValue(true)
    await wrapper
      .get('[data-testid="unremitted-checkbox-CASH_INFLOW:cash-in-1"]')
      .setValue(true)
    await wrapper.get('[data-testid="create-deposit-button"]').trigger('click')
    await flushPromises()

    expect(depositsApi.create).toHaveBeenCalledWith(
      expect.objectContaining({
        items: [
          { sourceType: 'BILL_PAYMENT', sourceId: 'pay-cash-1' },
          { sourceType: 'SAVINGS_DEPOSIT', sourceId: 'sav-cash-1' },
          { sourceType: 'CASH_INFLOW', sourceId: 'cash-in-1' },
        ],
      }),
    )

    const tabs = wrapper.findAll('[role="tab"]')
    await tabs[1].trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('STR-202612-0001')
    expect(wrapper.text()).toContain('STR-202612-0002')

    await wrapper
      .get('[data-testid="submit-deposit-button-dep-draft-1"]')
      .trigger('click')
    await flushPromises()
    expect(depositsApi.submit).toHaveBeenCalledWith('dep-draft-1')

    await wrapper
      .get('[data-testid="print-deposit-button-dep-sub-1"]')
      .trigger('click')
    await flushPromises()
    expect(depositsApi.getById).toHaveBeenCalledWith('dep-sub-1')
    const sheet = wrapper.get('[data-testid="deposit-slip-print-sheet"]')
    expect(sheet.text()).toContain('MTs Persis 241 Al-Ikhlash')
    expect(sheet.text()).toContain('STR-202612-0002')
    expect(sheet.text()).toContain('KWT-202612-0001')
    expect(sheet.text()).toContain('TAB-202612-0001')
    expect(sheet.text()).toContain('BKM-202612-0001')
    const breakdown = sheet.get('[data-testid="deposit-slip-source-breakdown"]')
    expect(breakdown.text()).toContain('150.000')
    expect(breakdown.text()).toContain('50.000')
    expect(breakdown.text()).toContain('100.000')
    await wrapper
      .get('[data-testid="print-deposit-slip-trigger"]')
      .trigger('click')
    expect(printSpy).toHaveBeenCalledTimes(1)

    await wrapper
      .get('[data-testid="receive-deposit-button-dep-sub-1"]')
      .trigger('click')
    expect(depositsApi.receive).not.toHaveBeenCalled()
    wrapper.getComponent(ConfirmDialog).vm.$emit('confirm')
    await flushPromises()
    expect(depositsApi.receive).toHaveBeenCalledWith('dep-sub-1')

    await wrapper
      .get('[data-testid="reject-deposit-button-dep-sub-1"]')
      .trigger('click')
    await flushPromises()
    const rejectDialog = wrapper.get('[data-testid="reject-deposit-dialog"]')
    await rejectDialog
      .get('textarea[name="rejectionReason"]')
      .setValue('Selisih uang fisik')
    await rejectDialog
      .get('[data-testid="confirm-reject-deposit-button"]')
      .trigger('click')
    await flushPromises()
    expect(depositsApi.reject).toHaveBeenCalledWith('dep-sub-1', {
      rejectionReason: 'Selisih uang fisik',
    })

    wrapper.unmount()
  })

  it('pages through the deposits with the total that the API reports', async () => {
    vi.mocked(depositsApi.list).mockResolvedValue({
      data: sampleDeposits,
      meta: { total: 45, page: 1, limit: 20 },
    })

    const wrapper = mountView()
    await flushPromises()

    const tabs = wrapper.findAll('[role="tab"]')
    await tabs[1].trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('dari 45 setoran')
    wrapper.unmount()
  })
})
