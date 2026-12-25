// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { toast } from 'vue-sonner'
import { accountsApi } from '../../settings/api/accountsApi'
import { fundsApi } from '../../settings/api/fundsApi'
import { transactionsApi } from '../api/transactionsApi'
import TransactionFormView from './TransactionFormView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))
const pushMock = vi.hoisted(() => vi.fn())
const routeParams = vi.hoisted(() => ({ id: '' }))

vi.mock('vue-router', () => ({
  useRoute: () => ({ params: routeParams }),
  useRouter: () => ({ push: pushMock }),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/transactionsApi', () => ({
  transactionsApi: {
    getById: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    uploadProof: vi.fn(),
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
const alertDialogStub = defineComponent({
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
  AlertDialog: alertDialogStub,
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
  AppCombobox: comboboxStub,
  DatePicker: dateInputStub,
  FormattedNumberInput: numberInputStub,
  Checkbox: checkboxStub,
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

const sampleCategories = [
  {
    id: 'cat-in',
    fundId: 'fund-spp',
    code: 'INFAQ',
    name: 'Infaq Operasional',
    direction: 'INFLOW' as const,
    scope: 'GENERAL' as const,
    coaAccountId: 'coa-4102',
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
  {
    id: 'cat-out',
    fundId: 'fund-spp',
    code: 'ATK',
    name: 'Pembelian ATK',
    direction: 'OUTFLOW' as const,
    scope: 'GENERAL' as const,
    coaAccountId: 'coa-5101',
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
]

const sampleDraftTx = {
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
}

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(TransactionFormView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('TransactionFormView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    routeParams.id = ''
    held.codes = [
      'finance-transactions.read',
      'finance-transactions.create',
      'finance-transactions.submit',
    ]
    vi.mocked(accountsApi.listCashAccounts).mockResolvedValue(
      sampleCashAccounts,
    )
    vi.mocked(fundsApi.listFunds).mockResolvedValue(sampleFunds)
    vi.mocked(fundsApi.listCategories).mockResolvedValue(sampleCategories)
    vi.mocked(transactionsApi.getById).mockResolvedValue(sampleDraftTx)
  })

  it('validates amount > 0 with FormattedNumberInput, excludes SAVINGS funds, shows FileDropzone (PDF/JPG/PNG max 5 MB), and hides approveImmediately without finance-transactions.approve', async () => {
    const { wrapper } = mountView()
    await flushPromises()

    const page = wrapper.get('[data-testid="transaction-form-page"]')
    expect(
      page.find('[data-testid="approve-immediately-checkbox"]').exists(),
    ).toBe(false)
    expect(page.find('[data-slot="file-dropzone"]').exists()).toBe(true)

    const fundSelect = page.get('[data-testid="tx-fund-select"]')
    expect(fundSelect.text()).toContain('Dana SPP')
    expect(fundSelect.text()).not.toContain('Tabungan Santri')

    await fundSelect.setValue('fund-spp')
    await flushPromises()

    const categorySelect = page.get('[data-testid="tx-category-select"]')
    expect(categorySelect.text()).toContain('Pembelian ATK')
    expect(categorySelect.text()).not.toContain('Infaq Operasional')

    const largeFile = new File([new Uint8Array(6 * 1024 * 1024)], 'big.pdf', {
      type: 'application/pdf',
    })
    const fileInput = page.get('input[type="file"]')
    Object.defineProperty(fileInput.element, 'files', {
      value: [largeFile],
      configurable: true,
    })
    await fileInput.trigger('change')
    await flushPromises()
    expect(page.text()).toContain('5 MB')

    const wrongTypeFile = new File(['hello'], 'notes.txt', {
      type: 'text/plain',
    })
    Object.defineProperty(fileInput.element, 'files', {
      value: [wrongTypeFile],
      configurable: true,
    })
    await fileInput.trigger('change')
    await flushPromises()
    expect(page.text()).toContain('PDF, JPG, atau PNG')

    await page.get('[data-testid="tx-amount-input"]').setValue('0')
    await page.get('textarea[name="description"]').setValue('Beli kertas')
    await categorySelect.setValue('cat-out')
    await page.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(transactionsApi.create).not.toHaveBeenCalled()
    expect(page.text()).toContain('Nominal harus lebih dari 0')
    wrapper.unmount()
  })

  it('shows approveImmediately when finance-transactions.approve is held, uploads valid proof on create, invalidates queries, and navigates back', async () => {
    held.codes = [
      'finance-transactions.read',
      'finance-transactions.create',
      'finance-transactions.submit',
      'finance-transactions.approve',
    ]
    const createdTx = {
      ...sampleDraftTx,
      id: 'tx-created',
      status: 'APPROVED' as const,
      journalEntryId: 'je-2',
    }
    vi.mocked(transactionsApi.create).mockResolvedValue(createdTx)
    vi.mocked(transactionsApi.uploadProof).mockResolvedValue({
      ...createdTx,
      proofFileId: 'pf-new',
    })

    const { wrapper, invalidateSpy } = mountView()
    await flushPromises()

    const page = wrapper.get('[data-testid="transaction-form-page"]')
    await page
      .get('[data-testid="approve-immediately-checkbox"]')
      .setValue(true)

    await page.get('[data-testid="tx-fund-select"]').setValue('fund-spp')
    await flushPromises()
    await page.get('[data-testid="tx-category-select"]').setValue('cat-out')
    await page.get('[data-testid="tx-amount-input"]').setValue('250000')
    await page
      .get('textarea[name="description"]')
      .setValue('Pembelian perlengkapan')

    const validFile = new File(['%PDF-1.4'], 'nota.pdf', {
      type: 'application/pdf',
    })
    const fileInput = page.get('input[type="file"]')
    Object.defineProperty(fileInput.element, 'files', {
      value: [validFile],
      configurable: true,
    })
    await fileInput.trigger('change')
    await flushPromises()

    await page.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(transactionsApi.create).toHaveBeenCalledWith(
      expect.objectContaining({
        direction: 'OUTFLOW',
        fundId: 'fund-spp',
        categoryId: 'cat-out',
        amount: 250000,
        approveImmediately: true,
      }),
    )
    expect(transactionsApi.uploadProof).toHaveBeenCalledWith(
      'tx-created',
      validFile,
    )

    for (const key of [
      ['finance', 'transactions'],
      ['finance', 'dashboard'],
      ['finance', 'accounts'],
      ['finance', 'cash-accounts'],
      ['finance', 'funds'],
      ['finance', 'journals'],
    ]) {
      expect(invalidateSpy).toHaveBeenCalledWith({ queryKey: key })
    }
    expect(pushMock).toHaveBeenCalledWith({ name: 'finance-transactions' })
    wrapper.unmount()
  })

  it('clears categoryId synchronously when switching direction while categories are empty or loading', async () => {
    const { wrapper } = mountView()
    await flushPromises()

    const page = wrapper.get('[data-testid="transaction-form-page"]')
    await page.get('[data-testid="tx-fund-select"]').setValue('fund-spp')
    await flushPromises()

    const categorySelect = page.get('[data-testid="tx-category-select"]')
    await categorySelect.setValue('cat-out')
    expect((categorySelect.element as HTMLSelectElement).value).toBe('cat-out')

    vi.mocked(fundsApi.listCategories).mockResolvedValue([])
    const directionSelect = page.findComponent({ name: 'SelectStub' })
    directionSelect.vm.$emit('update:modelValue', 'INFLOW')
    await flushPromises()

    expect((categorySelect.element as HTMLSelectElement).value).toBe('')
    await page.get('[data-testid="tx-amount-input"]').setValue('100000')
    await page.get('textarea[name="description"]').setValue('Tes ganti arah')
    await page.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(transactionsApi.create).not.toHaveBeenCalled()
    wrapper.unmount()
  })

  it('supports editing DRAFT transaction, catches proof upload error after update, and blocks non-editable transactions', async () => {
    routeParams.id = 'tx-draft'
    vi.mocked(transactionsApi.update).mockResolvedValue({
      ...sampleDraftTx,
      amount: 175000,
    })

    const editSuccess = mountView()
    await flushPromises()

    expect(transactionsApi.getById).toHaveBeenCalledWith('tx-draft')
    const editForm = editSuccess.wrapper.get(
      '[data-testid="transaction-form-page"]',
    )
    await editForm.get('[data-testid="tx-amount-input"]').setValue('175000')
    await editForm.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(transactionsApi.update).toHaveBeenCalledWith(
      'tx-draft',
      expect.objectContaining({ amount: 175000 }),
    )
    expect(pushMock).toHaveBeenCalledWith({ name: 'finance-transactions' })
    editSuccess.wrapper.unmount()

    vi.clearAllMocks()
    vi.mocked(transactionsApi.getById).mockResolvedValue(sampleDraftTx)
    vi.mocked(transactionsApi.update).mockResolvedValue({
      ...sampleDraftTx,
      amount: 190000,
    })
    vi.mocked(transactionsApi.uploadProof).mockRejectedValue(
      new Error('Upload gagal'),
    )

    const proofFail = mountView()
    await flushPromises()
    const proofForm = proofFail.wrapper.get(
      '[data-testid="transaction-form-page"]',
    )
    await proofForm.get('[data-testid="tx-amount-input"]').setValue('190000')
    const validFile = new File(['%PDF-1.4'], 'nota.pdf', {
      type: 'application/pdf',
    })
    const editFileInput = proofForm.get('input[type="file"]')
    Object.defineProperty(editFileInput.element, 'files', {
      value: [validFile],
      configurable: true,
    })
    await editFileInput.trigger('change')
    await proofForm.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(transactionsApi.update).toHaveBeenCalled()
    expect(proofFail.invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'transactions'],
    })
    expect(toast.error).toHaveBeenCalledTimes(1)
    expect(toast.success).not.toHaveBeenCalled()
    proofFail.wrapper.unmount()

    vi.clearAllMocks()
    vi.mocked(transactionsApi.getById).mockResolvedValue({
      ...sampleDraftTx,
      status: 'APPROVED',
    })
    const locked = mountView()
    await flushPromises()
    expect(
      locked.wrapper
        .find('[data-testid="transaction-not-editable-alert"]')
        .exists(),
    ).toBe(true)
    expect(
      locked.wrapper.find('[data-testid="transaction-form-page"]').exists(),
    ).toBe(false)
    expect(
      locked.wrapper.find('[data-testid="submit-transaction-form"]').exists(),
    ).toBe(false)
    locked.wrapper.unmount()
  })

  it('suppresses the error toast on OVER_BUDGET_CONFIRMATION_REQUIRED, shows confirmation dialog, and retries with confirmOverBudget', async () => {
    held.codes = [
      'finance-transactions.read',
      'finance-transactions.create',
      'finance-transactions.submit',
      'finance-transactions.approve',
    ]
    vi.mocked(transactionsApi.create)
      .mockRejectedValueOnce({
        response: {
          data: {
            code: 'OVER_BUDGET_CONFIRMATION_REQUIRED',
            message: 'Over budget confirmation required',
            data: {
              planned: 800000,
              realized: 300000,
              projected: 1299000,
              overage: 499000,
            },
          },
        },
      })
      .mockResolvedValueOnce({
        ...sampleDraftTx,
        id: 'tx-over-ok',
        status: 'APPROVED',
        budgetWarningConfirmed: true,
        amount: 999000,
      })

    const { wrapper } = mountView()
    await flushPromises()

    const page = wrapper.get('[data-testid="transaction-form-page"]')
    await page
      .get('[data-testid="approve-immediately-checkbox"]')
      .setValue(true)
    await page.get('[data-testid="tx-fund-select"]').setValue('fund-spp')
    await flushPromises()
    await page.get('[data-testid="tx-category-select"]').setValue('cat-out')
    await page.get('[data-testid="tx-amount-input"]').setValue('999000')
    await page.get('textarea[name="description"]').setValue('Belanja besar')
    await page.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(toast.error).not.toHaveBeenCalled()
    expect(page.text()).toContain(
      'Konfirmasi lanjutkan transaksi meskipun melebihi anggaran',
    )
    const overBudgetDialog = wrapper.get(
      '[data-testid="over-budget-confirm-dialog"]',
    )
    expect(overBudgetDialog.text()).toContain('Dana SPP')
    expect(overBudgetDialog.text()).toContain('Pembelian ATK')
    expect(overBudgetDialog.text()).toContain('800.000')
    expect(overBudgetDialog.text()).toContain('300.000')
    expect(overBudgetDialog.text()).toContain('999.000')
    expect(overBudgetDialog.text()).toContain('499.000')

    await overBudgetDialog
      .get('[data-testid="confirm-over-budget-button"]')
      .trigger('click')
    await flushPromises()

    expect(transactionsApi.create).toHaveBeenLastCalledWith(
      expect.objectContaining({
        amount: 999000,
        approveImmediately: true,
        confirmOverBudget: true,
      }),
    )
    expect(
      wrapper.find('[data-testid="over-budget-confirm-dialog"]').exists(),
    ).toBe(false)
    expect(pushMock).toHaveBeenCalledWith({ name: 'finance-transactions' })
    wrapper.unmount()
  })
})
