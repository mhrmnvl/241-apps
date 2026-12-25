// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { accountsApi } from '../api/accountsApi'
import { fundsApi } from '../api/fundsApi'
import { journalsApi } from '../api/journalsApi'
import { periodsApi } from '../api/periodsApi'
import PeriodsView from './PeriodsView.vue'

const held = vi.hoisted(() => ({ codes: [] as string[] }))

vi.mock('@mts241alikhlash/platform/auth', () => ({
  useAuthSession: () => ({
    hasPermission: (code: string) => held.codes.includes(code),
  }),
}))

vi.mock('../api/periodsApi', () => ({
  periodsApi: {
    listPeriods: vi.fn(),
    closePeriod: vi.fn(),
    reopenPeriod: vi.fn(),
  },
}))

vi.mock('../api/accountsApi', () => ({
  accountsApi: {
    listAccounts: vi.fn(),
    listCashAccounts: vi.fn(),
  },
}))

vi.mock('../api/fundsApi', () => ({
  fundsApi: {
    listFunds: vi.fn(),
  },
}))

vi.mock('../api/journalsApi', () => ({
  journalsApi: {
    postOpeningBalance: vi.fn(),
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
const comboboxStub = defineComponent({
  name: 'AppComboboxStub',
  props: {
    modelValue: String,
    options: Array,
    disabled: Boolean,
    placeholder: String,
  },
  emits: ['update:modelValue'],
  template:
    '<select :value="modelValue ?? \'\'" :disabled="disabled" @change="$emit(\'update:modelValue\', $event.target.value)"><option value="">{{ placeholder }}</option><option v-for="opt in options" :key="opt.value" :value="opt.value">{{ opt.label }}</option></select>',
})
const dateInputStub = defineComponent({
  props: { modelValue: String },
  emits: ['update:modelValue'],
  template:
    '<input type="date" :value="modelValue" @input="$emit(\'update:modelValue\', $event.target.value)" />',
})
const numberInputStub = defineComponent({
  props: {
    modelValue: [Number, String],
    disabled: Boolean,
    prefix: String,
    suffix: String,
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
  FormattedNumberInput: numberInputStub,
  Tooltip: passthrough,
  TooltipTrigger: passthrough,
  TooltipContent: passthrough,
  TooltipProvider: passthrough,
}

const currentYear = new Date().getFullYear()

const samplePeriods = [
  {
    id: 'per-1',
    year: currentYear,
    month: 1,
    status: 'CLOSED' as const,
    closedAt: `${currentYear}-02-01T00:00:00.000Z`,
    closedById: 'u-1',
    reopenedAt: null,
    reopenedById: null,
    reopenReason: null,
    createdAt: `${currentYear}-01-01T00:00:00.000Z`,
    updatedAt: `${currentYear}-02-01T00:00:00.000Z`,
  },
  {
    id: 'per-2',
    year: currentYear,
    month: 2,
    status: 'OPEN' as const,
    closedAt: null,
    closedById: null,
    reopenedAt: null,
    reopenedById: null,
    reopenReason: null,
    createdAt: `${currentYear}-02-01T00:00:00.000Z`,
    updatedAt: `${currentYear}-02-01T00:00:00.000Z`,
  },
]

const sampleAccounts = [
  {
    id: 'coa-1101',
    code: '1101',
    name: 'Kas Tunai Bendahara',
    type: 'ASSET' as const,
    normalBalance: 'DEBIT' as const,
    restriction: null,
    parentId: null,
    isPosting: true,
    isSystem: true,
    isActive: true,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
  },
  {
    id: 'coa-2101',
    code: '2101',
    name: 'Utang Usaha',
    type: 'LIABILITY' as const,
    normalBalance: 'CREDIT' as const,
    restriction: null,
    parentId: null,
    isPosting: true,
    isSystem: false,
    isActive: true,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
  },
  {
    id: 'coa-3101',
    code: '3101',
    name: 'Aset Neto Tanpa Pembatasan',
    type: 'NET_ASSET' as const,
    normalBalance: 'CREDIT' as const,
    restriction: 'UNRESTRICTED' as const,
    parentId: null,
    isPosting: true,
    isSystem: true,
    isActive: true,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
  },
]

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
    balance: 0,
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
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
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
    cashBalance: 0,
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
    createdAt: '2026-01-01T00:00:00.000Z',
    updatedAt: '2026-01-01T00:00:00.000Z',
    cashBalance: 0,
  },
]

function mountPeriods() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const invalidateSpy = vi.spyOn(queryClient, 'invalidateQueries')
  const wrapper = mount(PeriodsView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper, invalidateSpy }
}

describe('PeriodsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = ['finance-periods.read', 'finance-periods.close']
    vi.mocked(periodsApi.listPeriods).mockResolvedValue(samplePeriods)
    vi.mocked(accountsApi.listAccounts).mockResolvedValue(sampleAccounts)
    vi.mocked(accountsApi.listCashAccounts).mockResolvedValue(
      sampleCashAccounts,
    )
    vi.mocked(fundsApi.listFunds).mockResolvedValue(sampleFunds)
  })

  it('hides reopen action unless finance-periods.reopen permission is held and requires reopenReason via zod', async () => {
    const { wrapper: withoutReopen } = mountPeriods()
    await flushPromises()

    const month1WithoutReopen = withoutReopen
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-period-month') === '1')
    expect(month1WithoutReopen).toBeDefined()
    expect(month1WithoutReopen!.props('items')).toEqual([])
    withoutReopen.unmount()

    held.codes = [
      'finance-periods.read',
      'finance-periods.close',
      'finance-periods.reopen',
    ]
    vi.mocked(periodsApi.reopenPeriod).mockResolvedValue({
      ...samplePeriods[0],
      status: 'OPEN',
      reopenReason: 'Koreksi bukti kas',
    })

    const { wrapper: withReopen, invalidateSpy } = mountPeriods()
    await flushPromises()

    const month1WithReopen = withReopen
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-period-month') === '1')
    expect(month1WithReopen).toBeDefined()
    const reopenItem = (
      month1WithReopen!.props('items') as {
        label: string
        onClick: () => void
      }[]
    ).find((item) => item.label === 'Buka Kembali')
    expect(reopenItem).toBeDefined()

    reopenItem!.onClick()
    await flushPromises()

    const reopenDialog = withReopen.get('[data-testid="reopen-period-dialog"]')
    await reopenDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(periodsApi.reopenPeriod).not.toHaveBeenCalled()
    expect(reopenDialog.text()).toContain('wajib diisi')

    await reopenDialog
      .get('textarea[name="reopenReason"]')
      .setValue('Koreksi bukti kas')
    await reopenDialog.get('form').trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(periodsApi.reopenPeriod).toHaveBeenCalledWith(currentYear, 1, {
      reopenReason: 'Koreksi bukti kas',
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'periods'],
    })
    withReopen.unmount()
  })

  it('validates live Debit === Credit, rejects missing fund on cash COA, and disallows selecting TABUNGAN fund in Opening Balance', async () => {
    held.codes = [
      'finance-periods.read',
      'finance-periods.close',
      'finance-journals.manage',
    ]
    vi.mocked(journalsApi.postOpeningBalance).mockResolvedValue({
      id: 'je-1',
      entryNumber: 'JU-202612-0001',
      entryDate: '2026-12-01',
      description: 'Saldo awal',
      sourceType: 'OPENING_BALANCE',
      sourceId: null,
      sourceRef: null,
      status: 'POSTED',
      reversesEntryId: null,
      reversedByEntryId: null,
      createdById: 'u-1',
      createdAt: '2026-12-01T00:00:00.000Z',
      lines: [],
    })

    const { wrapper, invalidateSpy } = mountPeriods()
    await flushPromises()

    const openingTab = wrapper
      .findAll('[role="tab"]')
      .find((tab) => tab.text().includes('Saldo Awal'))
    await openingTab!.trigger('mousedown')
    await flushPromises()

    const formPanel = wrapper.get('[data-testid="opening-balance-form"]')
    const allSelects = formPanel.findAll('select')
    const fundSelect = allSelects[1]
    expect(fundSelect.text()).toContain('SPP')
    expect(fundSelect.text()).not.toContain('TABUNGAN')
    expect(allSelects[0].text()).not.toContain('3101')

    await formPanel.get('input[name="description"]').setValue('Saldo awal 2026')
    await allSelects[0].setValue('coa-1101')
    await formPanel.get('[data-testid="line-0-debit"]').setValue('1000000')
    await allSelects[2].setValue('coa-2101')
    await formPanel.get('[data-testid="line-1-credit"]').setValue('500000')
    await flushPromises()

    expect(formPanel.get('[data-testid="balance-indicator"]').text()).toContain(
      'Belum Seimbang',
    )

    await formPanel.trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(journalsApi.postOpeningBalance).not.toHaveBeenCalled()

    await formPanel.get('[data-testid="line-1-credit"]').setValue('1000000')
    await flushPromises()
    expect(formPanel.get('[data-testid="balance-indicator"]').text()).toContain(
      'Seimbang',
    )

    await formPanel.trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()
    expect(journalsApi.postOpeningBalance).not.toHaveBeenCalled()
    expect(formPanel.text()).toContain('Pos wajib dipilih')

    await fundSelect.setValue('fund-spp')
    await formPanel.trigger('submit')
    await new Promise((resolve) => setTimeout(resolve, 30))
    await flushPromises()

    expect(journalsApi.postOpeningBalance).not.toHaveBeenCalled()
    await wrapper
      .get('[data-testid="confirm-post-opening-balance"]')
      .trigger('click')
    await flushPromises()

    expect(journalsApi.postOpeningBalance).toHaveBeenCalledWith(
      expect.objectContaining({
        description: 'Saldo awal 2026',
        lines: expect.arrayContaining([
          expect.objectContaining({
            accountId: 'coa-1101',
            fundId: 'fund-spp',
            debit: 1000000,
            credit: 0,
          }),
          expect.objectContaining({
            accountId: 'coa-2101',
            fundId: null,
            debit: 0,
            credit: 1000000,
          }),
        ]),
      }),
    )
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'dashboard'],
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'accounts'],
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'cash-accounts'],
    })
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'funds'],
    })
    wrapper.unmount()
  })

  it('closes an open period on confirmation and hides Saldo Awal tab without finance-journals.manage permission', async () => {
    vi.mocked(periodsApi.closePeriod).mockResolvedValueOnce({
      ...samplePeriods[1],
      status: 'CLOSED',
      closedAt: `${currentYear}-03-01T00:00:00.000Z`,
      closedById: 'u-1',
    })

    const { wrapper, invalidateSpy } = mountPeriods()
    await flushPromises()

    expect(
      wrapper.find('[data-testid="periods-mobile-year-filter"]').exists(),
    ).toBe(true)

    const tabTitles = wrapper.findAll('[role="tab"]').map((tab) => tab.text())
    expect(tabTitles.some((text) => text.includes('Saldo Awal'))).toBe(false)

    const month2Cell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-period-month') === '2')
    expect(month2Cell).toBeDefined()
    const closeItem = (
      month2Cell!.props('items') as { label: string; onClick: () => void }[]
    ).find((item) => item.label === 'Tutup Periode')
    expect(closeItem).toBeDefined()
    closeItem!.onClick()
    await flushPromises()

    await wrapper.get('[data-testid="confirm-close-period"]').trigger('click')
    await flushPromises()

    expect(periodsApi.closePeriod).toHaveBeenCalledWith(currentYear, 2)
    expect(invalidateSpy).toHaveBeenCalledWith({
      queryKey: ['finance', 'periods'],
    })
    expect(invalidateSpy).not.toHaveBeenCalledWith({
      queryKey: ['finance', 'periods', currentYear],
    })
    wrapper.unmount()
  })
})
