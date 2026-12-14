// @vitest-environment happy-dom
import { flushPromises, mount } from '@vue/test-utils'
import { QueryClient, VueQueryPlugin } from '@tanstack/vue-query'
import { defineComponent } from 'vue'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { ActionCell } from '@mts241alikhlash/ui'
import { fundsApi } from '../../settings/api/fundsApi'
import { referencesApi } from '../../shared/api/referencesApi'
import { budgetsApi } from '../api/budgetsApi'
import { createBudgetPlanSchema } from '../schemas/budgetSchema'
import BudgetsView from './BudgetsView.vue'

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

vi.mock('../api/budgetsApi', () => ({
  budgetsApi: {
    list: vi.fn(),
    getById: vi.fn(),
    create: vi.fn(),
    update: vi.fn(),
    approve: vi.fn(),
    revise: vi.fn(),
    getRealization: vi.fn(),
    exportRealization: vi.fn(),
  },
}))

vi.mock('../../settings/api/fundsApi', () => ({
  fundsApi: {
    listFunds: vi.fn(),
    listCategories: vi.fn(),
  },
}))

vi.mock('../../shared/api/referencesApi', () => ({
  referencesApi: {
    listAcademicYears: vi.fn(),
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

const sampleFunds = [
  {
    id: 'fund-spp',
    code: 'SPP',
    name: 'SPP & Operasional',
    restriction: 'UNRESTRICTED' as const,
    kind: 'OPERATIONAL' as const,
    description: null,
    isSystem: false,
    isActive: true,
    sortOrder: 1,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    cashBalance: 1000000,
  },
  {
    id: 'fund-bos',
    code: 'BOS',
    name: 'Dana BOS',
    restriction: 'RESTRICTED' as const,
    kind: 'OPERATIONAL' as const,
    description: null,
    isSystem: false,
    isActive: true,
    sortOrder: 2,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    cashBalance: 2000000,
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

const sampleCategories = [
  {
    id: 'cat-spp-out',
    fundId: 'fund-spp',
    code: 'ATK',
    name: 'Belanja ATK',
    direction: 'OUTFLOW' as const,
    scope: 'GENERAL' as const,
    coaAccountId: 'coa-5106',
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
  {
    id: 'cat-bos-out',
    fundId: 'fund-bos',
    code: 'BOS_BUKU',
    name: 'Pengadaan Buku BOS',
    direction: 'OUTFLOW' as const,
    scope: 'GENERAL' as const,
    coaAccountId: 'coa-5105',
    isActive: true,
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
  },
]

const samplePlans = [
  {
    id: 'plan-draft',
    academicYearId: 'ay-1',
    name: 'RAPBM 2026/2027 Revisi',
    startDate: '2026-07-01T00:00:00.000Z',
    endDate: '2027-06-30T00:00:00.000Z',
    version: 2,
    status: 'DRAFT' as const,
    approvedBy: null,
    approvedAt: null,
    createdBy: 'u-1',
    createdAt: '2026-12-01T00:00:00.000Z',
    updatedAt: '2026-12-01T00:00:00.000Z',
    totalPlannedInflow: 10000000,
    totalPlannedOutflow: 5000000,
    lines: [
      {
        id: 'line-1',
        budgetPlanId: 'plan-draft',
        fundId: 'fund-spp',
        fundCode: 'SPP',
        fundName: 'SPP & Operasional',
        categoryId: 'cat-spp-out',
        categoryCode: 'ATK',
        categoryName: 'Belanja ATK',
        direction: 'OUTFLOW' as const,
        plannedAmount: 5000000,
        note: null,
        createdAt: '2026-12-01T00:00:00.000Z',
        updatedAt: '2026-12-01T00:00:00.000Z',
      },
    ],
  },
  {
    id: 'plan-approved',
    academicYearId: 'ay-1',
    name: 'RAPBM 2026/2027 Awal',
    startDate: '2026-07-01T00:00:00.000Z',
    endDate: '2027-06-30T00:00:00.000Z',
    version: 1,
    status: 'APPROVED' as const,
    approvedBy: 'u-1',
    approvedAt: '2026-07-02T00:00:00.000Z',
    createdBy: 'u-1',
    createdAt: '2026-07-01T00:00:00.000Z',
    updatedAt: '2026-07-02T00:00:00.000Z',
    totalPlannedInflow: 8000000,
    totalPlannedOutflow: 4000000,
    lines: [],
  },
]

function mountBudgets() {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  })
  const wrapper = mount(BudgetsView, {
    global: {
      plugins: [[VueQueryPlugin, { queryClient }]],
      stubs,
    },
  })
  return { wrapper }
}

describe('BudgetsView', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    held.codes = [
      'finance-budgets.read',
      'finance-budgets.manage',
      'finance-budgets.approve',
    ]
    vi.mocked(budgetsApi.list).mockResolvedValue(samplePlans)
    vi.mocked(fundsApi.listFunds).mockResolvedValue(sampleFunds)
    vi.mocked(fundsApi.listCategories).mockImplementation((fundId) =>
      Promise.resolve(sampleCategories.filter((cat) => cat.fundId === fundId)),
    )
    vi.mocked(referencesApi.listAcademicYears).mockResolvedValue([
      { id: 'ay-1', name: '2026/2027', isActive: true },
    ])
  })

  it('creates DRAFT plan excluding SAVINGS funds, resets category synchronously on fund change, approves with supersede warning, and revises APPROVED plan', async () => {
    vi.mocked(budgetsApi.create).mockResolvedValue(samplePlans[0])
    vi.mocked(budgetsApi.approve).mockResolvedValue({
      ...samplePlans[0],
      status: 'APPROVED',
    })
    vi.mocked(budgetsApi.revise).mockResolvedValue({
      ...samplePlans[1],
      id: 'plan-rev-3',
      version: 3,
      status: 'DRAFT',
    })

    const { wrapper } = mountBudgets()
    await flushPromises()

    expect(wrapper.text()).toContain('RAPBM 2026/2027 Revisi')
    expect(wrapper.text()).toContain('RAPBM 2026/2027 Awal')

    await wrapper.get('[data-testid="add-budget-button"]').trigger('click')
    await flushPromises()

    const dialog = wrapper.get('[data-testid="budget-form-dialog"]')
    const fundSelect = dialog.get('[data-testid="budget-line-fund-0"]')
    expect(fundSelect.text()).toContain('SPP')
    expect(fundSelect.text()).not.toContain('Tabungan Santri')

    await dialog
      .get('[data-testid="budget-academic-year-select"]')
      .setValue('ay-1')
    await dialog.get('input[name="name"]').setValue('RAPBM Tambahan')
    await dialog
      .get('[data-testid="budget-start-date-input"]')
      .setValue('2026-07-01')
    await dialog
      .get('[data-testid="budget-end-date-input"]')
      .setValue('2027-06-30')

    await fundSelect.setValue('fund-spp')
    await flushPromises()
    const catSelect = dialog.get('[data-testid="budget-line-category-0"]')
    expect(catSelect.text()).toContain('Belanja ATK')
    expect(catSelect.text()).not.toContain('Pengadaan Buku BOS')

    await catSelect.setValue('cat-spp-out')
    expect((catSelect.element as HTMLSelectElement).value).toBe('cat-spp-out')

    await fundSelect.setValue('fund-bos')
    expect((catSelect.element as HTMLSelectElement).value).toBe('')
    await flushPromises()

    await catSelect.setValue('cat-bos-out')
    await dialog.get('[data-testid="budget-line-amount-0"]').setValue('1500000')
    await dialog.get('form').trigger('submit')
    await flushPromises()

    expect(budgetsApi.create).toHaveBeenCalledWith(
      expect.objectContaining({
        academicYearId: 'ay-1',
        name: 'RAPBM Tambahan',
        lines: [
          expect.objectContaining({
            fundId: 'fund-bos',
            categoryId: 'cat-bos-out',
            plannedAmount: 1500000,
          }),
        ],
      }),
    )

    const draftCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-budget-id') === 'plan-draft')
    expect(draftCell!.props('viewLabel')).toBe('Detail')
    const approveItem = (
      draftCell!.props('items') as { label: string; onClick: () => void }[]
    ).find((item) => item.label.includes('Setujui'))
    approveItem!.onClick()
    await flushPromises()

    const approveDialog = wrapper.get('[data-testid="approve-budget-dialog"]')
    expect(approveDialog.text()).toContain('Digantikan')
    await approveDialog
      .get('[data-testid="confirm-approve-budget-button"]')
      .trigger('click')
    await flushPromises()
    expect(budgetsApi.approve).toHaveBeenCalledWith('plan-draft')

    const approvedCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-budget-id') === 'plan-approved')
    expect(approvedCell!.props('viewLabel')).toBe('Detail')
    const reviseItem = (
      approvedCell!.props('items') as { label: string; onClick: () => void }[]
    ).find((item) => item.label.includes('Revisi'))
    reviseItem!.onClick()
    await flushPromises()
    expect(budgetsApi.revise).toHaveBeenCalledWith('plan-approved')
    wrapper.unmount()
  })

  it('hides manage and approve actions while preserving Detail action when user holds only finance-budgets.read', async () => {
    held.codes = ['finance-budgets.read']
    const { wrapper } = mountBudgets()
    await flushPromises()

    expect(wrapper.find('[data-testid="add-budget-button"]').exists()).toBe(
      false,
    )
    const draftCell = wrapper
      .findAllComponents(ActionCell)
      .find((cell) => cell.attributes('data-budget-id') === 'plan-draft')
    expect(draftCell!.props('viewLabel')).toBe('Detail')
    expect(draftCell!.props('hideEdit')).toBe(true)
    expect(draftCell!.props('items')).toEqual([])
    wrapper.unmount()
  })

  it('validates duplicate (fundId, categoryId), plannedAmount <= 0, endDate < startDate, and SAVINGS fund rejection in schema', () => {
    const schema = createBudgetPlanSchema(() => new Set(['fund-tab']))

    const dupResult = schema.safeParse({
      academicYearId: 'ay-1',
      name: 'RAPBM Uji',
      startDate: '2026-07-01',
      endDate: '2027-06-30',
      lines: [
        {
          fundId: 'fund-spp',
          categoryId: 'cat-spp-out',
          plannedAmount: 100000,
        },
        {
          fundId: 'fund-spp',
          categoryId: 'cat-spp-out',
          plannedAmount: 200000,
        },
      ],
    })
    expect(dupResult.success).toBe(false)

    const zeroAmountResult = schema.safeParse({
      academicYearId: 'ay-1',
      name: 'RAPBM Uji',
      startDate: '2026-07-01',
      endDate: '2027-06-30',
      lines: [
        { fundId: 'fund-spp', categoryId: 'cat-spp-out', plannedAmount: 0 },
      ],
    })
    expect(zeroAmountResult.success).toBe(false)

    const dateOrderResult = schema.safeParse({
      academicYearId: 'ay-1',
      name: 'RAPBM Uji',
      startDate: '2026-08-01',
      endDate: '2026-07-01',
      lines: [
        { fundId: 'fund-spp', categoryId: 'cat-spp-out', plannedAmount: 50000 },
      ],
    })
    expect(dateOrderResult.success).toBe(false)

    const savingsResult = schema.safeParse({
      academicYearId: 'ay-1',
      name: 'RAPBM Uji',
      startDate: '2026-07-01',
      endDate: '2027-06-30',
      lines: [
        { fundId: 'fund-tab', categoryId: 'cat-tab', plannedAmount: 50000 },
      ],
    })
    expect(savingsResult.success).toBe(false)
  })
})
