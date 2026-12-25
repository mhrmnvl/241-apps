// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { toast } from 'vue-sonner'
import { accountsApi } from '../../settings/api/accountsApi'
import { fundsApi } from '../../settings/api/fundsApi'
import { transactionsApi } from '../api/transactionsApi'
import TransactionsView from './TransactionsView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))
const routerPushMock = vi.hoisted(() => vi.fn())

vi.mock('vue-router', () => ({
  useRouter: () => ({ push: routerPushMock }),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/transactionsApi', () => ({
  transactionsApi: {
    list: vi.fn(),
    getById: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    submit: vi.fn(),
    approve: vi.fn(),
    reject: vi.fn(),
    void: vi.fn(),
    uploadProof: vi.fn(),
    downloadProof: vi.fn(),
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
    listCategories: vi.fn(),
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
  template: '<div :data-disabled="disabled"><slot /></div>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})
const dateInputStub = defineComponent({
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template:
    '<input type="date" :disabled="disabled" :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})
const dateRangeStub = defineComponent({
  props: { modelValue: Object, disabled: Boolean },
  emits: ['update:modelValue'],
  template: '<div data-testid="date-range-stub" />',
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
  Select: selectStub,
  SelectTrigger: passthrough,
  SelectValue: passthrough,
  SelectContent: passthrough,
  SelectItem: selectItemStub,
  DatePicker: dateInputStub,
  DateRangePicker: dateRangeStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const sampleCashAccounts = [
  {
    id: 'ca-1',
    code: 'KAS_TUNAI',
    name: 'Kas Tunai Bendahara',
    type: 'CASH' as const,
    bankName: null,
    accountNumber: null,
    accountHolder: null,
    coaAccountId: 'coa-1101',
    isDefault: true,
    isActive: true,
    balance: 2000000,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
]

const sampleFunds = [
  {
    id: 'fund-spp',
    code: 'SPP',
    name: 'Dana SPP',
    restriction: 'UNRESTRICTED' as const,
    kind: 'OPERATIONAL' as const,
    description: null,
    isSystem: false,
    isActive: true,
    sortOrder: 1,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    cashBalance: 1500000,
  },
  {
    id: 'fund-tab',
    code: 'TABUNGAN',
    name: 'Tabungan Santri',
    restriction: 'RESTRICTED' as const,
    kind: 'SAVINGS' as const,
    description: null,
    isSystem: true,
    isActive: true,
    sortOrder: 2,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    cashBalance: 500000,
  },
]

const sampleTransactions = [
  {
    id: 'tx-draft',
    documentNumber: 'KK-202612-0001',
    direction: 'OUTFLOW' as const,
    transactionDate: '2026-12-04T00:00:00.000Z',
    cashAccountId: 'ca-1',
    fundId: 'fund-spp',
    categoryId: 'cat-out',
    amount: 150000,
    description: 'Beli spidol dan kertas',
    counterparty: 'Toko Jaya',
    proofFileId: null,
    proofFile: null,
    status: 'DRAFT' as const,
    budgetWarningConfirmed: false,
    createdById: 'u-1',
    submittedAt: null,
    approvedById: null,
    approvedAt: null,
    rejectionReason: null,
    voidReason: null,
    journalEntryId: null,
    createdAt: '2026-12-04T00:00:00.000Z',
    updatedAt: '2026-12-04T00:00:00.000Z',
  },
  {
    id: 'tx-approved',
    documentNumber: 'KM-202612-0001',
    direction: 'INFLOW' as const,
    transactionDate: '2026-12-03T00:00:00.000Z',
    cashAccountId: 'ca-1',
    fundId: 'fund-spp',
    categoryId: 'cat-in',
    amount: 500000,
    description: 'Donasi kegiatan',
    counterparty: 'Wali Santri',
    proofFileId: 'pf-1',
    proofFile: {
      id: 'pf-1',
      originalName: 'kwitansi.pdf',
      mimeType: 'application/pdf',
      sizeBytes: 1200,
      storageKey: 'finance/proofs/tx-approved',
      uploadedById: 'u-1',
      createdAt: '2026-12-03T00:00:00.000Z',
    },
    status: 'APPROVED' as const,
    budgetWarningConfirmed: false,
    createdById: 'u-1',
    submittedAt: null,
    approvedById: 'u-1',
    approvedAt: '2026-12-03T00:00:00.000Z',
    rejectionReason: null,
    voidReason: null,
    journalEntryId: 'je-1',
    createdAt: '2026-12-03T00:00:00.000Z',
    updatedAt: '2026-12-03T00:00:00.000Z',
  },
]

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(TransactionsView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('TransactionsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = [
      'finance-transactions.read',
      'finance-transactions.create',
      'finance-transactions.submit',
    ]
    vi.mocked(transactionsApi.list).mockResolvedValue({
      data: sampleTransactions,
      meta: { total: 2, page: 1, limit: 10 },
    })
    vi.mocked(accountsApi.listCashAccounts).mockResolvedValue(
      sampleCashAccounts,
    )
    vi.mocked(fundsApi.listFunds).mockResolvedValue(sampleFunds)
    vi.mocked(fundsApi.listCategories).mockResolvedValue([])
  })

  it('navigates to create page on Tambah click and edit page on row edit action', async () => {
    const { wrapper } = mountView()
    await flushPromises()

    expect(
      wrapper.find('[data-testid="transactions-mobile-filter"]').exists(),
    ).toBe(true)
    expect(wrapper.text()).not.toContain('Tabungan Santri')

    await wrapper.get('[data-testid="add-transaction-button"]').trigger('click')
    expect(routerPushMock).toHaveBeenCalledWith({
      name: 'finance-transaction-create',
    })

    const draftCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-tx-id') === 'tx-draft')
    expect(draftCell).toBeDefined()
    draftCell!.vm.$emit('edit')
    expect(routerPushMock).toHaveBeenCalledWith({
      name: 'finance-transaction-edit',
      params: { id: 'tx-draft' },
    })
    wrapper.unmount()
  })

  it('supports submit on DRAFT outflow, downloadProof, and void with required voidReason on APPROVED transaction', async () => {
    held.codes = [
      'finance-transactions.read',
      'finance-transactions.create',
      'finance-transactions.submit',
      'finance-transactions.void',
    ]
    vi.mocked(transactionsApi.submit).mockResolvedValue({
      ...sampleTransactions[0],
      status: 'PENDING_APPROVAL',
    })
    vi.mocked(transactionsApi.void).mockResolvedValue({
      ...sampleTransactions[1],
      status: 'VOIDED',
      voidReason: 'Salah nominal',
    })

    const { wrapper, invalidateSpy } = mountView()
    await flushPromises()

    const cells = wrapper.findAllComponents(ActionCell)
    const draftCell = cells.find(
      (cell) => cell.attributes('data-tx-id') === 'tx-draft',
    )
    const approvedCell = cells.find(
      (cell) => cell.attributes('data-tx-id') === 'tx-approved',
    )
    expect(draftCell).toBeDefined()
    expect(approvedCell).toBeDefined()

    const submitItem = (
      draftCell!.props('items') as { label: string; onClick: () => void }[]
    ).find((item) => item.label.includes('Ajukan'))
    expect(submitItem).toBeDefined()
    submitItem!.onClick()
    await flushPromises()
    expect(transactionsApi.submit).toHaveBeenCalledWith('tx-draft')

    const voidItem = (
      approvedCell!.props('items') as { label: string; onClick: () => void }[]
    ).find((item) => item.label.includes('Batalkan'))
    expect(voidItem).toBeDefined()
    voidItem!.onClick()
    await flushPromises()

    const voidDialog = wrapper.get('[data-testid="void-reason-dialog"]')
    await voidDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(transactionsApi.void).not.toHaveBeenCalled()
    expect(voidDialog.text()).toContain('wajib diisi')

    await voidDialog
      .get('textarea[name="voidReason"]')
      .setValue('Salah nominal')
    await voidDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(transactionsApi.void).toHaveBeenCalledWith('tx-approved', {
      voidReason: 'Salah nominal',
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'journals'],
    })

    vi.mocked(transactionsApi.downloadProof).mockResolvedValue(
      new Blob(['%PDF-1.4'], { type: 'application/pdf' }),
    )
    URL.createObjectURL = vi.fn(() => 'blob:proof-dl')
    URL.revokeObjectURL = vi.fn()

    const downloadItem = (
      approvedCell!.props('items') as { label: string; onClick: () => void }[]
    ).find((item) => item.label.includes('Unduh Bukti'))
    expect(downloadItem).toBeDefined()
    downloadItem!.onClick()
    await flushPromises()
    expect(transactionsApi.downloadProof).toHaveBeenCalledWith('tx-approved')
    wrapper.unmount()
  })

  it('catches detail submit/upload errors and gates list without read permission', async () => {
    held.codes = [
      'finance-transactions.read',
      'finance-transactions.create',
      'finance-transactions.submit',
    ]
    vi.mocked(transactionsApi.submit).mockRejectedValue(
      new Error('Submit gagal'),
    )
    vi.mocked(transactionsApi.uploadProof).mockRejectedValue(
      new Error('Detail upload gagal'),
    )

    const { wrapper } = mountView()
    await flushPromises()

    const draftCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-tx-id') === 'tx-draft')
    draftCell!.vm.$emit('view')
    await flushPromises()

    const detailDialog = wrapper.get(
      '[data-testid="transaction-detail-dialog"]',
    )
    const submitDetailBtn = detailDialog
      .findAll('button')
      .find((btn) => btn.text().includes('Ajukan Persetujuan'))
    await submitDetailBtn!.trigger('click')
    await flushPromises()
    expect(
      wrapper.find('[data-testid="transaction-detail-dialog"]').exists(),
    ).toBe(true)
    expect(toast.error).toHaveBeenCalledTimes(1)

    const validFile = new File(['%PDF-1.4'], 'nota.pdf', {
      type: 'application/pdf',
    })
    const detailFileInput = detailDialog.get('input[type="file"]')
    Object.defineProperty(detailFileInput.element, 'files', {
      value: [validFile],
      configurable: true,
    })
    await detailFileInput.trigger('change')
    await flushPromises()
    expect(transactionsApi.uploadProof).toHaveBeenCalledWith(
      'tx-draft',
      validFile,
    )
    expect(toast.error).toHaveBeenCalledTimes(2)
    wrapper.unmount()

    vi.clearAllMocks()
    held.codes = ['finance-transactions.create']
    const noRead = mountView()
    await flushPromises()
    expect(transactionsApi.list).not.toHaveBeenCalled()
    expect(
      noRead.wrapper
        .find('[data-testid="transactions-no-read-alert"]')
        .exists(),
    ).toBe(true)
    noRead.wrapper.unmount()
  })
})
