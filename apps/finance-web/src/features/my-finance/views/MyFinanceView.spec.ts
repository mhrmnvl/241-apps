// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { myFinanceApi } from '../api/myFinanceApi'
import MyFinanceView from './MyFinanceView.vue'

const held = vi.hoisted(() => ({
  codes: ['finance-bills.read-own', 'finance-savings.read-own'] as string[],
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/myFinanceApi', () => ({
  myFinanceApi: {
    getSummary: vi.fn(),
    listBills: vi.fn(),
    listPayments: vi.fn(),
    getPaymentReceipt: vi.fn(),
    getSavings: vi.fn(),
    listBankAccounts: vi.fn(),
    listTransferConfirmations: vi.fn(),
    createTransferConfirmation: vi.fn(),
    downloadTransferConfirmationProof: vi.fn(),
  },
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
  template: '<div data-testid="my-finance-tabs"><slot /></div>',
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
  template: '<div data-testid="date-range-stub" />',
})
const datePickerStub = defineComponent({
  props: { modelValue: String, disabled: Boolean, id: String },
  emits: ['update:modelValue'],
  template:
    '<input type="date" :id="id" :value="modelValue" :disabled="disabled" @input="$emit(\'update:modelValue\', $event.target.value)" />',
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
const dropzoneStub = defineComponent({
  props: {
    fileName: String,
    clearable: Boolean,
    disabled: Boolean,
    invalid: Boolean,
    accept: String,
    hint: String,
  },
  emits: ['change', 'clear'],
  template:
    '<div><input type="file" :disabled="disabled" @change="$emit(\'change\', $event)" /><span v-if="fileName">{{ fileName }}</span></div>',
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
  DateRangePicker: dateRangeStub,
  DatePicker: datePickerStub,
  FormattedNumberInput: numberInputStub,
  FileDropzone: dropzoneStub,
}

const sampleBills = [
  {
    id: 'bill-ppdb-1',
    billNumber: 'INV-202612-0001',
    payerUserId: 'stu-user-1',
    payerKind: 'STUDENT' as const,
    payerNameSnapshot: 'Ahmad Fauzan',
    payerCodeSnapshot: '241001',
    studentId: 'stu-1',
    admissionApplicationId: null,
    feePackageId: 'pkg-ppdb',
    academicYearId: 'ay-1',
    semesterId: null,
    periodMonth: null,
    periodYear: null,
    issueDate: '2026-07-01T00:00:00.000Z',
    dueDate: null,
    maxInstallmentSemesters: 4,
    isOpeningBalance: false,
    totalAmount: 1500000,
    paidAmount: 300000,
    waivedAmount: 0,
    writtenOffAmount: 0,
    remainingAmount: 1200000,
    scheduleStatus: 'RUNNING' as const,
    status: 'PARTIAL' as const,
    voidReason: null,
    note: 'Cicilan Paket Daftar Ulang PPDB',
    createdById: 'tu-1',
    issueJournalEntryId: 'je-1',
    createdAt: '2026-07-01T00:00:00.000Z',
    updatedAt: '2026-07-01T00:00:00.000Z',
    adjustments: [],
    items: [
      {
        id: 'item-pangkal',
        billId: 'bill-ppdb-1',
        payerUserId: 'stu-user-1',
        feeTypeId: 'ft-1',
        categoryId: 'cat-1',
        fundId: 'fund-1',
        receivableCoaId: 'coa-1',
        revenueCoaId: 'coa-4',
        description: 'Uang Pangkal Bangunan',
        periodMonth: null,
        periodYear: null,
        amount: 1000000,
        paidAmount: 300000,
        waivedAmount: 0,
        writtenOffAmount: 0,
        remainingAmount: 700000,
        isVoided: false,
        createdAt: '2026-07-01T00:00:00.000Z',
        updatedAt: '2026-07-01T00:00:00.000Z',
      },
      {
        id: 'item-seragam',
        billId: 'bill-ppdb-1',
        payerUserId: 'stu-user-1',
        feeTypeId: 'ft-2',
        categoryId: 'cat-1',
        fundId: 'fund-1',
        receivableCoaId: 'coa-1',
        revenueCoaId: 'coa-4',
        description: 'Seragam Sekolah',
        periodMonth: null,
        periodYear: null,
        amount: 500000,
        paidAmount: 0,
        waivedAmount: 0,
        writtenOffAmount: 0,
        remainingAmount: 500000,
        isVoided: false,
        createdAt: '2026-07-01T00:00:00.000Z',
        updatedAt: '2026-07-01T00:00:00.000Z',
      },
    ],
  },
  {
    id: 'bill-spp-overdue',
    billNumber: 'INV-202001-0002',
    payerUserId: 'stu-user-1',
    payerKind: 'STUDENT' as const,
    payerNameSnapshot: 'Ahmad Fauzan',
    payerCodeSnapshot: '241001',
    studentId: 'stu-1',
    admissionApplicationId: null,
    feePackageId: null,
    academicYearId: 'ay-1',
    semesterId: 'sem-1',
    periodMonth: 11,
    periodYear: 2020,
    issueDate: '2020-11-01T00:00:00.000Z',
    dueDate: '2020-11-10T00:00:00.000Z',
    maxInstallmentSemesters: null,
    isOpeningBalance: false,
    totalAmount: 150000,
    paidAmount: 0,
    waivedAmount: 0,
    writtenOffAmount: 0,
    remainingAmount: 150000,
    scheduleStatus: 'OVERDUE' as const,
    status: 'OPEN' as const,
    voidReason: null,
    note: null,
    createdById: 'tu-1',
    issueJournalEntryId: 'je-2',
    createdAt: '2020-11-01T00:00:00.000Z',
    updatedAt: '2020-11-01T00:00:00.000Z',
    adjustments: [],
    items: [
      {
        id: 'item-spp',
        billId: 'bill-spp-overdue',
        payerUserId: 'stu-user-1',
        feeTypeId: 'ft-spp',
        categoryId: 'cat-spp',
        fundId: 'fund-spp',
        receivableCoaId: 'coa-1',
        revenueCoaId: 'coa-4',
        description: 'SPP November 2020',
        periodMonth: 11,
        periodYear: 2020,
        amount: 150000,
        paidAmount: 0,
        waivedAmount: 0,
        writtenOffAmount: 0,
        remainingAmount: 150000,
        isVoided: false,
        createdAt: '2020-11-01T00:00:00.000Z',
        updatedAt: '2020-11-01T00:00:00.000Z',
      },
    ],
  },
  {
    id: 'bill-spp-running',
    billNumber: 'INV-209912-0003',
    payerUserId: 'stu-user-1',
    payerKind: 'STUDENT' as const,
    payerNameSnapshot: 'Ahmad Fauzan',
    payerCodeSnapshot: '241001',
    studentId: 'stu-1',
    admissionApplicationId: null,
    feePackageId: null,
    academicYearId: 'ay-1',
    semesterId: 'sem-1',
    periodMonth: 12,
    periodYear: 2099,
    issueDate: '2099-12-01T00:00:00.000Z',
    dueDate: '2099-12-31T00:00:00.000Z',
    maxInstallmentSemesters: null,
    isOpeningBalance: false,
    totalAmount: 150000,
    paidAmount: 0,
    waivedAmount: 0,
    writtenOffAmount: 0,
    remainingAmount: 150000,
    scheduleStatus: 'RUNNING' as const,
    status: 'OPEN' as const,
    voidReason: null,
    note: null,
    createdById: 'tu-1',
    issueJournalEntryId: 'je-3',
    createdAt: '2099-12-01T00:00:00.000Z',
    updatedAt: '2099-12-01T00:00:00.000Z',
    adjustments: [],
    items: [
      {
        id: 'item-spp-running',
        billId: 'bill-spp-running',
        payerUserId: 'stu-user-1',
        feeTypeId: 'ft-spp',
        categoryId: 'cat-spp',
        fundId: 'fund-spp',
        receivableCoaId: 'coa-1',
        revenueCoaId: 'coa-4',
        description: 'SPP Desember 2099',
        periodMonth: 12,
        periodYear: 2099,
        amount: 150000,
        paidAmount: 0,
        waivedAmount: 0,
        writtenOffAmount: 0,
        remainingAmount: 150000,
        isVoided: false,
        createdAt: '2099-12-01T00:00:00.000Z',
        updatedAt: '2099-12-01T00:00:00.000Z',
      },
    ],
  },
]

const samplePayments = [
  {
    id: 'pay-1',
    receiptNumber: 'KWT-202612-0001',
    payerUserId: 'stu-user-1',
    paymentDate: '2026-12-01T00:00:00.000Z',
    cashAccountId: 'ca-1',
    paymentMethod: 'CASH' as const,
    totalAmount: 300000,
    note: 'Cicilan 1 PPDB',
    proofFileId: null,
    proofFile: null,
    status: 'POSTED' as const,
    voidReason: null,
    receivedById: 'tu-1',
    journalEntryId: 'je-pay-1',
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    allocations: [
      {
        id: 'alloc-1',
        paymentId: 'pay-1',
        billId: 'bill-ppdb-1',
        billItemId: 'item-pangkal',
        amount: 300000,
        createdAt: '2026-12-01T00:00:00.000Z',
      },
    ],
  },
]

const sampleReceipt = {
  paymentId: 'pay-1',
  receiptNumber: 'KWT-202612-0001',
  paymentDate: '2026-12-01T00:00:00.000Z',
  paymentMethod: 'CASH' as const,
  status: 'POSTED' as const,
  voidReason: null,
  cashAccountId: 'ca-1',
  cashAccountName: 'Kas Tunai Bendahara',
  payerUserId: 'stu-user-1',
  payerKind: 'STUDENT' as const,
  payerName: 'Ahmad Fauzan',
  payerCode: '241001',
  totalAmount: 300000,
  remainingAmount: 1350000,
  note: 'Cicilan 1 PPDB',
  receivedById: 'tu-1',
  journalEntryId: 'je-pay-1',
  createdAt: '2026-12-01T00:00:00.000Z',
  school: {
    name: 'MTs Persis 241 Al-Ikhlash',
    address: 'Jl. Raya Garut No. 1',
    phone: '0262-123456',
    email: null,
    npsn: '20277777',
    nsm: '121232050001',
  },
  items: [
    {
      allocationId: 'alloc-1',
      billId: 'bill-ppdb-1',
      billNumber: 'INV-202612-0001',
      billItemId: 'item-pangkal',
      description: 'Uang Pangkal Bangunan',
      amount: 300000,
      billItemTotalAmount: 1000000,
      billItemPaidAmount: 300000,
      billItemRemainingAmount: 700000,
    },
  ],
  bills: [
    {
      billId: 'bill-ppdb-1',
      billNumber: 'INV-202612-0001',
      totalAmount: 1500000,
      paidAmount: 300000,
      waivedAmount: 0,
      writtenOffAmount: 0,
      remainingAmount: 1200000,
      scheduleStatus: 'RUNNING' as const,
      status: 'PARTIAL' as const,
    },
  ],
}

const sampleBankAccounts = [
  {
    id: 'bank-bsi-1',
    code: 'BANK_BSI',
    name: 'BSI Operasional',
    bankName: 'Bank Syariah Indonesia',
    accountNumber: '7123456789',
    accountHolder: 'MTs Persis 241 Al-Ikhlash',
    isDefault: true,
  },
]

const sampleTransferConfirmations = [
  {
    id: 'trf-1',
    confirmationNumber: 'TRF-202612-0001',
    payerUserId: 'stu-user-1',
    payerKind: 'STUDENT' as const,
    payerName: 'Ahmad Fauzan',
    payerCode: '241001',
    targetCashAccountId: 'bank-bsi-1',
    targetCashAccountName: 'BSI Operasional',
    targetBankName: 'Bank Syariah Indonesia',
    targetAccountNumber: '7123456789',
    transferDate: '2026-12-06T00:00:00.000Z',
    amount: 150000,
    proofFileId: 'pf-1',
    proofFile: {
      id: 'pf-1',
      originalName: 'bukti-spp.png',
      mimeType: 'image/png',
      sizeBytes: 2048,
      createdAt: '2026-12-06T00:00:00.000Z',
    },
    note: 'Transfer SPP November',
    status: 'PENDING' as const,
    rejectionReason: null,
    reviewedById: null,
    reviewedAt: null,
    studentPaymentId: null,
    studentPaymentReceiptNumber: null,
    createdAt: '2026-12-06T00:00:00.000Z',
    updatedAt: '2026-12-06T00:00:00.000Z',
    items: [
      {
        id: 'tci-1',
        billId: 'bill-spp-overdue',
        billNumber: 'INV-202001-0002',
        billItemId: 'item-spp',
        billItemDescription: 'SPP November 2020',
        amount: 150000,
      },
    ],
  },
  {
    id: 'trf-2',
    confirmationNumber: 'TRF-202612-0002',
    payerUserId: 'stu-user-1',
    payerKind: 'STUDENT' as const,
    payerName: 'Ahmad Fauzan',
    payerCode: '241001',
    targetCashAccountId: 'bank-bsi-1',
    targetCashAccountName: 'BSI Operasional',
    targetBankName: 'Bank Syariah Indonesia',
    targetAccountNumber: '7123456789',
    transferDate: '2026-12-05T00:00:00.000Z',
    amount: 300000,
    proofFileId: 'pf-2',
    proofFile: {
      id: 'pf-2',
      originalName: 'bukti-2.pdf',
      mimeType: 'application/pdf',
      sizeBytes: 4096,
      createdAt: '2026-12-05T00:00:00.000Z',
    },
    note: null,
    status: 'REJECTED' as const,
    rejectionReason: 'Nominal di struk tidak terbaca',
    reviewedById: 'treasurer-1',
    reviewedAt: '2026-12-05T08:00:00.000Z',
    studentPaymentId: null,
    studentPaymentReceiptNumber: null,
    createdAt: '2026-12-05T00:00:00.000Z',
    updatedAt: '2026-12-05T00:00:00.000Z',
    items: [
      {
        id: 'tci-2',
        billId: 'bill-ppdb-1',
        billNumber: 'INV-202612-0001',
        billItemId: 'item-pangkal',
        billItemDescription: 'Uang Pangkal Bangunan',
        amount: 300000,
      },
    ],
  },
]

const sampleSavingsTx = [
  {
    id: 'stx-1',
    slipNumber: 'TAB-202612-0001',
    savingsAccountId: 'sav-1',
    transactionDate: '2026-12-02T00:00:00.000Z',
    type: 'DEPOSIT' as const,
    cashAccountId: 'ca-1',
    amount: 250000,
    balanceAfter: 250000,
    note: 'Setoran awal tabungan',
    status: 'POSTED' as const,
    voidReason: null,
    processedById: 'tu-1',
    journalEntryId: 'je-sav-1',
    createdAt: '2026-12-02T00:00:00.000Z',
    updatedAt: '2026-12-02T00:00:00.000Z',
  },
]

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  return mount(MyFinanceView, {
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

describe('MyFinanceView', () => {
  const originalPrint = window.print

  beforeEach(() => {
    vi.clearAllMocks()
    document.body.className = ''
    held.codes = ['finance-bills.read-own', 'finance-savings.read-own']

    vi.mocked(myFinanceApi.getSummary).mockResolvedValue({
      totalRemaining: 1350000,
      runningInstallmentRemaining: 1200000,
      overdueAmount: 150000,
      unpaidBillCount: 2,
      totalPaidAmount: 300000,
      paymentCount: 1,
      recentPayments: samplePayments,
      savingsAccountId: 'sav-1',
      savingsBalance: 250000,
    })
    vi.mocked(myFinanceApi.listBills).mockResolvedValue({
      data: sampleBills,
      meta: { total: 3, page: 1, limit: 10 },
    })
    vi.mocked(myFinanceApi.listPayments).mockResolvedValue({
      data: samplePayments,
      meta: { total: 1, page: 1, limit: 10 },
    })
    vi.mocked(myFinanceApi.getPaymentReceipt).mockResolvedValue(sampleReceipt)
    vi.mocked(myFinanceApi.listBankAccounts).mockResolvedValue(
      sampleBankAccounts,
    )
    vi.mocked(myFinanceApi.listTransferConfirmations).mockResolvedValue({
      data: sampleTransferConfirmations,
      meta: { total: 2, page: 1, limit: 10 },
    })
    const firstTransfer = sampleTransferConfirmations[0]
    if (firstTransfer) {
      vi.mocked(myFinanceApi.createTransferConfirmation).mockResolvedValue(
        firstTransfer,
      )
    }
    vi.mocked(myFinanceApi.downloadTransferConfirmationProof).mockResolvedValue(
      new Blob(['png'], { type: 'image/png' }),
    )
    vi.mocked(myFinanceApi.getSavings).mockResolvedValue({
      data: sampleSavingsTx,
      meta: {
        total: 1,
        page: 1,
        limit: 10,
        accountId: 'sav-1',
        userId: 'stu-user-1',
        isActive: true,
        currentBalance: 250000,
      },
    })
  })

  afterEach(() => {
    window.print = originalPrint
  })

  it('displays summary cards, splits Cicilan Berjalan vs Menunggak, itemizes package items, and enforces strict read-only controls', async () => {
    const wrapper = mountView()
    await flushPromises()

    const tabs = wrapper.findAll('[role="tab"]')
    expect(tabs.map((t) => t.text())).toEqual([
      'Tagihan & Cicilan',
      'Riwayat & Kuitansi',
      'Konfirmasi Transfer',
      'Tabungan Saya',
    ])

    const text = wrapper.text()
    expect(text).toContain('1.350.000')
    expect(text).toContain('1.200.000')
    expect(text).toContain('150.000')
    expect(text).toContain('250.000')

    expect(text).toContain('INV-202612-0001')
    expect(text).toContain('Cicilan Berjalan')
    expect(text).toContain('INV-202001-0002')
    expect(text).toContain('Menunggak')
    expect(text).toContain('INV-209912-0003')
    const rows = wrapper.findAll('tbody tr')
    expect(rows).toHaveLength(3)
    expect(rows[0]?.text()).toContain('Cicilan Berjalan')
    expect(rows[1]?.text()).toContain('Menunggak')
    expect(rows[2]?.text()).toContain('Cicilan Berjalan')

    expect(text).toContain('Uang Pangkal Bangunan')
    expect(text).toContain('700.000')
    expect(text).toContain('Seragam Sekolah')

    const forbiddenWriteLabels = [
      'Tambah',
      'Setor',
      'Tarik',
      'Bayar',
      'Koreksi',
      'Batalkan',
      'Hapus',
      'Edit',
      'Terbitkan',
      'Setujui',
      'Tolak',
    ]
    const buttonTexts = wrapper.findAll('button').map((b) => b.text().trim())
    for (const label of forbiddenWriteLabels) {
      expect(
        buttonTexts.some((btnText) => btnText.includes(label)),
        `unexpected write button: ${label}`,
      ).toBe(false)
    }

    await wrapper
      .get('[data-testid="my-bill-detail-button-bill-ppdb-1"]')
      .trigger('click')
    await flushPromises()
    const detailDialog = wrapper.get('[data-testid="my-bill-detail-dialog"]')
    expect(detailDialog.text()).toContain('Uang Pangkal Bangunan')
    expect(detailDialog.text()).toContain('300.000')
    expect(detailDialog.text()).toContain('700.000')
    wrapper.unmount()
  })

  it('loads and prints KWT receipt via GET /me/finance/payments/:id/receipt and handles savings with Rp 0 cleanly', async () => {
    const printSpy = vi.fn()
    window.print = printSpy

    const wrapper = mountView()
    await flushPromises()

    await clickTabAt(wrapper, 1)

    expect(wrapper.text()).toContain('KWT-202612-0001')
    await wrapper
      .get('[data-testid="my-payment-receipt-button-pay-1"]')
      .trigger('click')
    await flushPromises()

    expect(myFinanceApi.getPaymentReceipt).toHaveBeenCalledWith('pay-1')
    const sheet = wrapper.get('[data-testid="receipt-print-sheet"]')
    expect(sheet.text()).toContain('MTs Persis 241 Al-Ikhlash')
    expect(sheet.text()).toContain('KWT-202612-0001')
    expect(sheet.text()).toContain('Uang Pangkal Bangunan')
    expect(sheet.text()).toContain('700.000')

    await wrapper.get('[data-testid="print-receipt-button"]').trigger('click')
    expect(printSpy).toHaveBeenCalledTimes(1)
    expect(document.body.classList.contains('printing-report')).toBe(true)

    await clickTabAt(wrapper, 3)
    expect(wrapper.text()).toContain('TAB-202612-0001')
    expect(wrapper.text()).toContain('250.000')

    wrapper.unmount()

    vi.mocked(myFinanceApi.getSavings).mockResolvedValueOnce({
      data: [],
      meta: {
        total: 0,
        page: 1,
        limit: 10,
        accountId: null,
        userId: 'stu-user-1',
        isActive: false,
        currentBalance: 0,
      },
    })
    vi.mocked(myFinanceApi.getSummary).mockResolvedValueOnce({
      totalRemaining: 0,
      runningInstallmentRemaining: 0,
      overdueAmount: 0,
      unpaidBillCount: 0,
      totalPaidAmount: 0,
      paymentCount: 0,
      recentPayments: [],
      savingsAccountId: null,
      savingsBalance: 0,
    })

    const emptySavingsWrapper = mountView()
    await flushPromises()
    await clickTabAt(emptySavingsWrapper, 3)
    expect(emptySavingsWrapper.text()).toContain('Rp')
    expect(emptySavingsWrapper.text()).toContain('Belum ada mutasi tabungan')
    emptySavingsWrapper.unmount()
  })

  it('gates savings queries and tab when user only holds finance-bills.read-own', async () => {
    held.codes = ['finance-bills.read-own']
    const wrapper = mountView()
    await flushPromises()

    expect(myFinanceApi.getSavings).not.toHaveBeenCalled()
    expect(
      wrapper.find('[data-testid="my-finance-savings-card"]').exists(),
    ).toBe(false)
    expect(wrapper.findAll('[role="tab"]').map((t) => t.text())).toEqual([
      'Tagihan & Cicilan',
      'Riwayat & Kuitansi',
      'Konfirmasi Transfer',
    ])
    wrapper.unmount()

    vi.clearAllMocks()
    held.codes = ['finance-savings.read-own']
    const savingsOnlyWrapper = mountView()
    await flushPromises()
    expect(myFinanceApi.getSummary).not.toHaveBeenCalled()
    expect(myFinanceApi.listBills).not.toHaveBeenCalled()
    expect(myFinanceApi.listPayments).not.toHaveBeenCalled()
    expect(myFinanceApi.getSavings).toHaveBeenCalledTimes(1)
    expect(
      savingsOnlyWrapper
        .find('[data-testid="my-finance-savings-card"]')
        .exists(),
    ).toBe(true)
    expect(
      savingsOnlyWrapper.findAll('[role="tab"]').map((t) => t.text()),
    ).toEqual(['Tabungan Saya'])
    savingsOnlyWrapper.unmount()
  })

  it('hides misleading Rp 0 cards when summary or savings queries fail and recovers on retry', async () => {
    vi.mocked(myFinanceApi.getSummary).mockRejectedValueOnce(
      new Error('summary fail'),
    )
    const summaryErrWrapper = mountView()
    await flushPromises()

    expect(
      summaryErrWrapper
        .find('[data-testid="my-finance-summary-error-alert"]')
        .exists(),
    ).toBe(true)
    expect(
      summaryErrWrapper
        .find('[data-testid="my-finance-total-remaining-card"]')
        .exists(),
    ).toBe(false)
    expect(
      summaryErrWrapper
        .find('[data-testid="my-finance-running-installment-card"]')
        .exists(),
    ).toBe(false)
    expect(
      summaryErrWrapper
        .find('[data-testid="my-finance-overdue-card"]')
        .exists(),
    ).toBe(false)
    expect(summaryErrWrapper.text()).not.toContain('0 tagihan belum lunas')
    expect(
      summaryErrWrapper.get('[data-testid="my-finance-savings-card"]').text(),
    ).toContain('250.000')

    await summaryErrWrapper
      .get('[data-testid="my-finance-summary-error-alert"] button')
      .trigger('click')
    await flushPromises()
    expect(
      summaryErrWrapper
        .get('[data-testid="my-finance-total-remaining-card"]')
        .text(),
    ).toContain('1.350.000')
    summaryErrWrapper.unmount()

    vi.mocked(myFinanceApi.getSavings).mockRejectedValueOnce(
      new Error('savings fail'),
    )
    const savingsErrWrapper = mountView()
    await flushPromises()

    expect(
      savingsErrWrapper
        .find('[data-testid="my-finance-savings-error-alert"]')
        .exists(),
    ).toBe(true)
    expect(
      savingsErrWrapper
        .find('[data-testid="my-finance-savings-card"]')
        .exists(),
    ).toBe(false)

    await savingsErrWrapper
      .get('[data-testid="my-finance-savings-error-alert"] button')
      .trigger('click')
    await flushPromises()
    expect(
      savingsErrWrapper.get('[data-testid="my-finance-savings-card"]').text(),
    ).toContain('250.000')
    savingsErrWrapper.unmount()
  })

  it('renders explicit empty state in MyBillDetailDialog when bill has no active items', async () => {
    const firstBill = sampleBills[0]
    if (!firstBill) throw new Error('Sample bill missing')
    vi.mocked(myFinanceApi.listBills).mockResolvedValueOnce({
      data: [{ ...firstBill, items: [] }],
      meta: { total: 1, page: 1, limit: 10 },
    })

    const wrapper = mountView()
    await flushPromises()

    await wrapper
      .get('[data-testid="my-bill-detail-button-bill-ppdb-1"]')
      .trigger('click')
    await flushPromises()
    const detailDialog = wrapper.get('[data-testid="my-bill-detail-dialog"]')
    expect(detailDialog.text()).toContain(
      'Tidak ada komponen biaya aktif pada tagihan ini.',
    )
    wrapper.unmount()
  })

  it('shows school bank accounts, lists transfer confirmations with computed pagination, and submits transfer confirmation with proof', async () => {
    vi.mocked(myFinanceApi.listTransferConfirmations).mockResolvedValueOnce({
      data: sampleTransferConfirmations,
      meta: { total: 25, page: 1, limit: 10 },
    })

    const wrapper = mountView()
    await flushPromises()

    await clickTabAt(wrapper, 2)

    expect(wrapper.text()).toContain('Bank Syariah Indonesia')
    expect(wrapper.text()).toContain('7123456789')
    expect(wrapper.text()).toContain('TRF-202612-0001')
    expect(wrapper.text()).toContain('Menunggu')
    expect(wrapper.text()).toContain('TRF-202612-0002')
    expect(wrapper.text()).toContain('Ditolak')
    expect(wrapper.text()).toContain('Nominal di struk tidak terbaca')
    expect(wrapper.text()).toContain('dari 25 konfirmasi transfer')

    await wrapper
      .get('[data-testid="open-transfer-confirmation-button"]')
      .trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="transfer-confirmation-dialog"]')
    await dialog
      .get('[data-testid="transfer-item-checkbox-item-spp"]')
      .setValue(true)
    const fileInput = dialog.get('input[type="file"]')
    const proofFile = new File(['png-bytes'], 'bukti.png', {
      type: 'image/png',
    })
    Object.defineProperty(fileInput.element, 'files', {
      value: [proofFile],
      configurable: true,
    })
    await fileInput.trigger('change')
    await flushPromises()

    await dialog
      .get('[data-testid="submit-transfer-confirmation-button"]')
      .trigger('click')
    await flushPromises()

    expect(myFinanceApi.createTransferConfirmation).toHaveBeenCalledWith(
      expect.objectContaining({
        targetCashAccountId: 'bank-bsi-1',
        file: proofFile,
        items: [
          expect.objectContaining({
            billId: 'bill-spp-overdue',
            billItemId: 'item-spp',
            amount: 150000,
          }),
        ],
      }),
    )
    wrapper.unmount()
  })
})
