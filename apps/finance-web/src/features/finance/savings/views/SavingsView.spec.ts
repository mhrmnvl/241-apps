// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { accountsApi } from '../../settings/api/accountsApi'
import { referencesApi } from '../../shared/api/referencesApi'
import { pageOf } from '@/features/finance/shared/testing/pageOf'
import { savingsApi } from '../api/savingsApi'
import SavingsView from './SavingsView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))
const pushMock = vi.hoisted(() => vi.fn())

vi.mock('vue-router', () => ({
  useRouter: () => ({ push: pushMock }),
}))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/savingsApi', () => ({
  savingsApi: {
    listAccounts: vi.fn(),
    listTransactions: vi.fn(),
    deposit: vi.fn(),
    withdraw: vi.fn(),
    voidTransaction: vi.fn(),
  },
}))

vi.mock('../../settings/api/accountsApi', () => ({
  accountsApi: {
    listCashAccounts: vi.fn(),
  },
}))

vi.mock('../../shared/api/referencesApi', () => ({
  referencesApi: {
    searchStudents: vi.fn(),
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

const sampleAccounts = [
  {
    id: 'sav-1',
    userId: 'user-stu-1',
    studentId: 'stu-1',
    studentNis: '241001',
    studentName: 'Ahmad Zaki',
    currentBalance: 300000,
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-04T00:00:00.000Z',
  },
]

function mountView() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(SavingsView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('SavingsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = [
      'finance-savings.read',
      'finance-savings.transact',
      'finance-reports.read',
    ]
    vi.mocked(savingsApi.listAccounts).mockResolvedValue({
      data: sampleAccounts,
      meta: {
        total: 1,
        page: 1,
        limit: 10,
        totalSavingsLiability: 450000,
      },
    })
    vi.mocked(savingsApi.listTransactions).mockResolvedValue({
      data: [],
      meta: {
        total: 0,
        page: 1,
        limit: 1,
        accountId: 'sav-1',
        userId: 'user-stu-1',
        studentId: 'stu-1',
        studentNis: '241001',
        studentName: 'Ahmad Zaki',
        currentBalance: 300000,
        isActive: true,
      },
    })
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
  })

  it('displays totalSavingsLiability KPI, lists accounts, navigates to /savings/:userId, and deposits with isOpeningBalance', async () => {
    vi.mocked(savingsApi.deposit).mockResolvedValue({
      id: 'stx-1',
      slipNumber: 'TAB-202612-0001',
      savingsAccountId: 'sav-1',
      transactionDate: '2026-12-04',
      type: 'OPENING_BALANCE',
      cashAccountId: 'ca-1',
      amount: 150000,
      balanceAfter: 450000,
      note: 'Migrasi saldo',
      status: 'POSTED',
      voidReason: null,
      processedBy: 'u-1',
      journalEntryId: 'je-1',
      createdAt: '2026-12-04T00:00:00.000Z',
      updatedAt: '2026-12-04T00:00:00.000Z',
    })

    const { wrapper, invalidateSpy } = mountView()
    await flushPromises()

    expect(
      wrapper.get('[data-testid="total-savings-liability-card"]').text(),
    ).toContain('450.000')
    expect(wrapper.text()).toContain('Ahmad Zaki')
    expect(wrapper.text()).toContain('241001')

    await wrapper.get('[data-testid="savings-deposit-button"]').trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="savings-deposit-dialog"]')
    await dialog
      .get('[data-testid="deposit-student-select"]')
      .setValue('user-stu-1')
    await dialog.get('[data-testid="deposit-amount-input"]').setValue('150000')
    await dialog
      .get('[data-testid="deposit-opening-balance-checkbox"]')
      .setValue(true)
    await flushPromises()

    expect(
      dialog.get('[data-testid="savings-opening-balance-note"]').text(),
    ).toContain('tidak dicatat ganda')

    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(savingsApi.deposit).toHaveBeenCalledWith(
      expect.objectContaining({
        userId: 'user-stu-1',
        cashAccountId: 'ca-1',
        amount: 150000,
        isOpeningBalance: true,
      }),
    )
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'savings'],
    })

    await wrapper
      .get('[data-testid="savings-detail-button-user-stu-1"]')
      .trigger('click')
    expect(pushMock).toHaveBeenCalledWith('/savings/user-stu-1')
    wrapper.unmount()
  })

  it('shows student currentBalance in WithdrawDialog and rejects amount exceeding balance', async () => {
    vi.mocked(savingsApi.withdraw).mockResolvedValue({
      id: 'stx-2',
      slipNumber: 'TAB-202612-0002',
      savingsAccountId: 'sav-1',
      transactionDate: '2026-12-04',
      type: 'WITHDRAWAL',
      cashAccountId: 'ca-1',
      amount: 100000,
      balanceAfter: 200000,
      note: null,
      status: 'POSTED',
      voidReason: null,
      processedBy: 'u-1',
      journalEntryId: 'je-2',
      createdAt: '2026-12-04T00:00:00.000Z',
      updatedAt: '2026-12-04T00:00:00.000Z',
    })

    const { wrapper, invalidateSpy } = mountView()
    await flushPromises()

    await wrapper
      .get('[data-testid="savings-withdraw-button"]')
      .trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="savings-withdraw-dialog"]')
    await dialog
      .get('[data-testid="withdraw-student-select"]')
      .setValue('user-stu-1')
    await flushPromises()

    expect(
      dialog.get('[data-testid="withdraw-current-balance"]').text(),
    ).toContain('300.000')

    await dialog.get('[data-testid="withdraw-amount-input"]').setValue('350000')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(savingsApi.withdraw).not.toHaveBeenCalled()
    expect(dialog.text()).toContain('melebihi saldo')

    await dialog.get('[data-testid="withdraw-amount-input"]').setValue('100000')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(savingsApi.withdraw).toHaveBeenCalledWith(
      expect.objectContaining({
        userId: 'user-stu-1',
        cashAccountId: 'ca-1',
        amount: 100000,
      }),
    )
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'savings'],
    })
    wrapper.unmount()
  })

  it('shows KPI skeleton while loading and handles WithdrawDialog balance lookup when !canReadSavings or balance query errors', async () => {
    let resolveAccounts!: (value: {
      data: typeof sampleAccounts
      meta: {
        total: number
        page: number
        limit: number
        totalSavingsLiability: number
      }
    }) => void
    vi.mocked(savingsApi.listAccounts).mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveAccounts = resolve
        }),
    )

    const initial = mountView()
    await flushPromises()
    expect(
      initial.wrapper
        .find('[data-testid="total-savings-liability-skeleton"]')
        .exists(),
    ).toBe(true)
    expect(
      initial.wrapper
        .get('[data-testid="total-savings-liability-card"]')
        .text(),
    ).not.toContain('Rp 0')

    resolveAccounts({
      data: sampleAccounts,
      meta: {
        total: 1,
        page: 1,
        limit: 10,
        totalSavingsLiability: 450000,
      },
    })
    await flushPromises()
    expect(
      initial.wrapper
        .find('[data-testid="total-savings-liability-skeleton"]')
        .exists(),
    ).toBe(false)
    expect(
      initial.wrapper
        .get('[data-testid="total-savings-liability-card"]')
        .text(),
    ).toContain('450.000')
    initial.wrapper.unmount()

    held.codes = ['finance-savings.transact', 'finance-reports.read']
    const noRead = mountView()
    await flushPromises()
    await noRead.wrapper
      .get('[data-testid="savings-withdraw-button"]')
      .trigger('click')
    await flushPromises()
    const noReadDialog = noRead.wrapper.get(
      '[data-testid="savings-withdraw-dialog"]',
    )
    await noReadDialog
      .get('[data-testid="withdraw-student-select"]')
      .setValue('user-stu-1')
    await flushPromises()
    expect(noReadDialog.text()).not.toContain('Memuat saldo...')
    expect(
      noReadDialog.find('[data-testid="withdraw-current-balance"]').exists(),
    ).toBe(false)
    noRead.wrapper.unmount()

    held.codes = [
      'finance-savings.read',
      'finance-savings.transact',
      'finance-reports.read',
    ]
    vi.mocked(savingsApi.listAccounts).mockResolvedValue({
      data: [],
      meta: {
        total: 0,
        page: 1,
        limit: 10,
        totalSavingsLiability: 0,
      },
    })
    vi.mocked(savingsApi.listTransactions)
      .mockRejectedValueOnce(new Error('Network error'))
      .mockResolvedValueOnce({
        data: [],
        meta: {
          total: 0,
          page: 1,
          limit: 1,
          accountId: 'sav-1',
          userId: 'user-stu-1',
          studentId: 'stu-1',
          studentNis: '241001',
          studentName: 'Ahmad Zaki',
          currentBalance: 300000,
          isActive: true,
        },
      })

    const errored = mountView()
    await flushPromises()
    await errored.wrapper
      .get('[data-testid="savings-withdraw-button"]')
      .trigger('click')
    await flushPromises()

    const errDialog = errored.wrapper.get(
      '[data-testid="savings-withdraw-dialog"]',
    )
    await errDialog
      .get('[data-testid="withdraw-student-select"]')
      .setValue('user-stu-1')
    await flushPromises()

    const balanceBox = errDialog.get('[data-testid="withdraw-current-balance"]')
    expect(balanceBox.text()).toContain('Gagal memuat saldo')
    expect(balanceBox.text()).not.toContain('Memuat saldo...')

    await errDialog
      .get('[data-testid="withdraw-balance-retry"]')
      .trigger('click')
    await flushPromises()
    expect(
      errDialog.get('[data-testid="withdraw-current-balance"]').text(),
    ).toContain('300.000')
    errored.wrapper.unmount()
  })
})
