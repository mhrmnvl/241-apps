// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { accountsApi } from '../../settings/api/accountsApi'
import { referencesApi } from '../../shared/api/referencesApi'
import { pageOf } from '@/features/finance/shared/testing/pageOf'
import { paymentsApi } from '../api/paymentsApi'
import { transferConfirmationsApi } from '../api/transferConfirmationsApi'
import PaymentsView from './PaymentsView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))
const routerPush = vi.hoisted(() => vi.fn())

vi.mock('vue-router', () => ({
  useRouter: () => ({ push: routerPush }),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useRoleGuard: () => ({ can: (code: string) => held.codes.includes(code) }),
}))

vi.mock('../api/paymentsApi', () => ({
  paymentsApi: {
    list: vi.fn(),
    getById: vi.fn(),
    getReceipt: vi.fn(),
    create: vi.fn(),
    void: vi.fn(),
    uploadProof: vi.fn(),
    downloadProof: vi.fn(),
  },
}))

vi.mock('../api/transferConfirmationsApi', () => ({
  transferConfirmationsApi: {
    list: vi.fn(),
    downloadProof: vi.fn(),
    approve: vi.fn(),
    reject: vi.fn(),
  },
}))

vi.mock('../../settings/api/accountsApi', () => ({
  accountsApi: {
    listCashAccounts: vi.fn(),
  },
}))

vi.mock('../../shared/api/referencesApi', () => ({
  referencesApi: {
    listGrades: vi.fn(),
    searchStudents: vi.fn(),
    searchApplicants: vi.fn(),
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
const dropzoneStub = defineComponent({
  name: 'FileDropzoneStub',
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
    '<div><input type="file" :disabled="disabled" @change="$emit(\'change\', $event)" /><button v-if="clearable" type="button" data-testid="clear-dropzone" @click="$emit(\'clear\')">Hapus</button><span v-if="fileName">{{ fileName }}</span></div>',
})
const actionCellStub = defineComponent({
  name: 'ActionCellStub',
  props: {
    items: Array,
    viewLabel: String,
    hideEdit: Boolean,
    hideDelete: Boolean,
  },
  template:
    '<div><button v-for="item in items" :key="item.label" type="button" @click="item.onClick()">{{ item.label }}</button></div>',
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
  AppCombobox: comboboxStub,
  DatePicker: dateInputStub,
  FormattedNumberInput: numberInputStub,
  FileDropzone: dropzoneStub,
  ActionCell: actionCellStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const sampleTransferConfirmations = [
  {
    id: 'trf-1',
    confirmationNumber: 'TRF-202612-0001',
    payerUserId: 'user-stu-1',
    payerKind: 'STUDENT' as const,
    payerName: 'Ahmad Zaki',
    payerCode: '241001',
    targetCashAccountId: 'ca-bank-1',
    targetCashAccountName: 'BSI Operasional',
    targetBankName: 'Bank Syariah Indonesia',
    targetAccountNumber: '7123456789',
    transferDate: '2026-12-06T00:00:00.000Z',
    amount: 200000,
    proofFileId: 'pf-trf-1',
    proofFile: {
      id: 'pf-trf-1',
      originalName: 'bukti-transfer.png',
      mimeType: 'image/png',
      sizeBytes: 2048,
      createdAt: '2026-12-06T00:00:00.000Z',
    },
    note: 'Transfer SPP',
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
        billId: 'bill-1',
        billNumber: 'INV-202612-0001',
        billItemId: 'item-1',
        billItemDescription: 'SPP Desember 2026',
        amount: 200000,
      },
    ],
  },
]

const samplePayments = [
  {
    id: 'pay-1',
    receiptNumber: 'KWT-202612-0001',
    paymentDate: '2026-12-04T00:00:00.000Z',
    payerUserId: 'user-stu-1',
    cashAccountId: 'ca-1',
    paymentMethod: 'CASH' as const,
    totalAmount: 200000,
    proofFileId: null,
    proofFile: null,
    note: 'Cicilan Desember',
    status: 'POSTED' as const,
    voidReason: null,
    receivedById: 'u-admin',
    journalEntryId: 'je-1',
    createdAt: '2026-12-04T00:00:00.000Z',
    updatedAt: '2026-12-04T00:00:00.000Z',
    allocations: [
      {
        id: 'alloc-1',
        paymentId: 'pay-1',
        billId: 'bill-1',
        billItemId: 'item-1',
        amount: 200000,
        createdAt: '2026-12-04T00:00:00.000Z',
      },
    ],
  },
]

const sampleReceipt = {
  school: {
    name: 'MTs Persis 241 Al-Ikhlash',
    address: 'Jl. Raya Garut No. 241',
    nsm: '121232050001',
    npsn: '20277777',
    phone: '0262-123456',
    email: 'info@mts241.sch.id',
  },
  paymentId: 'pay-1',
  receiptNumber: 'KWT-202612-0001',
  paymentDate: '2026-12-04T00:00:00.000Z',
  payerUserId: 'user-stu-1',
  payerKind: 'STUDENT' as const,
  payerName: 'Ahmad Zaki',
  payerCode: '241001',
  cashAccountId: 'ca-1',
  cashAccountName: 'Kas Tunai Bendahara',
  paymentMethod: 'CASH' as const,
  totalAmount: 200000,
  remainingAmount: 250000,
  scheduleStatus: 'RUNNING' as const,
  status: 'POSTED' as const,
  note: 'Cicilan Desember',
  voidReason: null,
  receivedById: 'u-admin',
  journalEntryId: 'je-1',
  createdAt: '2026-12-04T00:00:00.000Z',
  items: [
    {
      allocationId: 'alloc-1',
      billId: 'bill-1',
      billNumber: 'INV-202612-0001',
      billItemId: 'item-1',
      description: 'SPP Desember 2026',
      amount: 100000,
      billItemTotalAmount: 150000,
      billItemPaidAmount: 100000,
      billItemRemainingAmount: 50000,
    },
    {
      allocationId: 'alloc-2',
      billId: 'bill-2',
      billNumber: 'INV-202612-0002',
      billItemId: 'item-2',
      description: 'Uang Gedung PPDB',
      amount: 100000,
      billItemTotalAmount: 500000,
      billItemPaidAmount: 300000,
      billItemRemainingAmount: 200000,
    },
  ],
  bills: [
    {
      billId: 'bill-1',
      billNumber: 'INV-202612-0001',
      totalAmount: 150000,
      waivedAmount: 0,
      writtenOffAmount: 0,
      paidAmount: 100000,
      remainingAmount: 50000,
      scheduleStatus: 'RUNNING' as const,
      status: 'PARTIAL' as const,
    },
    {
      billId: 'bill-2',
      billNumber: 'INV-202612-0002',
      totalAmount: 500000,
      waivedAmount: 0,
      writtenOffAmount: 0,
      paidAmount: 300000,
      remainingAmount: 200000,
      scheduleStatus: 'RUNNING' as const,
      status: 'PARTIAL' as const,
    },
  ],
}

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(PaymentsView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('PaymentsView', () => {
  const originalPrint = window.print

  beforeEach(() => {
    vi.clearAllMocks()
    document.body.className = ''
    held.codes = [
      'finance-payments.read',
      'finance-payments.create',
      'finance-payments.void',
      'finance-bills.read',
      'finance-reports.read',
    ]
    vi.mocked(paymentsApi.list).mockResolvedValue({
      data: samplePayments,
      meta: { total: 1, page: 1, limit: 10 },
    })
    vi.mocked(transferConfirmationsApi.list).mockResolvedValue({
      data: sampleTransferConfirmations,
      meta: { total: 45, page: 1, limit: 20 },
    })
    vi.mocked(transferConfirmationsApi.downloadProof).mockResolvedValue(
      new Blob(['png'], { type: 'image/png' }),
    )
    vi.mocked(transferConfirmationsApi.approve).mockResolvedValue({
      ...sampleTransferConfirmations[0],
      status: 'APPROVED',
      studentPaymentId: 'pay-99',
      studentPaymentReceiptNumber: 'KWT-202612-0099',
    })
    vi.mocked(transferConfirmationsApi.reject).mockResolvedValue({
      ...sampleTransferConfirmations[0],
      status: 'REJECTED',
      rejectionReason: 'Mutasi tidak cocok',
    })
    vi.mocked(paymentsApi.getReceipt).mockResolvedValue(sampleReceipt)
    vi.mocked(accountsApi.listCashAccounts).mockResolvedValue([
      {
        id: 'ca-1',
        code: 'KAS_TUNAI',
        name: 'Kas Tunai Bendahara',
        type: 'CASH',
        coaAccountId: 'coa-1101',
        accountHolder: null,
        accountNumber: null,
        bankName: null,
        balance: 1000000,
        isDefault: true,
        isActive: true,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
      {
        id: 'ca-bank-1',
        code: 'BANK_BSI',
        name: 'BSI Operasional',
        type: 'BANK',
        coaAccountId: 'coa-1102',
        accountHolder: 'MTs Persis 241',
        accountNumber: '7123456789',
        bankName: 'Bank Syariah Indonesia',
        balance: 5000000,
        isDefault: false,
        isActive: true,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
    ])
    vi.mocked(referencesApi.listGrades).mockResolvedValue([
      { id: 'grade-7', name: 'Kelas VII', level: 7 },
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

  afterEach(() => {
    document.body.className = ''
    window.print = originalPrint
  })

  it('lists payments and navigates to PaymentFormView when clicking Tambah', async () => {
    const { wrapper } = mountView()
    await flushPromises()

    expect(wrapper.text()).toContain('KWT-202612-0001')
    expect(wrapper.text()).toContain('Ahmad Zaki')
    expect(
      wrapper.find('[data-testid="payments-mobile-filter"]').exists(),
    ).toBe(true)
    expect(
      wrapper.find('[data-testid="export-payments-button"]').exists(),
    ).toBe(true)

    await wrapper.get('[data-testid="add-payment-button"]').trigger('click')
    await flushPromises()

    expect(routerPush).toHaveBeenCalledWith({ name: 'finance-payments-new' })
    wrapper.unmount()
  })

  it('opens ReceiptPrintDialog with SchoolUnit letterhead and allocations, triggers window.print, and voids payment with reason', async () => {
    const printSpy = vi.fn()
    window.print = printSpy
    vi.mocked(paymentsApi.void).mockResolvedValue({
      ...samplePayments[0],
      status: 'VOIDED',
      voidReason: 'Salah nominal',
    })

    const { wrapper, invalidateSpy } = mountView()
    await flushPromises()

    const receiptButton = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Cetak Kuitansi'))
    expect(receiptButton).toBeDefined()
    await receiptButton!.trigger('click')
    await flushPromises()

    expect(paymentsApi.getReceipt).toHaveBeenCalledWith('pay-1')
    const sheet = wrapper.get('[data-testid="receipt-print-sheet"]')
    expect(sheet.text()).toContain('MTs Persis 241 Al-Ikhlash')
    expect(sheet.text()).toContain('KWT-202612-0001')
    expect(sheet.text()).toContain('SPP Desember 2026')
    expect(sheet.text()).toContain('250.000')

    await wrapper.get('[data-testid="print-receipt-button"]').trigger('click')
    expect(printSpy).toHaveBeenCalledTimes(1)

    const voidButton = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Batalkan'))
    expect(voidButton).toBeDefined()
    await voidButton!.trigger('click')
    await flushPromises()

    const voidDialog = wrapper.get('[data-testid="void-reason-dialog"]')
    await voidDialog
      .get('textarea[name="voidReason"]')
      .setValue('Salah nominal')
    await voidDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(paymentsApi.void).toHaveBeenCalledWith('pay-1', {
      voidReason: 'Salah nominal',
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'payments'],
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'bills'],
    })
    wrapper.unmount()
  })

  it('uses direct Button when only 1 action exists and resets page on filter change', async () => {
    held.codes = ['finance-payments.read']
    vi.mocked(paymentsApi.list).mockResolvedValue({
      data: [
        {
          ...samplePayments[0],
          status: 'VOIDED',
          voidReason: 'Dibatalkan',
        },
      ],
      meta: { total: 1, page: 1, limit: 10 },
    })

    const readOnly = mountView()
    await flushPromises()

    expect(
      readOnly.wrapper
        .find('[data-testid="payment-receipt-button-pay-1"]')
        .exists(),
    ).toBe(true)
    expect(readOnly.wrapper.findComponent(actionCellStub).exists()).toBe(false)

    await readOnly.wrapper
      .get('[data-testid="filter-status-select"]')
      .setValue('VOIDED')
    await flushPromises()
    expect(paymentsApi.list).toHaveBeenLastCalledWith(
      expect.objectContaining({ page: 1, status: 'VOIDED' }),
    )
    readOnly.wrapper.unmount()
  })

  it('downloads existing payment proof and uploads replacement proof via PaymentProofUploadDialog', async () => {
    vi.mocked(paymentsApi.list).mockResolvedValue({
      data: [
        {
          ...samplePayments[0],
          proofFileId: 'pf-1',
          proofFile: {
            id: 'pf-1',
            originalName: 'kuitansi.pdf',
            mimeType: 'application/pdf',
            sizeBytes: 1024,
            storageKey: 'proofs/kuitansi.pdf',
            uploadedById: 'u-admin',
            createdAt: '2026-12-04T00:00:00.000Z',
          },
        },
      ],
      meta: { total: 1, page: 1, limit: 10 },
    })
    vi.mocked(paymentsApi.downloadProof).mockResolvedValue(
      new Blob(['%PDF-1.4'], { type: 'application/pdf' }),
    )
    vi.mocked(paymentsApi.uploadProof).mockResolvedValue({
      ...samplePayments[0],
      proofFileId: 'pf-2',
    })

    const { wrapper, invalidateSpy } = mountView()
    await flushPromises()

    const downloadBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Unduh Bukti'))
    expect(downloadBtn).toBeDefined()
    await downloadBtn!.trigger('click')
    await flushPromises()
    expect(paymentsApi.downloadProof).toHaveBeenCalledWith('pay-1')

    const replaceBtn = wrapper
      .findAll('button')
      .find((btn) => btn.text().includes('Ganti Bukti'))
    expect(replaceBtn).toBeDefined()
    await replaceBtn!.trigger('click')
    await flushPromises()

    const proofDialog = wrapper.get(
      '[data-testid="payment-proof-upload-dialog"]',
    )
    const nextFile = new File(['%PDF-1.4'], 'baru.pdf', {
      type: 'application/pdf',
    })
    const proofInput = proofDialog.get('input[type="file"]')
    Object.defineProperty(proofInput.element, 'files', {
      value: [nextFile],
      configurable: true,
    })
    await proofInput.trigger('change')
    await flushPromises()

    await proofDialog
      .get('[data-testid="submit-payment-proof-button"]')
      .trigger('click')
    await flushPromises()

    expect(paymentsApi.uploadProof).toHaveBeenCalledWith('pay-1', nextFile)
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'payments'],
    })
    wrapper.unmount()
  })

  it('lists pending transfer confirmations, computes total pages, downloads proof, approves with allocations, and rejects with reason', async () => {
    const { wrapper, invalidateSpy } = mountView()
    await flushPromises()

    const tabs = wrapper.findAll('[role="tab"]')
    expect(tabs.map((t) => t.text())).toEqual([
      'Riwayat Pembayaran',
      'Konfirmasi Transfer',
    ])

    await tabs[1].trigger('click')
    await flushPromises()

    expect(wrapper.text()).toContain('TRF-202612-0001')
    expect(wrapper.text()).toContain('Ahmad Zaki')
    expect(wrapper.text()).toContain('SPP Desember 2026')
    expect(wrapper.text()).toContain('dari 45 konfirmasi transfer')

    await wrapper
      .get('[data-testid="transfer-download-proof-trf-1"]')
      .trigger('click')
    await flushPromises()
    expect(transferConfirmationsApi.downloadProof).toHaveBeenCalledWith('trf-1')

    await wrapper
      .get('[data-testid="transfer-approve-button-trf-1"]')
      .trigger('click')
    await flushPromises()

    const approveDialog = wrapper.get('[data-testid="approve-transfer-dialog"]')
    await approveDialog
      .get('[data-testid="confirm-approve-transfer-button"]')
      .trigger('click')
    await flushPromises()

    expect(transferConfirmationsApi.approve).toHaveBeenCalledWith(
      'trf-1',
      expect.objectContaining({
        cashAccountId: 'ca-bank-1',
        allocations: [
          expect.objectContaining({
            billId: 'bill-1',
            billItemId: 'item-1',
            amount: 200000,
          }),
        ],
      }),
    )
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'payments'],
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'bills'],
    })

    await wrapper
      .get('[data-testid="transfer-reject-button-trf-1"]')
      .trigger('click')
    await flushPromises()

    const rejectDialog = wrapper.get('[data-testid="reject-transfer-dialog"]')
    await rejectDialog
      .get('textarea[name="rejectionReason"]')
      .setValue('Mutasi tidak cocok')
    await rejectDialog
      .get('[data-testid="confirm-reject-transfer-button"]')
      .trigger('click')
    await flushPromises()

    expect(transferConfirmationsApi.reject).toHaveBeenCalledWith('trf-1', {
      rejectionReason: 'Mutasi tidak cocok',
    })
    wrapper.unmount()
  })
})
