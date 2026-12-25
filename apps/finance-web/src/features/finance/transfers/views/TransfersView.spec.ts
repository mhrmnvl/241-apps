// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { accountsApi } from '../../settings/api/accountsApi'
import { fundsApi } from '../../settings/api/fundsApi'
import { transfersApi } from '../api/transfersApi'
import TransfersView from './TransfersView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/transfersApi', () => ({
  transfersApi: {
    listCashTransfers: vi.fn(),
    createCashTransfer: vi.fn(),
    voidCashTransfer: vi.fn(),
    listFundTransfers: vi.fn(),
    createFundTransfer: vi.fn(),
    voidFundTransfer: vi.fn(),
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
  props: { modelValue: String, disabled: Boolean },
  emits: ['update:modelValue'],
  template: '<div :data-disabled="disabled"><slot /></div>',
})
const selectItemStub = defineComponent({
  props: { value: String },
  template: '<option :value="value"><slot /></option>',
})
const comboboxStub = defineComponent({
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
const dateRangeStub = defineComponent({
  props: { modelValue: Object },
  emits: ['update:modelValue'],
  template: '<div data-testid="date-range-stub" />',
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
  AppCombobox: comboboxStub,
  DatePicker: dateInputStub,
  DateRangePicker: dateRangeStub,
  FormattedNumberInput: numberInputStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const sampleCashAccounts = [
  {
    id: 'ca-1',
    code: 'KAS_TUNAI',
    name: 'Kas Tunai',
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
  {
    id: 'ca-2',
    code: 'BANK_BSI',
    name: 'Bank BSI',
    type: 'BANK' as const,
    bankName: 'BSI',
    accountNumber: '123456',
    accountHolder: 'MTs Persis 241',
    coaAccountId: 'coa-1102',
    isDefault: false,
    isActive: true,
    balance: 1000000,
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
    id: 'fund-ujian',
    code: 'UJIAN',
    name: 'Dana Ujian',
    restriction: 'RESTRICTED' as const,
    kind: 'OPERATIONAL' as const,
    description: null,
    isSystem: false,
    isActive: true,
    sortOrder: 2,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    cashBalance: 300000,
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
    sortOrder: 3,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    cashBalance: 500000,
  },
]

const sampleCashTransfers = [
  {
    id: 'ct-1',
    documentNumber: 'KT-202612-0001',
    transferDate: '2026-12-04T00:00:00.000Z',
    fromCashAccountId: 'ca-1',
    toCashAccountId: 'ca-2',
    fundId: 'fund-spp',
    amount: 500000,
    description: 'Setor tunai ke bank',
    status: 'POSTED' as const,
    createdById: 'u-1',
    voidReason: null,
    journalEntryId: 'je-1',
    createdAt: '2026-12-04T00:00:00.000Z',
    updatedAt: '2026-12-04T00:00:00.000Z',
  },
]

const sampleFundTransfers = [
  {
    id: 'ft-1',
    documentNumber: 'KT-202612-0002',
    transferDate: '2026-12-04T00:00:00.000Z',
    cashAccountId: 'ca-1',
    fromFundId: 'fund-spp',
    toFundId: 'fund-ujian',
    amount: 300000,
    description: 'Subsidi ujian',
    status: 'POSTED' as const,
    createdById: 'u-1',
    voidReason: null,
    journalEntryId: 'je-2',
    createdAt: '2026-12-04T00:00:00.000Z',
    updatedAt: '2026-12-04T00:00:00.000Z',
  },
]

function mountTransfers() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(TransfersView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('TransfersView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = [
      'finance-transactions.read',
      'finance-transactions.create',
      'finance-fund-transfers.read',
    ]
    vi.mocked(transfersApi.listCashTransfers).mockResolvedValue({
      data: sampleCashTransfers,
      meta: { total: 1, page: 1, limit: 10 },
    })
    vi.mocked(transfersApi.listFundTransfers).mockResolvedValue({
      data: sampleFundTransfers,
      meta: { total: 1, page: 1, limit: 10 },
    })
    vi.mocked(accountsApi.listCashAccounts).mockResolvedValue(
      sampleCashAccounts,
    )
    vi.mocked(fundsApi.listFunds).mockResolvedValue(sampleFunds)
  })

  it('uses underline TabsList and hides Pindah Kas Tambah/Void unless permissions are held', async () => {
    const { wrapper } = mountTransfers()
    await flushPromises()

    const tabsList = wrapper.get('[data-slot="tabs-list"]')
    expect(tabsList.classes()).toContain('border-b')
    expect(tabsList.classes()).toContain('bg-transparent')
    expect(tabsList.text()).toContain('Pindah Kas')
    expect(tabsList.text()).toContain('Pindah Pos')

    expect(wrapper.text()).toContain('KT-202612-0001')
    expect(
      wrapper.find('[data-testid="add-cash-transfer-button"]').exists(),
    ).toBe(false)
    expect(wrapper.findAllComponents(ActionCell)).toHaveLength(0)
    expect(
      wrapper.find('[data-testid="cash-transfers-mobile-filter"]').exists(),
    ).toBe(true)
    wrapper.unmount()
  })

  it('creates cash transfer when finance-transactions.approve is held without exposing void unless finance-transactions.void is held', async () => {
    held.codes = [
      'finance-transactions.read',
      'finance-transactions.approve',
      'finance-fund-transfers.read',
    ]
    vi.mocked(transfersApi.createCashTransfer).mockResolvedValue({
      ...sampleCashTransfers[0],
      id: 'ct-2',
    })

    const { wrapper, invalidateSpy } = mountTransfers()
    await flushPromises()

    expect(wrapper.findAllComponents(ActionCell)).toHaveLength(0)

    await wrapper
      .get('[data-testid="add-cash-transfer-button"]')
      .trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="cash-transfer-form-dialog"]')
    await dialog.get('[data-testid="ct-from-select"]').setValue('ca-1')
    await dialog.get('[data-testid="ct-to-select"]').setValue('ca-1')
    await dialog.get('[data-testid="ct-fund-select"]').setValue('fund-spp')
    await dialog.get('[data-testid="ct-amount-input"]').setValue('200000')
    await dialog.get('textarea[name="description"]').setValue('Setoran bank')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(transfersApi.createCashTransfer).not.toHaveBeenCalled()
    expect(dialog.text()).toContain('berbeda')

    await dialog.get('[data-testid="ct-to-select"]').setValue('ca-2')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(transfersApi.createCashTransfer).toHaveBeenCalledWith(
      expect.objectContaining({
        fromCashAccountId: 'ca-1',
        toCashAccountId: 'ca-2',
        fundId: 'fund-spp',
        amount: 200000,
      }),
    )

    for (const key of [
      ['finance', 'cash-transfers'],
      ['finance', 'dashboard'],
      ['finance', 'accounts'],
      ['finance', 'cash-accounts'],
      ['finance', 'funds'],
      ['finance', 'journals'],
    ]) {
      expect(invalidateSpy).toHaveBeenCalledWith({ queryKey: key })
    }
    wrapper.unmount()
  })

  it('allows voiding Pindah Kas strictly when finance-transactions.void is held', async () => {
    held.codes = ['finance-transactions.read', 'finance-transactions.void']
    vi.mocked(transfersApi.voidCashTransfer).mockResolvedValue({
      ...sampleCashTransfers[0],
      status: 'VOIDED',
      voidReason: 'Salah setor',
    })

    const { wrapper, invalidateSpy } = mountTransfers()
    await flushPromises()

    expect(
      wrapper.find('[data-testid="add-cash-transfer-button"]').exists(),
    ).toBe(false)
    const ctCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-transfer-id') === 'ct-1')
    expect(ctCell).toBeDefined()
    const voidItem = (
      ctCell!.props('items') as { label: string; onClick: () => void }[]
    ).find((item) => item.label.includes('Batalkan'))
    voidItem!.onClick()
    await flushPromises()

    const voidDialog = wrapper.get('[data-testid="void-reason-dialog"]')
    expect(
      voidDialog.get('[data-testid="confirm-void-button"]').text(),
    ).toContain('Batalkan Pindah Kas')
    await voidDialog.get('textarea[name="voidReason"]').setValue('Salah setor')
    await voidDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(transfersApi.voidCashTransfer).toHaveBeenCalledWith('ct-1', {
      voidReason: 'Salah setor',
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'cash-transfers'],
    })
    wrapper.unmount()
  })

  it('shows clear alert without firing list queries when read permissions are missing', async () => {
    held.codes = ['finance-transactions.approve']

    const { wrapper } = mountTransfers()
    await flushPromises()

    expect(transfersApi.listCashTransfers).not.toHaveBeenCalled()
    expect(transfersApi.listFundTransfers).not.toHaveBeenCalled()
    expect(
      wrapper.find('[data-testid="transfer-no-read-alert"]').exists(),
    ).toBe(true)
    expect(
      wrapper.find('[data-testid="add-cash-transfer-button"]').exists(),
    ).toBe(true)
    wrapper.unmount()
  })

  it('blocks SAVINGS fund in Pindah Pos, requires finance-fund-transfers.manage, and voids with voidReason', async () => {
    held.codes = [
      'finance-transactions.read',
      'finance-fund-transfers.read',
      'finance-fund-transfers.manage',
    ]
    vi.mocked(transfersApi.createFundTransfer).mockResolvedValue({
      ...sampleFundTransfers[0],
      id: 'ft-2',
    })
    vi.mocked(transfersApi.voidFundTransfer).mockResolvedValue({
      ...sampleFundTransfers[0],
      status: 'VOIDED',
      voidReason: 'Batal subsidi',
    })

    const { wrapper, invalidateSpy } = mountTransfers()
    await flushPromises()

    const fundTab = wrapper
      .findAll('[role="tab"]')
      .find((tab) => tab.text().includes('Pindah Pos'))
    await fundTab!.trigger('mousedown')
    await flushPromises()

    expect(
      wrapper.find('[data-testid="fund-transfers-mobile-filter"]').exists(),
    ).toBe(true)
    expect(wrapper.text()).not.toContain('Tabungan Santri')

    await wrapper
      .get('[data-testid="add-fund-transfer-button"]')
      .trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="fund-transfer-form-dialog"]')
    const fromFundSelect = dialog.get('[data-testid="ft-from-fund-select"]')
    const toFundSelect = dialog.get('[data-testid="ft-to-fund-select"]')
    expect(fromFundSelect.text()).not.toContain('Tabungan Santri')
    expect(toFundSelect.text()).not.toContain('Tabungan Santri')

    await dialog.get('[data-testid="ft-cash-select"]').setValue('ca-1')
    await fromFundSelect.setValue('fund-spp')
    await toFundSelect.setValue('fund-spp')
    await dialog.get('[data-testid="ft-amount-input"]').setValue('150000')
    await dialog.get('textarea[name="description"]').setValue('Subsidi ujian')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(transfersApi.createFundTransfer).not.toHaveBeenCalled()
    expect(dialog.text()).toContain('berbeda')

    await toFundSelect.setValue('fund-ujian')
    await dialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(transfersApi.createFundTransfer).toHaveBeenCalledWith(
      expect.objectContaining({
        cashAccountId: 'ca-1',
        fromFundId: 'fund-spp',
        toFundId: 'fund-ujian',
        amount: 150000,
      }),
    )

    const ftCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-transfer-id') === 'ft-1')
    expect(ftCell).toBeDefined()
    const voidItem = (
      ftCell!.props('items') as { label: string; onClick: () => void }[]
    ).find((item) => item.label.includes('Batalkan'))
    voidItem!.onClick()
    await flushPromises()

    const voidDialog = wrapper.get('[data-testid="void-reason-dialog"]')
    expect(
      voidDialog.get('[data-testid="confirm-void-button"]').text(),
    ).toContain('Batalkan Pindah Pos')
    await voidDialog
      .get('textarea[name="voidReason"]')
      .setValue('Batal subsidi')
    await voidDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(transfersApi.voidFundTransfer).toHaveBeenCalledWith('ft-1', {
      voidReason: 'Batal subsidi',
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'fund-transfers'],
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'journals'],
    })
    wrapper.unmount()
  })
})
